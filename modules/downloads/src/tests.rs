//! The module as built, and the module through `on_match` and `finish`, on a recording sink, with every system fact
//! faked and plain `Match` values in a home at `/home`.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use fresher_core::{
    ByteSize, CancelToken, EntryFacts, EntryKind, Inside, LeftOutItem, Match, Module as _, ModuleContext, NewFinding,
    PlaceSeen, Receipt, SettingsSchema, Sizes, StoredSettings, SystemFacts, SystemPorts, Timestamp,
};
use fresher_testing::{
    FakeClock, FakeCommandRunner, FakeInstallRecords, FakeInstalledApps, FakeKnownFolders, FakeRunningApps, changed_at,
    installed_app,
};

use crate::DownloadsModule;
use crate::gathered::{BUNDLES, FILES};

const DAY: u64 = 24 * 60 * 60;
const NOW: u64 = 1_767_225_600;
const GIGABYTE: u64 = 1_000_000_000;

/// Keeps everything the module reports, in order.
#[derive(Debug, Default, PartialEq, Eq)]
struct Recorded {
    findings: Vec<NewFinding>,
    left_out: Vec<LeftOutItem>,
    /// The categories with an item told as not judged, and the item.
    not_judged: Vec<(fresher_core::CategoryId, PathBuf)>,
}

impl Recorded {
    fn not_judged(&self) -> Vec<&str> {
        self.not_judged.iter().map(|(category, _)| category.as_str()).collect()
    }

    /// Each finding's identity.
    fn identities(&self) -> Vec<&str> {
        self.findings.iter().map(|finding| finding.key().identity()).collect()
    }

    /// Each left-out as its category and reason.
    fn left_out(&self) -> Vec<(&str, &str)> {
        self.left_out.iter().map(|item| (item.category.as_str(), item.reason.as_str())).collect()
    }
}

impl fresher_core::FindingSink for Recorded {
    fn push(&mut self, finding: NewFinding) {
        self.findings.push(finding);
    }

    fn left_out(&mut self, left_out: LeftOutItem) {
        self.left_out.push(left_out);
    }

    fn not_judged(&mut self, category: fresher_core::CategoryId, path: &Path) {
        self.not_judged.push((category, path.to_path_buf()));
    }
}

/// A match of `interest` at `path` under the home, of `kind` and `bytes` bytes, unchanged for `days` days.
fn entry(interest: usize, path: &str, kind: EntryKind, bytes: u64, days: u64) -> Match {
    let time = Some(Timestamp::from_secs(NOW - days * DAY));
    let size = ByteSize::new(bytes);
    Match {
        interest,
        path: Path::new("/home").join(path),
        kind,
        sizes: Sizes::complete(size, size),
        modified: time,
        changed: time,
        accessed: None,
        inside: (kind == EntryKind::Folder).then_some(Inside { newest_change: time, ..Inside::EMPTY }),
        siblings: Vec::new(),
        holds: Vec::new(),
        marker: None,
        facts: EntryFacts::REMOVABLE,
    }
}

/// A file of Downloads of `bytes` bytes, unchanged for `days` days.
fn file(name: &str, bytes: u64, days: u64) -> Match {
    entry(FILES, &format!("Downloads/{name}"), EntryKind::File, bytes, days)
}

/// A bundle of Downloads holding `holds`, nothing in it changed for `days` days.
fn bundle(name: &str, holds: &str, days: u64) -> Match {
    let folder = entry(BUNDLES, &format!("Downloads/{name}"), EntryKind::Folder, 500, days);
    Match { holds: vec![holds.into()], ..folder }
}

/// The system a scan runs with: by default nothing installed or running, no receipts, macOS 15.1, Downloads read.
struct System {
    apps: Arc<FakeInstalledApps>,
    running: Arc<FakeRunningApps>,
    installs: Arc<FakeInstallRecords>,
}

impl System {
    fn new() -> Self {
        Self {
            apps: Arc::new(FakeInstalledApps::default()),
            running: Arc::new(FakeRunningApps::default()),
            installs: Arc::new(FakeInstallRecords::default().with_version(15, 1)),
        }
    }

    fn apps(self, apps: FakeInstalledApps) -> Self {
        Self { apps: Arc::new(apps), ..self }
    }

    fn installs(self, installs: FakeInstallRecords) -> Self {
        Self { installs: Arc::new(installs), ..self }
    }

    fn running(self, running: FakeRunningApps) -> Self {
        Self { running: Arc::new(running), ..self }
    }

    /// Hands `matches` to a new module in their order, then calls `finish`.
    fn run(&self, matches: &[Match]) -> Recorded {
        let (module, cancel) = (DownloadsModule::new().unwrap(), CancelToken::new());
        let mut out = Recorded::default();
        self.gather(&module, &cancel, matches, &mut out);
        self.with_context(&module, &cancel, |cx| module.finish(&cx, &mut out).unwrap());
        out
    }

    fn gather(&self, module: &DownloadsModule, cancel: &CancelToken, matches: &[Match], out: &mut Recorded) {
        for found in matches {
            self.with_context(module, cancel, |cx| module.on_match(found, &cx, out).unwrap());
        }
    }

    fn with_context<T>(
        &self,
        module: &DownloadsModule,
        cancel: &CancelToken,
        call: impl FnOnce(ModuleContext<'_>) -> T,
    ) -> T {
        let system = SystemFacts::new(&SystemPorts {
            known_folders: Arc::new(FakeKnownFolders::home_layout(Path::new("/home"))),
            apps: Arc::<FakeInstalledApps>::clone(&self.apps),
            running: Arc::<FakeRunningApps>::clone(&self.running),
            installs: Arc::<FakeInstallRecords>::clone(&self.installs),
            files: Arc::new(fresher_testing::NoFiles),
        });
        let (clock, commands) = (FakeClock::at(NOW), FakeCommandRunner::default());
        let settings = SettingsSchema::new([module.descriptor()])
            .unwrap()
            .resolve(&StoredSettings::default())
            .module(module.descriptor().id());
        let places = [PlaceSeen::Read, PlaceSeen::Read];
        call(ModuleContext::new(&clock, &commands, &system, &settings, cancel).complete_walk().with_places(&places))
    }
}

fn firefox() -> fresher_core::InstalledApp {
    changed_at(installed_app("org.mozilla.firefox", "Firefox", "133.0").unwrap(), NOW - 10 * DAY)
}

/// A Downloads with something of every category, and of the user's.
fn every_kind() -> Vec<Match> {
    vec![
        file("report.pdf", 2_000, 400),
        file("movie.mp4.crdownload", 700, 40),
        file("song.flac.part", 300, 40),
        file("song.flac", 0, 40),
        bundle("trip.zip.download", "Info.plist", 40),
        file("Firefox 133.0.dmg", 900, 20),
        file("Firefox 140.0.dmg", 900, 20),
        file("Tool-3.1.pkg", 800, 20),
        bundle("Install macOS Sonoma.app", "Contents", 400),
        file("video.mov", 2 * GIGABYTE, 400),
        file("notes-backup.dmg", 2 * GIGABYTE, 400),
    ]
}

fn every_kind_system() -> System {
    let receipts = vec![Receipt { package_file: "Tool-3.1.pkg".into(), installed: Timestamp::from_secs(NOW - DAY) }];
    System::new()
        .apps(FakeInstalledApps::new(vec![firefox()]))
        .installs(FakeInstallRecords::default().with_version(15, 1).with_receipts(receipts))
}

mod negative {
    use fresher_core::{CancelToken, EntryKind, Inside, Match, Module as _, ModuleError, Timestamp};
    use fresher_testing::FakeInstalledApps;

    use super::{DAY, GIGABYTE, NOW, Recorded, System, bundle, entry, every_kind, file};
    use crate::DownloadsModule;
    use crate::gathered::FILES;

    /// `download`, changed 3 days ago, with `inside`.
    fn lately(inside: Inside) -> Match {
        let three_days = Some(Timestamp::from_secs(NOW - 3 * DAY));
        Match {
            inside: Some(Inside { newest_change: three_days, ..inside }),
            ..bundle("trip.zip.download", "Info.plist", 3)
        }
    }

    #[test]
    fn a_bundle_without_its_sign_is_told_as_not_judged_only_when_not_read_in_full() {
        let bundles =
            [bundle("trip.zip.download", "Contents", 40), bundle("Install macOS Sonoma.app", "Info.plist", 400)];
        let unread = bundles
            .clone()
            .map(|found| Match { inside: found.inside.map(|inside| Inside { complete: false, ..inside }), ..found });

        assert_eq!(System::new().run(&bundles), Recorded::default());
        let recorded = System::new().run(&unread);

        assert_eq!((recorded.findings.len(), recorded.left_out.len()), (0, 0));
        assert_eq!(recorded.not_judged(), ["downloads.macos-installers", "downloads.safari-resumable"]);
    }

    #[test]
    fn a_recent_item_that_fails_a_later_row_gets_that_rows_reason() {
        let chrome = fresher_testing::running_app("Google Chrome", &["com.google.Chrome"]).unwrap();
        let system = System::new().running(fresher_testing::FakeRunningApps::new(vec![chrome]));

        let recorded =
            system.run(&[file("movie.mp4.crdownload", 700, 1), lately(Inside { special: true, ..Inside::EMPTY })]);
        let unread = System::new().run(&[lately(Inside { complete: false, ..Inside::EMPTY })]);
        let foreign = System::new().run(&[lately(Inside { foreign: true, ..Inside::EMPTY })]);

        assert_eq!(recorded.findings, []);
        assert_eq!(
            recorded.left_out(),
            [
                ("downloads.unfinished", "downloads.left-out.browser-open"),
                ("downloads.safari-resumable", "downloads.left-out.special"),
            ]
        );
        assert_eq!(unread.left_out(), [("downloads.safari-resumable", "downloads.left-out.scan-again")]);
        assert_eq!(foreign.left_out(), [("downloads.safari-resumable", "downloads.left-out.not-yours")]);
        assert_eq!((unread.findings.len(), foreign.findings.len()), (0, 0));
    }

    #[test]
    fn a_recent_item_of_unknown_time_stays_left_out() {
        let future = Some(Timestamp::from_secs(NOW + DAY));

        let recorded = System::new().run(&[
            Match { changed: None, ..file("movie.mp4.crdownload", 700, 1) },
            Match { modified: future, ..file("video.mov", 2 * GIGABYTE, 400) },
            Match { inside: Some(Inside { newest_change: future, ..Inside::EMPTY }), ..lately(Inside::EMPTY) },
        ]);

        assert_eq!(recorded.findings, []);
        assert_eq!(
            recorded.left_out(),
            [
                ("downloads.unfinished", "downloads.left-out.recent"),
                ("downloads.safari-resumable", "downloads.left-out.recent"),
                ("downloads.large-untouched", "downloads.left-out.recent"),
            ]
        );
    }

    #[test]
    fn a_held_part_brings_no_placeholder() {
        let recorded = System::new().run(&[file("setup.dmg.part", 300, 3), file("setup.dmg", 0, 3)]);

        assert_eq!(recorded.identities(), ["unfinished/setup.dmg.part"]);
        assert!(recorded.findings[0].hold().is_some());
        assert_eq!(recorded.left_out, []);
    }

    #[test]
    fn a_left_out_not_about_an_open_app_has_no_subject() {
        let recorded = System::new().run(&[Match { changed: None, ..file("movie.mp4.crdownload", 700, 1) }]);

        assert_eq!(recorded.left_out.len(), 1);
        assert_eq!(recorded.left_out[0].subject, None);
    }

    #[test]
    fn nothing_is_asked_of_the_system_without_a_candidate() {
        let system = System::new();

        let recorded = system.run(&[
            file("report.pdf", 2_000, 400),
            file("notes.txt", 10, 3),
            file("old.zip", 900_000_000, 400),
            entry(FILES, "Downloads/photos", EntryKind::Folder, 2 * GIGABYTE, 400),
        ]);

        assert_eq!(recorded, Recorded::default());
        assert_eq!((system.apps.calls(), system.running.calls(), system.installs.calls()), (0, 0, 0));
    }

    #[test]
    fn a_cancelled_scan_stops_between_entries() {
        let system = System::new();
        let (module, cancel) = (DownloadsModule::new().unwrap(), CancelToken::new());
        let mut out = Recorded::default();
        system.gather(&module, &cancel, &every_kind(), &mut out);

        cancel.cancel();
        let finished = system.with_context(&module, &cancel, |cx| module.finish(&cx, &mut out));

        assert_eq!(finished, Err(ModuleError::Cancelled));
        assert_eq!(out, Recorded::default());
    }

    #[test]
    fn a_link_a_folder_of_yours_or_a_file_inside_one_is_never_claimed() {
        let recorded = System::new().run(&[
            entry(FILES, "Downloads/movie.mp4.part", EntryKind::Symlink, 100, 400),
            entry(FILES, "Downloads/photos", EntryKind::Folder, 2 * GIGABYTE, 400),
            entry(FILES, "Downloads/photos/big.mov", EntryKind::File, 2 * GIGABYTE, 400),
            entry(FILES, "Documents/big.mov", EntryKind::File, 2 * GIGABYTE, 400),
            bundle("Example.app", "Contents", 400),
            bundle("trip.download", "Contents", 400),
        ]);

        assert_eq!(recorded, Recorded::default());
    }

    #[test]
    fn installers_are_kept_while_the_apps_cannot_be_listed_and_receipts_unread_prove_nothing() {
        let system = System::new()
            .apps(FakeInstalledApps::failing("no apps"))
            .installs(fresher_testing::FakeInstallRecords::default().failing_receipts("no receipts"));

        let recorded = system.run(&[file("Tool-3.1.pkg", 800, 20)]);

        assert_eq!(recorded.findings, []);
        assert_eq!(recorded.left_out(), [("downloads.installers", "downloads.left-out.no-system")]);
    }
}

mod positive {
    use fresher_core::{
        BundleId, ByteSize, CategoryDescriptor, CategoryId, Claim, DangerLevel, GuardedFolder, Hold, KnownFolder,
        Module as _, ModuleId, Need, NewFinding, Pattern, Removal, Sizes, Subject, Text, TextArg, TextKey, Timestamp,
    };
    use fresher_testing::{FakeInstallRecords, FakeInstalledApps, changed_at, installed_app};

    use super::{DAY, GIGABYTE, NOW, System, bundle, every_kind, every_kind_system, file};
    use crate::DownloadsModule;

    #[test]
    fn a_recent_item_is_held_at_high() {
        let recorded = System::new().run(&[
            file("movie.mp4.crdownload", 700, 3),
            bundle("trip.zip.download", "Info.plist", 3),
            file("video.mov", 2 * GIGABYTE, 29),
        ]);

        let path = std::path::PathBuf::from("/home/Downloads/movie.mp4.crdownload");
        let category = CategoryDescriptor::new(
            CategoryId::new(ModuleId::new("downloads").unwrap(), "downloads.unfinished").unwrap(),
            DangerLevel::Low,
        );
        let title = Text::new(TextKey::new("downloads.title").unwrap())
            .with("name", TextArg::Text("movie.mp4.crdownload".into()));
        let reason = Text::new(TextKey::new("downloads.left-out.recent").unwrap());
        let bytes = ByteSize::new(700);
        let newest = Timestamp::from_secs(NOW - 3 * DAY);
        let expected = NewFinding::new(
            &category,
            "unfinished/movie.mp4.crdownload",
            Subject::Path(path.clone()),
            Sizes::complete(bytes, bytes),
            title,
            reason,
            Removal::MoveToTrash(path),
        )
        .held(Hold::Recent, newest);
        assert_eq!(recorded.findings[0], expected);
        assert_eq!(
            recorded.identities(),
            ["unfinished/movie.mp4.crdownload", "safari-resumable/trip.zip.download", "large-untouched/video.mov"]
        );
        let held: Vec<_> = recorded
            .findings
            .iter()
            .map(|finding| (finding.hold(), finding.danger(), finding.changed_after(), finding.reason().key().as_str()))
            .collect();
        let days_ago = |days: u64| Some(Timestamp::from_secs(NOW - days * DAY));
        let recent = "downloads.left-out.recent";
        assert_eq!(
            held,
            [
                (Some(Hold::Recent), DangerLevel::High, days_ago(3), recent),
                (Some(Hold::Recent), DangerLevel::High, days_ago(3), recent),
                (Some(Hold::Recent), DangerLevel::High, days_ago(29), recent),
            ]
        );
        assert_eq!(recorded.left_out, []);
    }

    #[test]
    fn an_open_app_is_named_in_the_left_out() {
        let chrome = fresher_testing::running_app("Google Chrome", &["com.google.Chrome"]).unwrap();
        let system = System::new().running(fresher_testing::FakeRunningApps::new(vec![chrome]));

        let recorded = system.run(&[file("movie.mp4.crdownload", 700, 40)]);

        assert_eq!(recorded.left_out.len(), 1);
        assert_eq!(recorded.left_out[0].subject.as_deref(), Some("Google Chrome"));
    }

    #[test]
    fn only_the_categories_filled_by_status_say_so() {
        let module = DownloadsModule::new().unwrap();

        let marked: Vec<&str> = module
            .descriptor()
            .categories()
            .iter()
            .filter(|category| category.by_status())
            .map(|category| category.id().as_str())
            .collect();

        assert_eq!(marked, ["downloads.installers"]);
    }

    #[test]
    fn every_category_needs_downloads() {
        let module = DownloadsModule::new().unwrap();

        let categories = module.descriptor().categories();
        assert_eq!(categories.len(), 5);
        let need = Need::required(fresher_core::Capability::Folder(GuardedFolder::Downloads));
        for category in categories {
            assert_eq!(category.needs(), [need], "{}", category.id());
        }
    }

    #[test]
    fn the_interests_are_one_item_star_and_one_whole_suffixed_star() {
        let module = DownloadsModule::new().unwrap();

        let interests = module.interests();
        assert_eq!(interests.len(), 2);
        let star = Pattern::Under(KnownFolder::Downloads, "*".into());
        assert_eq!(interests[0].pattern(), &star);
        assert_eq!(interests[0].claim(), Claim::Item);
        assert_eq!(interests[0].name_suffixes(), [] as [String; 0]);
        assert_eq!(interests[1].pattern(), &star);
        assert_eq!(interests[1].claim(), Claim::Whole);
        assert_eq!(interests[1].name_suffixes(), [".download", ".app"]);
        assert_eq!(interests[1].holds(), ["Info.plist", "Contents"]);
    }

    #[test]
    fn every_kind_is_offered_or_left_out_by_name() {
        let recorded = every_kind_system().run(&every_kind());

        assert_eq!(
            recorded.identities(),
            [
                "installers/Firefox 133.0.dmg",
                "macos-installers/Install macOS Sonoma.app",
                "installers/Tool-3.1.pkg",
                "unfinished/movie.mp4.crdownload",
                "unfinished/song.flac.part",
                "unfinished/song.flac",
                "safari-resumable/trip.zip.download",
                "large-untouched/video.mov",
            ]
        );
        assert_eq!(recorded.left_out(), [("downloads.installers", "downloads.left-out.not-older")]);
    }

    #[test]
    fn the_matches_in_two_orders_give_the_same_answers() {
        let mut reversed = every_kind();
        reversed.reverse();

        assert_eq!(every_kind_system().run(&every_kind()), every_kind_system().run(&reversed));
    }

    #[test]
    fn an_installer_proven_by_name_is_for_its_app_and_says_its_version() {
        let recorded = every_kind_system().run(&[file("Firefox 133.0.dmg", 900, 20)]);

        assert_eq!(recorded.findings.len(), 1, "{recorded:?}");
        let finding = &recorded.findings[0];
        assert_eq!(finding.app(), Some(&BundleId::new("org.mozilla.firefox").unwrap()));
        assert_eq!(finding.reason().key().as_str(), "downloads.reason.installer");
        assert_eq!(finding.reason().args()["app"], TextArg::Text("Firefox".into()));
        assert_eq!(finding.reason().args()["version"], TextArg::Text("133.0".into()));
        assert_eq!(finding.title().args()["name"], TextArg::Text("Firefox 133.0.dmg".into()));
        let path = std::path::PathBuf::from("/home/Downloads/Firefox 133.0.dmg");
        assert_eq!(finding.removal(), &Removal::MoveToTrash(path));
    }

    #[test]
    fn a_package_proven_by_its_receipt_has_no_app_and_says_when() {
        let recorded = every_kind_system().run(&[file("Tool-3.1.pkg", 800, 20)]);

        assert_eq!(recorded.findings.len(), 1, "{recorded:?}");
        let finding = &recorded.findings[0];
        assert_eq!(finding.app(), None);
        assert_eq!(finding.reason().key().as_str(), "downloads.reason.installer-receipt");
        assert_eq!(finding.reason().args()["date"], TextArg::Date(Timestamp::from_secs(NOW - DAY)));
    }

    #[test]
    fn unreadable_receipts_leave_the_name_rule_to_prove_a_package() {
        let tool = changed_at(installed_app("com.example.Tool", "Tool", "3.1").unwrap(), NOW - DAY);
        let system = System::new()
            .apps(FakeInstalledApps::new(vec![tool]))
            .installs(FakeInstallRecords::default().failing_receipts("no receipts"));

        let recorded = system.run(&[file("Tool-3.1.pkg", 800, 20), file("Tool-3.0.pkg", 800, 30)]);

        assert_eq!(recorded.identities(), ["installers/Tool-3.0.pkg", "installers/Tool-3.1.pkg"]);
        assert_eq!(system.installs.calls(), 1);
    }

    #[test]
    fn an_empty_placeholder_is_told_once_right_after_its_part() {
        let recorded = System::new().run(&[file("setup.dmg.part", 300, 40), file("setup.dmg", 0, 40)]);

        assert_eq!(recorded.identities(), ["unfinished/setup.dmg.part", "unfinished/setup.dmg"]);
        assert_eq!(recorded.findings[1].reason().key().as_str(), "downloads.reason.placeholder");
        assert_eq!(recorded.left_out, []);
    }
}
