//! One scan's view of the system: each fact gathered on the first ask and kept until the scan ends.

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use crate::{
    BundleId, CancelToken, DiskWalk, InstallRecords, InstalledApp, InstalledApps, InstalledList, KnownFolder,
    KnownFolders, LaunchAgent, ProcessEntry, Project, Receipt, RunningApps, RunningSet, Subtree, SubtreeQuery,
    SystemError, SystemVersion, TeamId, WorkingFolder,
};

use super::property_list::{self, PROPERTY_LIST_LIMIT, PropertyList};
use super::small_file::{SMALL_FILE_LIMIT, SmallFile, SmallFiles, judge};

/// The ports of the system's facts, composed by the app (the macOS adapters) or a test (the fakes).
#[derive(Clone)]
pub struct SystemPorts {
    pub known_folders: Arc<dyn KnownFolders>,
    pub apps: Arc<dyn InstalledApps>,
    pub running: Arc<dyn RunningApps>,
    pub installs: Arc<dyn InstallRecords>,
    /// The reader of the small files a module's matches showed.
    pub files: Arc<dyn SmallFiles>,
}

impl fmt::Debug for SystemPorts {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("SystemPorts").finish_non_exhaustive()
    }
}

/// The facts of the system for one scan. Lazy: a scan whose modules never ask reads nothing; each port is asked at
/// most once per scan, its answer (or its error) kept; a new scan makes a new one, so a rescan sees the system anew.
/// Nothing is written anywhere.
pub struct SystemFacts {
    ports: SystemPorts,
    apps: OnceLock<Result<InstalledList, SystemError>>,
    running: OnceLock<Result<RunningSet, SystemError>>,
    processes: OnceLock<Result<Vec<ProcessEntry>, SystemError>>,
    search: OnceLock<Result<(), SystemError>>,
    receipts: OnceLock<Result<Vec<Receipt>, SystemError>>,
    version: OnceLock<Result<SystemVersion, SystemError>>,
    projects: OnceLock<Vec<Project>>,
    walk: OnceLock<Arc<dyn DiskWalk>>,
    launch_agents: OnceLock<Vec<LaunchAgent>>,
}

/// The user's launch agents folder, under the library folder.
const LAUNCH_AGENTS: &str = "LaunchAgents";

impl SystemFacts {
    pub fn new(ports: &SystemPorts) -> Self {
        Self {
            ports: ports.clone(),
            apps: OnceLock::new(),
            running: OnceLock::new(),
            processes: OnceLock::new(),
            search: OnceLock::new(),
            receipts: OnceLock::new(),
            version: OnceLock::new(),
            projects: OnceLock::new(),
            walk: OnceLock::new(),
            launch_agents: OnceLock::new(),
        }
    }

    /// Where this system keeps `folder`.
    pub fn locate(&self, folder: KnownFolder) -> Option<PathBuf> {
        self.ports.known_folders.locate(folder)
    }

    /// The installed apps, listed on the first ask; what the listing could not read is left out.
    pub fn installed_apps(&self) -> Result<&[InstalledApp], SystemError> {
        self.installed().map(|list| list.apps.as_slice())
    }

    /// The installed apps only when the listing read every apps folder and bundle: a partial list is an error, for a
    /// module that must not take an app it could not read for one that is not installed.
    pub fn installed_apps_complete(&self) -> Result<&[InstalledApp], SystemError> {
        let list = self.installed()?;
        if list.is_complete() {
            return Ok(&list.apps);
        }
        let reason = match list.unread.len() {
            1 => "an app or a folder could not be read".to_owned(),
            count => format!("{count} apps or folders could not be read"),
        };
        Err(SystemError { reason })
    }

    /// The bundles with one of `ids` anywhere the system's index knows them, asked anew at every call (a module asks
    /// it only for what it is about to offer), after checking once per scan that the index sees every mounted volume:
    /// when it cannot, its error is answered and nothing is asked, since an empty answer would prove nothing.
    pub fn find_apps(&self, ids: &[BundleId], cancel: &CancelToken) -> Result<Vec<PathBuf>, SystemError> {
        if let Err(error) = self.search.get_or_init(|| self.ports.apps.search_complete(cancel)) {
            return Err(error.clone());
        }
        self.ports.apps.find(ids, cancel)
    }

    /// Whether the program at `file` is signed by the developer `team` (`InstalledApps::signed_by`), asked anew at
    /// every call: a module asks it right before it runs the program.
    pub fn signed_by(&self, file: &Path, team: &TeamId, cancel: &CancelToken) -> bool {
        self.ports.apps.signed_by(file, team, cancel)
    }

    /// The user's launch agents that name their program by an absolute path (`InstalledApps::launch_agents`), read
    /// from the library's `LaunchAgents` folder on the first ask and kept until the scan ends; none when the library
    /// folder is not known.
    pub fn launch_agents(&self) -> &[LaunchAgent] {
        self.launch_agents.get_or_init(|| {
            self.locate(KnownFolder::Library)
                .map(|library| self.ports.apps.launch_agents(&library.join(LAUNCH_AGENTS)))
                .unwrap_or_default()
        })
    }

    fn installed(&self) -> Result<&InstalledList, SystemError> {
        match self.apps.get_or_init(|| self.ports.apps.list()) {
            Ok(list) => Ok(list),
            Err(error) => Err(error.clone()),
        }
    }

    /// The running apps, listed on the first ask: the moment of that ask.
    pub fn running_apps(&self) -> Result<&RunningSet, SystemError> {
        match self.running.get_or_init(|| self.ports.running.list().map(RunningSet::new)) {
            Ok(running) => Ok(running),
            Err(error) => Err(error.clone()),
        }
    }

    /// Every process of the system but this one, listed on the first ask; an error when the system cannot list them.
    pub fn processes(&self) -> Result<&[ProcessEntry], SystemError> {
        match self.processes.get_or_init(|| self.ports.running.processes()) {
            Ok(processes) => Ok(processes),
            Err(error) => Err(error.clone()),
        }
    }

    /// The working folder of process `pid`, asked at every call: a process may move or end meanwhile.
    pub fn working_folder(&self, pid: u32) -> WorkingFolder {
        self.ports.running.working_folder(pid)
    }

    /// The installer receipts, read on the first ask: the packages the system installed and when.
    pub fn receipts(&self) -> Result<&[Receipt], SystemError> {
        match self.receipts.get_or_init(|| self.ports.installs.receipts()) {
            Ok(receipts) => Ok(receipts),
            Err(error) => Err(error.clone()),
        }
    }

    /// The version of the running macOS, read on the first ask.
    pub fn system_version(&self) -> Result<SystemVersion, SystemError> {
        self.version.get_or_init(|| self.ports.installs.system_version()).clone()
    }

    /// The file `name` in `folder`, read whole when it is a regular text file of at most `SMALL_FILE_LIMIT` bytes.
    /// Read anew at every call; nothing is kept, logged or written; a link is never followed. A module reads only a
    /// file its own matches showed: a name its anchored interest holds, the marker of its marker match, or a file it
    /// matched.
    pub fn small_file(&self, folder: &Path, name: &str) -> SmallFile {
        judge(self.ports.files.head(folder, name, SMALL_FILE_LIMIT + 1))
    }

    /// The asked `keys` of the property list `name` in `folder` that hold a string or a date, read whole when it is a
    /// regular file of at most `PROPERTY_LIST_LIMIT` bytes. Read anew at every call; nothing is kept, logged or
    /// written; a link is never followed. A module reads only a file its own matches showed.
    pub fn property_list(&self, folder: &Path, name: &str, keys: &[&str]) -> PropertyList {
        property_list::judge(self.ports.files.head(folder, name, PROPERTY_LIST_LIMIT + 1), keys)
    }

    /// The projects the walk found; `None` while the walk runs (they are known before any module's `finish`).
    pub fn projects(&self) -> Option<&[Project]> {
        self.projects.get().map(Vec::as_slice)
    }

    /// Sets the projects of the walk, once; a second call changes nothing. Called by the engine after the walk, with
    /// what the walk saw of them.
    pub fn set_projects(&self, projects: Vec<Project>) {
        // The first set is kept: the engine sets them once per scan.
        let _ = self.projects.set(projects);
    }

    /// Sets the walk whose tree `walked_folder` asks, once; a second call changes nothing. Called by the engine after a
    /// walk that ended well, before any module's `finish`.
    pub fn set_walk(&self, walk: Arc<dyn DiskWalk>) {
        let _ = self.walk.set(walk);
    }

    /// Whether the walk saw `path` as a folder of its tree; `false` while no walk is set (the walk failed or runs).
    /// A path inside a folder claimed whole, a link or a file is not one. No disk is read.
    pub fn walked_folder(&self, path: &Path) -> bool {
        let query = SubtreeQuery { folder: path.to_path_buf(), skip: Vec::new() };
        self.walk.get().is_some_and(|walk| walk.subtrees(&[query]).first().is_some_and(Option::is_some))
    }

    /// What the walk saw below `folder`, as one query of its tree with nothing skipped: its sizes, newest times and
    /// whether it was read in full. `None` while no walk is set, and for a path the walk does not hold as a folder.
    /// No disk is read.
    pub fn subtree(&self, folder: &Path) -> Option<Subtree> {
        let query = SubtreeQuery { folder: folder.to_path_buf(), skip: Vec::new() };
        self.walk.get().and_then(|walk| walk.subtrees(&[query]).into_iter().next().flatten())
    }
}

impl fmt::Debug for SystemFacts {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SystemFacts")
            .field("apps", &self.apps.get().map(|list| list.as_ref().map(|list| list.apps.len())))
            .field("projects", &self.projects.get().map(Vec::len))
            .finish_non_exhaustive()
    }
}

/// Facts of a system that knows nothing: no folder, no app, nothing running, no file readable (the core's own tests).
#[cfg(test)]
pub(crate) fn nothing_known() -> SystemFacts {
    struct NoFiles;

    impl SmallFiles for NoFiles {
        fn head(&self, _folder: &Path, _name: &str, _limit: usize) -> Result<Vec<u8>, crate::ReadError> {
            Err(crate::ReadError::Failed)
        }
    }

    nothing_known_but(Arc::new(NoFiles))
}

/// Facts of a system that knows nothing but the small files `files` reads (the core's own tests).
#[cfg(test)]
pub(crate) fn nothing_known_but(files: Arc<dyn SmallFiles>) -> SystemFacts {
    #[derive(Debug)]
    struct Nothing;

    impl KnownFolders for Nothing {
        fn locate(&self, _folder: KnownFolder) -> Option<PathBuf> {
            None
        }
    }

    impl InstalledApps for Nothing {
        fn list(&self) -> Result<InstalledList, SystemError> {
            Ok(InstalledList::default())
        }

        fn find(&self, _ids: &[BundleId], _cancel: &CancelToken) -> Result<Vec<PathBuf>, SystemError> {
            Ok(Vec::new())
        }

        fn search_complete(&self, _cancel: &CancelToken) -> Result<(), SystemError> {
            Ok(())
        }
    }

    impl RunningApps for Nothing {
        fn list(&self) -> Result<Vec<crate::RunningApp>, SystemError> {
            Ok(Vec::new())
        }
    }

    impl InstallRecords for Nothing {
        fn receipts(&self) -> Result<Vec<Receipt>, SystemError> {
            Ok(Vec::new())
        }

        fn system_version(&self) -> Result<SystemVersion, SystemError> {
            Ok(SystemVersion { major: 15, minor: 0 })
        }
    }

    SystemFacts::new(&SystemPorts {
        known_folders: Arc::new(Nothing),
        apps: Arc::new(Nothing),
        running: Arc::new(Nothing),
        installs: Arc::new(Nothing),
        files,
    })
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use crate::{
        BundleId, CancelToken, DiskWalk, InstallRecords, InstalledApp, InstalledApps, InstalledList, KnownFolder,
        KnownFolders, LaunchAgent, ProcessEntry, ReadError, Receipt, RunningApp, RunningApps, SmallFiles, Subtree,
        SubtreeQuery, SystemError, SystemPorts, SystemVersion, Timestamp,
    };

    /// Counts the asks; answers one app and one running app, or an error; with `partial`, a bundle left unread; with
    /// `blind`, a search that cannot see every volume. The search's checks are counted on their own.
    #[derive(Debug, Default)]
    struct Counting {
        asked: AtomicUsize,
        searched: AtomicUsize,
        processes: AtomicUsize,
        agents: AtomicUsize,
        fails: bool,
        partial: bool,
        blind: bool,
    }

    impl Counting {
        fn answer<T>(&self, value: T) -> Result<T, SystemError> {
            self.asked.fetch_add(1, Ordering::SeqCst);
            if self.fails { Err(SystemError { reason: "refused".into() }) } else { Ok(value) }
        }
    }

    impl KnownFolders for Counting {
        fn locate(&self, folder: KnownFolder) -> Option<PathBuf> {
            match folder {
                KnownFolder::Home => Some(PathBuf::from("/home")),
                KnownFolder::Library => Some(PathBuf::from("/home/Library")),
                _ => None,
            }
        }
    }

    impl InstalledApps for Counting {
        fn list(&self) -> Result<InstalledList, SystemError> {
            let app = InstalledApp {
                bundle_id: BundleId::new("com.example.App").unwrap(),
                team_id: None,
                name: "App".into(),
                version: None,
                build: None,
                path: "/Applications/App.app".into(),
                helpers: Vec::new(),
                changed: None,
            };
            let unread = if self.partial { vec![PathBuf::from("/Applications/Broken.app")] } else { Vec::new() };
            self.answer(InstalledList { apps: vec![app], unread })
        }

        fn find(&self, ids: &[BundleId], _cancel: &CancelToken) -> Result<Vec<PathBuf>, SystemError> {
            let found = ids.iter().map(|id| PathBuf::from(format!("/Volumes/Drive/{id}.app"))).collect();
            self.answer(found)
        }

        fn search_complete(&self, _cancel: &CancelToken) -> Result<(), SystemError> {
            self.searched.fetch_add(1, Ordering::SeqCst);
            if self.blind { Err(SystemError { reason: "a volume is not indexed".into() }) } else { Ok(()) }
        }

        fn launch_agents(&self, folder: &Path) -> Vec<LaunchAgent> {
            self.agents.fetch_add(1, Ordering::SeqCst);
            vec![LaunchAgent { plist: folder.join("agent.plist"), program: "/Applications/App.app/agent".into() }]
        }
    }

    impl RunningApps for Counting {
        fn list(&self) -> Result<Vec<RunningApp>, SystemError> {
            self.answer(vec![RunningApp {
                name: "App".into(),
                bundle_ids: vec![BundleId::new("com.example.App").unwrap()],
            }])
        }

        fn processes(&self) -> Result<Vec<ProcessEntry>, SystemError> {
            self.processes.fetch_add(1, Ordering::SeqCst);
            Ok(vec![ProcessEntry { pid: 7, name: Some("tool".into()) }])
        }
    }

    impl InstallRecords for Counting {
        fn receipts(&self) -> Result<Vec<Receipt>, SystemError> {
            self.answer(vec![Receipt { package_file: "Tool.pkg".into(), installed: Timestamp::from_secs(7) }])
        }

        fn system_version(&self) -> Result<SystemVersion, SystemError> {
            self.answer(SystemVersion { major: 15, minor: 4 })
        }
    }

    struct NoFiles;

    impl SmallFiles for NoFiles {
        fn head(&self, _folder: &Path, _name: &str, _limit: usize) -> Result<Vec<u8>, ReadError> {
            Err(ReadError::Failed)
        }
    }

    /// A walk whose tree holds the folders `held`; it never walks.
    struct Held(Vec<PathBuf>);

    impl DiskWalk for Held {
        fn clear_cache(&self) -> Result<(), crate::WalkError> {
            Ok(())
        }

        fn walk(
            &self,
            _request: &crate::WalkRequest<'_>,
            _cancel: &CancelToken,
            _on_match: &mut dyn FnMut(crate::Match),
            _on_progress: &mut dyn FnMut(crate::WalkProgress),
        ) -> Result<crate::WalkSummary, crate::WalkError> {
            Err(crate::WalkError::Cancelled)
        }

        fn commit(&self, _claims: &[crate::ClaimedPath]) -> Result<Arc<dyn crate::DiskState>, crate::WalkError> {
            Err(crate::WalkError::Cancelled)
        }

        fn subtrees(&self, queries: &[SubtreeQuery]) -> Vec<Option<Subtree>> {
            let seen = Subtree {
                sizes: crate::Sizes::complete(crate::ByteSize::new(1), crate::ByteSize::new(1)),
                newest: None,
                newest_file: None,
                complete: true,
            };
            queries.iter().map(|query| self.0.contains(&query.folder).then_some(seen)).collect()
        }
    }

    fn ports(counting: &Arc<Counting>) -> SystemPorts {
        SystemPorts {
            known_folders: Arc::clone(counting) as Arc<dyn KnownFolders>,
            apps: Arc::clone(counting) as Arc<dyn InstalledApps>,
            running: Arc::clone(counting) as Arc<dyn RunningApps>,
            installs: Arc::clone(counting) as Arc<dyn InstallRecords>,
            files: Arc::new(NoFiles),
        }
    }

    mod negative {
        use std::path::Path;
        use std::sync::Arc;
        use std::sync::atomic::Ordering;

        use super::{Counting, Held, ports};
        use crate::{BundleId, CancelToken, KnownFolder, Project, SystemError, SystemFacts};

        #[test]
        fn facts_never_asked_ask_nothing() {
            let counting = Arc::new(Counting::default());

            let facts = SystemFacts::new(&ports(&counting));

            assert_eq!(facts.projects(), None);
            assert_eq!(facts.locate(KnownFolder::Trash), None);
            assert_eq!(counting.asked.load(Ordering::SeqCst), 0);
            assert_eq!(counting.agents.load(Ordering::SeqCst), 0);
            assert!(format!("{facts:?}").contains("SystemFacts"));
        }

        #[test]
        fn the_processes_of_a_port_that_lists_none_are_an_error() {
            let facts = super::super::nothing_known();

            assert_eq!(facts.processes(), Err(SystemError { reason: "the processes are not listed".into() }));
            assert_eq!(facts.working_folder(1), crate::WorkingFolder::Unknown);
        }

        #[test]
        fn an_error_is_answered_to_every_ask_and_asked_once() {
            let counting = Arc::new(Counting { fails: true, ..Counting::default() });
            let facts = SystemFacts::new(&ports(&counting));
            let refused = SystemError { reason: "refused".into() };

            for _ in 0..3 {
                assert_eq!(facts.installed_apps(), Err(refused.clone()));
                assert_eq!(facts.installed_apps_complete(), Err(refused.clone()));
                assert_eq!(facts.running_apps().map(|set| set.owner_of(Path::new("/"))), Err(refused.clone()));
            }
            assert_eq!(counting.asked.load(Ordering::SeqCst), 2);
        }

        #[test]
        fn a_receipts_or_version_error_is_kept_and_answered_again() {
            let counting = Arc::new(Counting { fails: true, ..Counting::default() });
            let facts = SystemFacts::new(&ports(&counting));
            let refused = SystemError { reason: "refused".into() };

            for _ in 0..3 {
                assert_eq!(facts.receipts(), Err(refused.clone()));
                assert_eq!(facts.system_version(), Err(refused.clone()));
            }
            assert_eq!(counting.asked.load(Ordering::SeqCst), 2);
        }

        #[test]
        fn a_partial_list_is_an_error_only_when_asked_complete() {
            let counting = Arc::new(Counting { partial: true, ..Counting::default() });
            let facts = SystemFacts::new(&ports(&counting));

            assert_eq!(facts.installed_apps().unwrap().len(), 1);
            let error = facts.installed_apps_complete().unwrap_err();
            assert_eq!(error.reason, "an app or a folder could not be read");
            assert_eq!(counting.asked.load(Ordering::SeqCst), 1);
        }

        #[test]
        fn an_incomplete_search_is_answered_without_finding_and_checked_once() {
            let counting = Arc::new(Counting { blind: true, ..Counting::default() });
            let facts = SystemFacts::new(&ports(&counting));
            let ids = [BundleId::new("com.example.App").unwrap()];

            for _ in 0..2 {
                assert_eq!(
                    facts.find_apps(&ids, &CancelToken::new()),
                    Err(SystemError { reason: "a volume is not indexed".into() })
                );
            }
            assert_eq!(counting.searched.load(Ordering::SeqCst), 1);
            assert_eq!(counting.asked.load(Ordering::SeqCst), 0);
        }

        #[test]
        fn no_walk_set_answers_no_folder() {
            let facts = SystemFacts::new(&ports(&Arc::new(Counting::default())));

            assert!(!facts.walked_folder(Path::new("/p")));
        }

        #[test]
        fn a_path_the_walk_does_not_hold_is_no_folder() {
            let facts = SystemFacts::new(&ports(&Arc::new(Counting::default())));
            facts.set_walk(Arc::new(Held(vec!["/p".into()])));

            assert!(!facts.walked_folder(Path::new("/q")));
        }

        #[test]
        fn no_walk_set_answers_no_subtree() {
            let facts = SystemFacts::new(&ports(&Arc::new(Counting::default())));

            assert_eq!(facts.subtree(Path::new("/p")), None);
        }

        #[test]
        fn a_path_the_walk_does_not_hold_has_no_subtree() {
            let facts = SystemFacts::new(&ports(&Arc::new(Counting::default())));
            facts.set_walk(Arc::new(Held(vec!["/p".into()])));

            assert_eq!(facts.subtree(Path::new("/q")), None);
        }

        #[test]
        fn a_second_walk_set_changes_nothing() {
            let facts = SystemFacts::new(&ports(&Arc::new(Counting::default())));
            facts.set_walk(Arc::new(Held(vec!["/p".into()])));
            facts.set_walk(Arc::new(Held(vec!["/q".into()])));

            assert!(!facts.walked_folder(Path::new("/q")));
            assert!(facts.walked_folder(Path::new("/p")));
        }

        #[test]
        fn the_projects_are_set_once() {
            let facts = SystemFacts::new(&ports(&Arc::new(Counting::default())));
            let project = Project {
                root: "/p".into(),
                kinds: Vec::new(),
                artifacts: Vec::new(),
                caches: Vec::new(),
                tagged: Vec::new(),
                last_activity: crate::LastChange::Unknown,
            };

            facts.set_projects(vec![project.clone()]);
            facts.set_projects(Vec::new());

            assert_eq!(facts.projects(), Some([project].as_slice()));
        }
    }

    mod positive {
        use std::path::{Path, PathBuf};
        use std::sync::Arc;
        use std::sync::atomic::Ordering;

        use super::{Counting, Held, ports};
        use crate::{BundleId, CancelToken, KnownFolder, SystemFacts, SystemVersion};

        #[test]
        fn a_folder_of_the_walk_is_walked() {
            let facts = SystemFacts::new(&ports(&Arc::new(Counting::default())));
            facts.set_walk(Arc::new(Held(vec!["/p".into()])));

            assert!(facts.walked_folder(Path::new("/p")));
        }

        #[test]
        fn a_folder_of_the_walk_has_its_subtree() {
            let facts = SystemFacts::new(&ports(&Arc::new(Counting::default())));
            facts.set_walk(Arc::new(Held(vec!["/p".into()])));

            let subtree = facts.subtree(Path::new("/p")).unwrap();

            assert_eq!(subtree.sizes.allocated, crate::ByteSize::new(1));
            assert!(subtree.complete);
        }

        #[test]
        fn finding_apps_checks_the_search_once_and_asks_the_port_at_every_call() {
            let counting = Arc::new(Counting::default());
            let facts = SystemFacts::new(&ports(&counting));
            let ids = [BundleId::new("com.example.App").unwrap()];

            for _ in 0..2 {
                assert_eq!(
                    facts.find_apps(&ids, &CancelToken::new()),
                    Ok(vec![PathBuf::from("/Volumes/Drive/com.example.App.app")])
                );
            }
            assert_eq!(counting.asked.load(Ordering::SeqCst), 2);
            assert_eq!(counting.searched.load(Ordering::SeqCst), 1);
        }

        #[test]
        fn the_launch_agents_are_read_from_the_library_once_per_scan() {
            let counting = Arc::new(Counting::default());
            let facts = SystemFacts::new(&ports(&counting));

            for _ in 0..2 {
                let agents = facts.launch_agents();
                assert_eq!(agents.len(), 1);
                assert_eq!(agents[0].plist, Path::new("/home/Library/LaunchAgents/agent.plist"));
            }
            assert_eq!(counting.agents.load(Ordering::SeqCst), 1);
        }

        #[test]
        fn the_processes_are_listed_once_per_scan() {
            let counting = Arc::new(Counting::default());
            let facts = SystemFacts::new(&ports(&counting));

            for _ in 0..3 {
                assert_eq!(facts.processes().unwrap().len(), 1);
            }
            assert_eq!(counting.processes.load(Ordering::SeqCst), 1);
        }

        #[test]
        fn receipts_and_the_version_are_asked_once_per_scan() {
            let counting = Arc::new(Counting::default());
            let facts = SystemFacts::new(&ports(&counting));

            for _ in 0..2 {
                assert_eq!(facts.receipts().unwrap().len(), 1);
                assert_eq!(facts.system_version(), Ok(SystemVersion { major: 15, minor: 4 }));
            }
            assert_eq!(counting.asked.load(Ordering::SeqCst), 2);
        }

        #[test]
        fn two_asks_in_one_scan_ask_once_and_a_new_scan_asks_again() {
            let counting = Arc::new(Counting::default());
            let ports = ports(&counting);
            let facts = SystemFacts::new(&ports);

            for _ in 0..2 {
                assert_eq!(facts.installed_apps().unwrap().len(), 1);
                assert_eq!(facts.installed_apps_complete().unwrap().len(), 1);
                assert_eq!(facts.running_apps().unwrap().owner_of(Path::new("/c/com.example.App")), Some("App"));
            }
            assert_eq!(counting.asked.load(Ordering::SeqCst), 2);
            assert_eq!(facts.locate(KnownFolder::Home), Some(PathBuf::from("/home")));

            let next = SystemFacts::new(&ports);
            next.installed_apps().unwrap();
            assert_eq!(counting.asked.load(Ordering::SeqCst), 3);
        }
    }
}
