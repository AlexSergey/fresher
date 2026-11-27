//! One scan's view of the system: each fact gathered on the first ask and kept until the scan ends.

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use crate::{
    BundleId, CancelToken, InstallRecords, InstalledApp, InstalledApps, InstalledList, KnownFolder, KnownFolders,
    LaunchAgent, Project, Receipt, RunningApps, RunningSet, SystemError, SystemVersion, TeamId,
};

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
    search: OnceLock<Result<(), SystemError>>,
    receipts: OnceLock<Result<Vec<Receipt>, SystemError>>,
    version: OnceLock<Result<SystemVersion, SystemError>>,
    projects: OnceLock<Vec<Project>>,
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
            search: OnceLock::new(),
            receipts: OnceLock::new(),
            version: OnceLock::new(),
            projects: OnceLock::new(),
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
        BundleId, CancelToken, InstallRecords, InstalledApp, InstalledApps, InstalledList, KnownFolder, KnownFolders,
        LaunchAgent, ReadError, Receipt, RunningApp, RunningApps, SmallFiles, SystemError, SystemPorts, SystemVersion,
        Timestamp,
    };

    /// Counts the asks; answers one app and one running app, or an error; with `partial`, a bundle left unread; with
    /// `blind`, a search that cannot see every volume. The search's checks are counted on their own.
    #[derive(Debug, Default)]
    struct Counting {
        asked: AtomicUsize,
        searched: AtomicUsize,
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

        use super::{Counting, ports};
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
        fn the_projects_are_set_once() {
            let facts = SystemFacts::new(&ports(&Arc::new(Counting::default())));
            let project = Project {
                root: "/p".into(),
                kinds: Vec::new(),
                artifacts: Vec::new(),
                caches: Vec::new(),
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

        use super::{Counting, ports};
        use crate::{BundleId, CancelToken, KnownFolder, SystemFacts, SystemVersion};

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
