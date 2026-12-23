//! What the cleanup's tests share: an engine with two modules over a scripted walk, selections and confirmations as
//! the UI sends them.

use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::time::Duration;

use fresher_core::{
    ActionKind, BeginRecord, ByteSize, CleanupId, CleanupJournal as _, CleanupPlanView, CleanupReport,
    CleanupSelection, Confirmation, DangerLevel, EndRecord, Ended, Event, FindingId, ItemRecord, JournalItem, Method,
    PlanItemView, RecordedOutcome, Sizes, Text, TextKey, Timestamp,
};
use fresher_testing::MemoryCleanupJournal;
use serde_json::json;

use crate::Engine;
use crate::settings::Settings;
use crate::testing::{Fixture, MemorySettings, ScriptedWalk, TestModule, bytes, scan};

/// Modules `alpha` (`alpha.caches`, safe, every `Caches` folder) and `beta` (`beta.logs`, low, every `Logs` folder),
/// over a walk that finds, as findings 1 to 4: `/home/a/Caches` (10 bytes), `/home/Logs` (20), `/home/b/Caches` (30),
/// `/home/b/Caches/x/Caches` (5, inside finding 3).
pub(crate) fn fixture() -> Fixture {
    let walk = ScriptedWalk::new()
        .folder("Caches", "/home/a/Caches", bytes(10))
        .folder("Logs", "/home/Logs", bytes(20))
        .folder("Caches", "/home/b/Caches", bytes(30))
        .folder("Caches", "/home/b/Caches/x/Caches", bytes(5));
    let alpha = TestModule::builder("alpha").category("alpha.caches", DangerLevel::Safe).folder("Caches");
    let beta = TestModule::builder("beta").category("beta.logs", DangerLevel::Low).folder("Logs");
    Fixture::new(walk).module(alpha).module(beta)
}

/// The engine of `fixture`, after one scan.
pub(crate) fn scanned(fixture: Fixture) -> Engine {
    let engine = fixture.engine();
    scan(&engine);
    engine
}

/// Takes the acceptance of the agreement away from `engine`, as if the settings file had been edited and read again.
pub(crate) fn withdraw_agreement(engine: &Engine) {
    let schema = engine.shared.registry.schema().unwrap();
    *engine.shared.settings.lock().unwrap() = Settings::load(schema, &MemorySettings::default());
}

/// Findings `findings` picked one by one, and each `(category, except)` picked whole.
pub(crate) fn select(findings: &[u32], categories: &[(&str, &[u32])]) -> CleanupSelection {
    let categories: Vec<_> =
        categories.iter().map(|(category, except)| json!({ "category": category, "except": except })).collect();
    serde_json::from_value(json!({ "findings": findings, "categories": categories })).unwrap()
}

/// The confirmation the UI sends for `view` by `method`, with `change` applied to its JSON. The risk is understood when
/// the plan's highest level is High, as a user who ticked it; a test sets `highRiskUnderstood` in `change` to ask
/// otherwise.
pub(crate) fn echo_with(
    view: &CleanupPlanView,
    method: &str,
    change: impl FnOnce(&mut serde_json::Value),
) -> Confirmation {
    let summary = view.summary;
    let mut json = json!({
        "plan": view.plan,
        "count": summary.count,
        "allocated": summary.sizes.allocated,
        "highest": summary.highest,
        "method": method,
        "highRiskUnderstood": summary.highest == DangerLevel::High,
    });
    change(&mut json);
    serde_json::from_value(json).unwrap()
}

/// The confirmation the UI sends for `view` by `method`, as shown.
pub(crate) fn echo(view: &CleanupPlanView, method: &str) -> Confirmation {
    echo_with(view, method, |_| {})
}

/// The findings of the view's items, group by group.
pub(crate) fn items(view: &CleanupPlanView) -> Vec<u32> {
    view.groups.iter().flat_map(|group| group.items.iter().map(|item: &PlanItemView| item.finding.get())).collect()
}

/// The findings of the view's left-out list.
pub(crate) fn left_out(view: &CleanupPlanView) -> Vec<FindingId> {
    view.left_out.iter().map(fresher_core::LeftOut::finding).collect()
}

/// The events up to and including the next `CleanupFinished`; fails after 10 s instead of hanging.
pub(crate) fn wait_for_cleanup(events: &Receiver<Event>) -> Vec<Event> {
    let mut received = Vec::new();
    loop {
        let event = events.recv_timeout(Duration::from_secs(10)).unwrap();
        let finished = matches!(event, Event::CleanupFinished { .. });
        received.push(event);
        if finished {
            return received;
        }
    }
}

/// The report of the last `CleanupFinished` of `events`.
pub(crate) fn report(events: &[Event]) -> CleanupReport {
    match events.last() {
        Some(Event::CleanupFinished { report, .. }) => *report,
        other => crate::testing::panic_now(&format!("not a finished cleanup: {other:?}")),
    }
}

/// An item of a journal, at `path` and of `category`, `bytes` large.
pub(crate) fn item(index: u32, category: &str, path: &str, bytes: u64) -> JournalItem {
    JournalItem {
        index,
        path: Some(PathBuf::from(path)),
        identity: None,
        more: Vec::new(),
        action: ActionKind::Remove,
        category: category.into(),
        key: format!("k{index}"),
        reason: Text::new(TextKey::new("demo.finding.reason").unwrap()),
        danger: DangerLevel::Low,
        sizes: Sizes::complete(ByteSize::new(bytes), ByteSize::new(bytes)),
    }
}

/// A cleanup begun at `at` with `items`, every one moved.
pub(crate) fn record(journal: &MemoryCleanupJournal, at: u64, items: Vec<JournalItem>) -> CleanupId {
    let indexes: Vec<u32> = items.iter().map(|item| item.index).collect();
    let begin = BeginRecord {
        at: Timestamp::from_secs(at),
        method: Method::Trash,
        roots: vec![PathBuf::from("/home")],
        space: vec![],
        items,
    };
    let id = journal.begin(&begin).unwrap();
    for index in indexes {
        let outcome = RecordedOutcome::Moved;
        journal.item(&ItemRecord { cleanup: id, index, outcome, trashed: vec![], went: None }).unwrap();
    }
    journal
        .end(&EndRecord { cleanup: id, at: Timestamp::from_secs(at), ended: Ended::Completed, space: vec![] })
        .unwrap();
    id
}

/// A cleaner that rehearses as the fake one and panics before any item ends.
#[derive(Debug)]
pub(crate) struct Panicking(pub(crate) fresher_testing::FakeCleaner);

impl fresher_core::Cleaner for Panicking {
    fn rehearse(
        &self,
        roots: &[PathBuf],
        items: &[fresher_core::PlanItem],
        cx: &fresher_core::CleanupContext<'_>,
        depth: fresher_core::Depth,
    ) -> Vec<fresher_core::Rehearsal> {
        self.0.rehearse(roots, items, cx, depth)
    }

    fn execute(
        &self,
        _plan: fresher_core::ConfirmedPlan,
        _cx: &fresher_core::CleanupContext<'_>,
        _cancel: &fresher_core::CancelToken,
        _progress: &(dyn Fn(fresher_core::ItemProgress) + Sync),
        _out: &mut dyn FnMut(fresher_core::ItemDone),
    ) -> Ended {
        crate::testing::panic_now("the cleaner panics")
    }

    fn protection(&self) -> fresher_core::Protection {
        self.0.protection()
    }

    fn locate(&self, items: &[fresher_core::TrashedItem]) -> Vec<fresher_core::TrashState> {
        self.0.locate(items)
    }

    fn put_back(
        &self,
        item: &fresher_core::TrashedItem,
        cx: &fresher_core::CleanupContext<'_>,
    ) -> fresher_core::PutBackOutcome {
        self.0.put_back(item, cx)
    }
}
