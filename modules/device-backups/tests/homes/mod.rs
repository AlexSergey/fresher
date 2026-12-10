//! The fixture homes of the device-backups module and one run of the module on each.
//!
//! Each home holds backups under its `Library/Application Support/MobileSync/Backup`, built from the published format
//! of a backup with invented values. Facts the disk cannot be made to show (a socket, the system's owner, a status
//! change in the past or the future) are stated, and the run reads them through the facts lens.

use std::path::{Path, PathBuf};

use fresher_testing::{FIXTURE_NOW, FixtureTree, ModuleRun, Ports, run_module};

use crate::support::device_backups;

/// Every home, negative ones first.
pub(crate) const HOMES: [&str; 4] = ["not-claimed", "left-out", "held", "offered"];

/// The repository's `fixtures` folder.
pub(crate) fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

/// The clock at `FIXTURE_NOW`, every setting at its default, the home's files read from the disk.
pub(crate) fn ports() -> Ports {
    Ports::at(FIXTURE_NOW)
}

/// The home `fixtures/homes/device-backups-<name>.toml` scanned with `ports`.
pub(crate) fn run(name: &str, ports: &Ports) -> (FixtureTree, ModuleRun) {
    let path = fixtures().join("homes").join(format!("device-backups-{name}.toml"));
    let tree = FixtureTree::from_toml(&path).unwrap();
    let run = run_module(&device_backups(), &tree, ports).unwrap();
    (tree, run)
}
