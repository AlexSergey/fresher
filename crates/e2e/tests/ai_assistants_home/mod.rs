//! What the ai-assistants flows share: a fixture sandbox (its marker at the top, the home `home/`) scanned by the real
//! scanner, its reader seen through the facts lens, with the `ai-assistants` module alone; the real settings file,
//! scan cache and journal in the sandbox's data folder; the real `DiskCleaner` reaching only inside the sandbox
//! folder, as sandbox mode composes it, with a fake Trash at `home/.Trash` (the shared flow home of
//! `support/home*.rs`). The processes are a script each flow gives, shared by the module and the cleaner; the clock
//! stands at `FIXTURE_NOW`.

#[path = "../support/events.rs"]
mod events;
#[path = "../support/home.rs"]
#[expect(dead_code, reason = "the shared flow home keeps what the flows of other modules restart")]
mod home;
#[expect(dead_code, reason = "the flows of other modules read the report it also writes")]
#[path = "../support/home_cleanup.rs"]
mod home_cleanup;
#[path = "../support/home_engine.rs"]
mod home_engine;
#[path = "../support/home_scan.rs"]
mod home_scan;
#[expect(dead_code, reason = "the flows of other modules sort and unnumber their reports")]
#[path = "../support/report.rs"]
mod report;

use std::path::Path;
use std::sync::Arc;

use fresher_core::{CleanupSelection, Event, LeftOutCount, ModuleId, SettingUpdate, SettingValue, WorkingFolder};
use fresher_module_ai_assistants::AiAssistantsModule;
use fresher_testing::{
    FIXTURE_NOW, FakeChangeJournal, FakeClock, FakeInstalledApps, FakeProcess, FakeRunningApps, FixtureTree,
};
use serde_json::json;

use crate::support::fixtures;
pub(crate) use home::Flow;
use home_engine::{Parts, no_installs, unknown_access};

/// The module's one category.
pub(crate) const SESSIONS: &str = "ai-assistants.sessions";

impl Flow {
    /// The sandbox holding `fixtures/homes/ai-assistants-flow.toml`, no assistant running.
    pub(crate) fn new() -> Self {
        Self::running(|_| Vec::new())
    }

    /// The flow home with the processes `processes` makes from the sandbox's folder.
    pub(crate) fn running(processes: impl FnOnce(&Path) -> Vec<FakeProcess>) -> Self {
        let tree = FixtureTree::from_toml(&fixtures().join("homes").join("ai-assistants-flow.toml")).unwrap();
        Self::open(tree, |sandbox| parts(processes(sandbox.path())))
    }

    /// Sets `ai-assistants.older-than-days` to `days` through the engine, into the real settings file.
    pub(crate) fn set_days(&self, days: i64) {
        let update = SettingUpdate { key: "ai-assistants.older-than-days".into(), value: SettingValue::Number(days) };
        self.engine.update_setting(update).unwrap();
    }
}

/// A process of the assistant: `claude.exe`, working in `folder`.
pub(crate) fn assistant(pid: u32, folder: WorkingFolder) -> FakeProcess {
    FakeProcess { pid, name: "claude.exe".into(), folder }
}

/// The selection of the module's category, whole.
pub(crate) fn select_sessions() -> CleanupSelection {
    serde_json::from_value(json!({ "findings": [], "categories": [{ "category": SESSIONS, "except": [] }] })).unwrap()
}

/// What the module left out in the events' `ModuleFinished`, as reason key and item count, sorted.
pub(crate) fn left_out(events: &[Event]) -> Vec<(String, u32)> {
    let module = ModuleId::new("ai-assistants").unwrap();
    let mut counts: Vec<(String, u32)> = events
        .iter()
        .filter_map(|event| match event {
            Event::ModuleFinished { module: finished, left_out, .. } if *finished == module => Some(left_out),
            _ => None,
        })
        .flatten()
        .map(|count: &LeftOutCount| (count.reason.key().as_str().to_owned(), count.items))
        .collect();
    counts.sort();
    counts
}

/// The engine's parts: the module alone, the processes `processes` listed, nothing installed, a change journal that
/// knows nothing, two threads.
fn parts(processes: Vec<FakeProcess>) -> Parts {
    Parts {
        modules: vec![Box::new(AiAssistantsModule::new().unwrap())],
        clock: Arc::new(FakeClock::at(FIXTURE_NOW)),
        journal: FakeChangeJournal::default(),
        installed: FakeInstalledApps::new(vec![]),
        running: FakeRunningApps::default().with_processes(processes),
        access: unknown_access(),
        installs: no_installs(),
        threads: 2.try_into().unwrap(),
        avoid: Vec::new(),
    }
}
