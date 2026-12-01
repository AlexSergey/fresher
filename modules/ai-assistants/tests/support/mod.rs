//! The fixture homes of the ai-assistants module's tests and one run of the module on each. The processes are given
//! to the module as fakes; with none stated, the module could not tell what runs and would offer nothing.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use fresher_core::WorkingFolder;
use fresher_module_ai_assistants::AiAssistantsModule;
use fresher_testing::{FIXTURE_NOW, FakeProcess, FakeRunningApps, FixtureTree, ModuleRun, Ports, run_module};

/// The repository's `fixtures` folder.
pub(crate) fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

pub(crate) fn ai_assistants() -> AiAssistantsModule {
    AiAssistantsModule::new().unwrap()
}

/// A process of the assistant: `claude.exe`, working in `folder`.
pub(crate) fn assistant(pid: u32, folder: WorkingFolder) -> FakeProcess {
    FakeProcess { pid, name: "claude.exe".into(), folder }
}

/// The home `fixtures/homes/<name>.toml` scanned with the processes `processes` makes from the home's root, the
/// clock at `FIXTURE_NOW`.
fn scan(name: &str, processes: impl FnOnce(&Path) -> Vec<FakeProcess>) -> (FixtureTree, ModuleRun) {
    let tree = FixtureTree::from_toml(&fixtures().join("homes").join(format!("{name}.toml"))).unwrap();
    let running = FakeRunningApps::new(vec![]).with_processes(processes(tree.canonical_root()));
    let ports = Ports { running: Arc::new(running), canonical_root: true, ..Ports::at(FIXTURE_NOW) };
    let run = run_module(&ai_assistants(), &tree, &ports).unwrap();
    (tree, run)
}

/// Nothing running.
fn nothing_running(_: &Path) -> Vec<FakeProcess> {
    vec![]
}

/// Names and shapes nothing may claim.
pub(crate) fn never() -> (FixtureTree, ModuleRun) {
    scan("ai-assistants-never", nothing_running)
}

/// Sessions written to lately.
pub(crate) fn recent() -> (FixtureTree, ModuleRun) {
    scan("ai-assistants-recent", nothing_running)
}

/// Old sessions, nothing running.
pub(crate) fn old() -> (FixtureTree, ModuleRun) {
    scan("ai-assistants-old", nothing_running)
}

/// The old home with an assistant process whose working folder cannot be read.
pub(crate) fn old_unknown_folder() -> (FixtureTree, ModuleRun) {
    scan("ai-assistants-old", |_| vec![assistant(7, WorkingFolder::Unknown)])
}

/// The old home with the process table unreadable.
pub(crate) fn old_no_processes() -> (FixtureTree, ModuleRun) {
    let tree = FixtureTree::from_toml(&fixtures().join("homes/ai-assistants-old.toml")).unwrap();
    let ports =
        Ports { running: Arc::new(FakeRunningApps::new(vec![])), canonical_root: true, ..Ports::at(FIXTURE_NOW) };
    let run = run_module(&ai_assistants(), &tree, &ports).unwrap();
    (tree, run)
}

/// The busy home with an assistant working in the shop, the process of the session its file names.
pub(crate) fn busy() -> (FixtureTree, ModuleRun) {
    scan("ai-assistants-busy", |root| vec![assistant(4242, WorkingFolder::At(root.join("home/work/shop")))])
}

/// The old home with an assistant working in the shop.
pub(crate) fn old_in_use() -> (FixtureTree, ModuleRun) {
    scan("ai-assistants-old", |root| vec![assistant(7, WorkingFolder::At(root.join("home/work/shop")))])
}

/// Old sessions kept for what is inside them or whose they are.
pub(crate) fn kept() -> (FixtureTree, ModuleRun) {
    scan("ai-assistants-kept", nothing_running)
}

/// The home whose shop's project folder is a link, nothing running.
pub(crate) fn linked() -> (FixtureTree, ModuleRun) {
    scan("ai-assistants-linked", nothing_running)
}

/// The linked home with an assistant working in the shop, through the link.
pub(crate) fn linked_in_use() -> (FixtureTree, ModuleRun) {
    scan("ai-assistants-linked", |root| vec![assistant(7, WorkingFolder::At(root.join("home/work/shop")))])
}
