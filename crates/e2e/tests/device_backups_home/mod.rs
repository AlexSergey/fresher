//! What the device-backups flows share: a fixture sandbox (its marker at the top, the home `home/`) scanned by the
//! real scanner, its reader seen through the facts lens, with the `device-backups` module alone, which no other module
//! of the app shares a folder with; the real settings file, scan cache and journal in the sandbox's data folder; the
//! real `DiskCleaner` reaching only inside the sandbox folder, as sandbox mode composes it, with a fake Trash at
//! `home/.Trash` (the shared flow home of `support/home*.rs`). Full Disk Access is what a flow sets; the clock stands
//! at `FIXTURE_NOW`.

#[path = "../support/events.rs"]
mod events;
#[path = "../support/home.rs"]
#[expect(dead_code, reason = "the shared flow home keeps what the flows of other modules restart")]
mod home;
#[path = "../support/home_cleanup.rs"]
mod home_cleanup;
#[path = "../support/home_engine.rs"]
#[expect(dead_code, reason = "the helpers serve the homes that need Full Disk Access unknown")]
mod home_engine;
#[path = "../support/home_scan.rs"]
mod home_scan;
#[path = "../support/report.rs"]
mod report;

use std::sync::Arc;

use fresher_core::{Access, Capability, CleanupSelection, Event, LeftOutCount, ModuleId};
use fresher_module_device_backups::DeviceBackupsModule;
use fresher_testing::{
    FIXTURE_NOW, FakeAccess, FakeChangeJournal, FakeClock, FakeInstalledApps, FakeRunningApps, FixtureTree,
};
use serde_json::json;

use crate::support::fixtures;
pub(crate) use home::Flow;
use home_engine::{Parts, no_installs};

/// The module's one category.
pub(crate) const LOCAL_BACKUPS: &str = "device-backups.local-backups";

impl Flow {
    /// The sandbox holding `fixtures/homes/device-backups-flow.toml`, Full Disk Access `Unknown` as sandbox mode
    /// stands in for it, its engine on it.
    pub(crate) fn new() -> Self {
        Self::with_full_disk(Access::Unknown)
    }

    /// The same sandbox, Full Disk Access as the system states `full_disk`.
    pub(crate) fn with_full_disk(full_disk: Access) -> Self {
        let tree = FixtureTree::from_toml(&fixtures().join("homes").join("device-backups-flow.toml")).unwrap();
        Self::open(tree, |_| parts(full_disk))
    }
}

/// The module's category, whole.
pub(crate) fn select_backups() -> CleanupSelection {
    serde_json::from_value(json!({ "findings": [], "categories": [{ "category": LOCAL_BACKUPS, "except": [] }] }))
        .unwrap()
}

/// What the module left out in the events' `ModuleFinished`, as category, reason key and item count, sorted.
pub(crate) fn left_out(events: &[Event]) -> Vec<(String, String, u32)> {
    let module = ModuleId::new("device-backups").unwrap();
    let mut counts: Vec<(String, String, u32)> = events
        .iter()
        .filter_map(|event| match event {
            Event::ModuleFinished { module: finished, left_out, .. } if *finished == module => Some(left_out),
            _ => None,
        })
        .flatten()
        .map(|count: &LeftOutCount| {
            (count.category.as_str().to_owned(), count.reason.key().as_str().to_owned(), count.items)
        })
        .collect();
    counts.sort();
    counts
}

/// The engine's parts: the module alone, Full Disk Access as stated (every other permission not asked), nothing
/// installed or open, a change journal that knows nothing, two threads.
fn parts(full_disk: Access) -> Parts {
    let state =
        |capability| (capability, if capability == Capability::AllFiles { full_disk } else { Access::NotAsked });
    Parts {
        modules: vec![Box::new(DeviceBackupsModule::new().unwrap())],
        clock: Arc::new(FakeClock::at(FIXTURE_NOW)),
        journal: FakeChangeJournal::default(),
        installed: FakeInstalledApps::new(Vec::new()),
        running: FakeRunningApps::default(),
        access: Arc::new(FakeAccess::with(&Capability::SYSTEM.map(state))),
        installs: no_installs(),
        threads: 2.try_into().unwrap(),
        avoid: Vec::new(),
    }
}
