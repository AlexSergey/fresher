//! Tests of the history in the engine: the points file and the journal read only when asked, what may be shown
//! decided by the registry and the ignore lists at the moment of the ask, and the findings read from both.

use std::sync::Arc;

use fresher_core::history::{FindingSubject, History, ScanComparison, ScanPair};
use fresher_core::{
    ByteSize, DangerLevel, PastApp, PastCategory, PastFolder, PastPoint, PointOutcome, PointSize, PointVolume,
    Timestamp,
};
use fresher_testing::MemoryCleanupJournal;
use serde_json::json;

use crate::Engine;
use crate::cleanup::testing::{item, record};
use crate::testing::{Fixture, MemorySettings, RecordingPoints, START, ScriptedWalk, TestModule, category};

const MB: u64 = 1_000_000;
const DAY: u64 = 86_400;
/// When the older scan ended.
const THEN: u64 = START - 10 * DAY;
/// When the newer scan ended.
const NOW: u64 = START - DAY;
/// When the middle one of three scans ended.
const MID: u64 = THEN + 4 * DAY;
/// When `alpha.caches` was cleaned, between the oldest and the middle scan.
const CLEANED: u64 = THEN + DAY;

fn mb(size: u64) -> PointSize {
    PointSize { bytes: ByteSize::new(size * MB), partial: false }
}

/// A scan made at `at`: the disk `used` MB used of 100 000, and each category, folder and the app at its MB.
fn point(at: u64, used: u64, categories: &[(&str, u64)], folders: &[(&str, u64)], app: u64) -> PastPoint {
    PastPoint {
        at: Timestamp::from_secs(at),
        macos: None,
        outcome: PointOutcome::Completed,
        volume: Some(PointVolume {
            used: ByteSize::new(used * MB),
            free: ByteSize::new((100_000 - used) * MB),
            capacity: ByteSize::new(100_000 * MB),
        }),
        categories: categories
            .iter()
            .map(|&(id, size)| PastCategory {
                id: id.into(),
                revision: 1,
                size: mb(size),
                whole: Some(mb(size)),
                without: None,
            })
            .collect(),
        empty: Vec::new(),
        apps: vec![PastApp {
            id: "com.example.app".into(),
            name: "Example".into(),
            installed: true,
            size: mb(10),
            data: Some(mb(app)),
            without: None,
            names: Some(1),
        }],
        folders: folders
            .iter()
            .map(|&(name, size)| PastFolder { name: name.into(), size: mb(size), without: None })
            .collect(),
    }
}

/// Two scans: every category, folder and the app grew between them; `gone.thing` is a category no module knows now.
fn kept() -> Vec<PastPoint> {
    vec![
        point(
            THEN,
            10_000,
            &[("alpha.caches", 100), ("alpha.logs", 100), ("beta.deps", 100), ("gone.thing", 100)],
            &[("Projects", 100), ("Recordings", 100)],
            100,
        ),
        point(
            NOW,
            11_000,
            &[("alpha.caches", 400), ("alpha.logs", 500), ("beta.deps", 600), ("gone.thing", 900)],
            &[("Projects", 600), ("Recordings", 900)],
            400,
        ),
    ]
}

/// Three scans: every category and `Projects` grew at each, `Recordings` shrank at the newest, the app did not move.
fn growing() -> Vec<PastPoint> {
    let all = |caches, logs, deps| [("alpha.caches", caches), ("alpha.logs", logs), ("beta.deps", deps)];
    vec![
        point(THEN, 10_000, &all(100, 100, 100), &[("Projects", 100), ("Recordings", 100)], 100),
        point(MID, 10_500, &all(300, 400, 200), &[("Projects", 300), ("Recordings", 900)], 100),
        point(NOW, 11_000, &all(600, 700, 400), &[("Projects", 600), ("Recordings", 500)], 100),
    ]
}

/// Three scans: `alpha.caches` lost the 700 MB cleaned at [`CLEANED`], then grew by 500 MB; nothing else moved.
fn cleaned_and_grown() -> Vec<PastPoint> {
    vec![
        point(THEN, 10_000, &[("alpha.caches", 800)], &[], 100),
        point(MID, 9_300, &[("alpha.caches", 100)], &[], 100),
        point(NOW, 9_800, &[("alpha.caches", 600)], &[], 100),
    ]
}

/// A journal holding the cleanup of 700 MB of `alpha.caches` at [`CLEANED`].
fn cleaned_journal() -> MemoryCleanupJournal {
    let journal = MemoryCleanupJournal::default();
    record(&journal, CLEANED, vec![item(0, "alpha.caches", "/home/cache", 700 * MB)]);
    journal
}

/// The findings by their subject's id or name, with the MB each grew by, the largest first.
fn found(history: &History) -> Vec<(&str, u64)> {
    history.findings.iter().map(|finding| (subject(&finding.subject), finding.by.bytes() / MB)).collect()
}

fn subject(subject: &FindingSubject) -> &str {
    match subject {
        FindingSubject::Category { category, .. } => category.as_str(),
        FindingSubject::App { name } | FindingSubject::Folder { name } => name,
    }
}

/// `alpha` finds caches and logs, the logs counted by status; `beta` finds dependencies.
fn fixture(walk: ScriptedWalk, points: RecordingPoints, settings: &[(&str, serde_json::Value)]) -> Fixture {
    let alpha = TestModule::builder("alpha")
        .category("alpha.caches", DangerLevel::Safe)
        .described(category("alpha.logs", DangerLevel::Safe).counted_by_status());
    let beta = TestModule::builder("beta").category("beta.deps", DangerLevel::Safe);
    Fixture::new(walk).module(alpha).module(beta).points(points).settings(MemorySettings::with(settings))
}

/// An engine over the two scans kept, with the ignore lists `settings`.
fn engine(settings: &[(&str, serde_json::Value)]) -> Engine {
    fixture(ScriptedWalk::new(), RecordingPoints::with_past(kept()), settings).engine()
}

fn pair() -> ScanPair {
    ScanPair { from: Timestamp::from_secs(THEN), to: Timestamp::from_secs(NOW) }
}

/// The ids of the tiles.
fn tiles(engine: &Engine) -> Vec<&'static str> {
    engine.history().categories.iter().map(|series| series.category.as_str()).collect()
}

/// The categories compared, with the MB each moved by.
fn compared(comparison: &ScanComparison) -> Vec<(&'static str, u64)> {
    comparison.categories.iter().map(|change| (change.category.as_str(), change.moved.by.bytes() / MB)).collect()
}

/// The apps and folders compared, with the MB each moved by.
fn places(comparison: &ScanComparison) -> Vec<(&str, u64)> {
    comparison.places.iter().map(|place| (place.name.as_str(), place.moved.by.bytes() / MB)).collect()
}

/// What was cleaned between the two scans, in MB, the journal holding `journal`.
fn cleaned(journal: MemoryCleanupJournal) -> u64 {
    let engine = fixture(ScriptedWalk::new(), RecordingPoints::with_past(kept()), &[]).journal(journal).engine();
    engine.compare_scans(pair()).unwrap().cleaned.bytes() / MB
}

mod negative {
    use fresher_core::history::HistoryProblem;
    use fresher_core::{CleanupJournal as _, PointsError, PutBackOutcome, PutBackRecord};

    use super::*;

    #[test]
    fn nothing_reads_the_history_until_it_is_asked() {
        let fixture = fixture(ScriptedWalk::new(), RecordingPoints::with_past(kept()), &[]);
        let (points, journal) = (Arc::clone(&fixture.points), Arc::clone(&fixture.journal));
        let engine = fixture.engine();

        engine.overview().unwrap();
        engine.settings().unwrap();
        engine.modules();
        engine.status().unwrap();

        assert_eq!((points.reads(), journal.reads()), (0, 0));
    }

    #[test]
    fn a_history_of_a_newer_version_is_a_problem_with_no_scan() {
        let points = RecordingPoints::failing_past(PointsError::NewerVersion);
        let engine = fixture(ScriptedWalk::new(), points, &[]).engine();

        let history = engine.history();

        assert_eq!(history.problem, Some(HistoryProblem::Newer));
        assert_eq!((history.scans, history.categories, history.pair), (vec![], vec![], None));
        assert_eq!(engine.compare_scans(pair()), None);
    }

    #[test]
    fn an_unreadable_history_is_a_problem_with_no_scan() {
        let points = RecordingPoints::failing_past(PointsError::Unreadable);
        let engine = fixture(ScriptedWalk::new(), points, &[]).engine();

        let history = engine.history();

        assert_eq!(history.problem, Some(HistoryProblem::Unreadable));
        assert_eq!((history.scans, history.used, history.pair), (vec![], vec![], None));
        assert_eq!(engine.compare_scans(pair()), None);
    }

    #[test]
    fn a_category_ignored_now_is_in_neither_the_tiles_nor_the_comparison() {
        let engine = engine(&[("core.ignore.categories", json!(["beta.deps"]))]);

        assert_eq!(tiles(&engine), ["alpha.caches"]);
        assert_eq!(compared(&engine.compare_scans(pair()).unwrap()), [("alpha.caches", 300)]);
    }

    #[test]
    fn a_category_of_a_module_ignored_now_is_not_shown() {
        let engine = engine(&[("core.ignore.modules", json!(["beta"]))]);

        assert_eq!(tiles(&engine), ["alpha.caches"]);
        assert_eq!(compared(&engine.compare_scans(pair()).unwrap()), [("alpha.caches", 300)]);
    }

    #[test]
    fn a_folder_ignored_now_is_not_compared() {
        let engine = engine(&[("core.ignore.paths", json!(["/home/Projects", "/home/Recordings/old"]))]);

        let comparison = engine.compare_scans(pair()).unwrap();

        assert_eq!(places(&comparison), [("Recordings", 800), ("Example", 300)]);
    }

    #[test]
    fn a_category_counted_by_status_has_no_tile_and_is_not_compared() {
        let engine = engine(&[]);

        assert!(!tiles(&engine).contains(&"alpha.logs"));
        assert!(!compared(&engine.compare_scans(pair()).unwrap()).iter().any(|(id, _)| *id == "alpha.logs"));
    }

    #[test]
    fn a_pair_no_longer_kept_answers_none() {
        let fixture = fixture(ScriptedWalk::new(), RecordingPoints::with_past(kept()), &[]);
        let journal = Arc::clone(&fixture.journal);
        let engine = fixture.engine();
        let gone = ScanPair { from: Timestamp::from_secs(THEN - DAY), to: Timestamp::from_secs(NOW) };
        let same = ScanPair { from: Timestamp::from_secs(NOW), to: Timestamp::from_secs(NOW) };

        assert_eq!(engine.compare_scans(gone), None);
        assert_eq!(engine.compare_scans(same), None);
        assert_eq!(journal.reads(), 0);
    }

    #[test]
    fn what_was_cleaned_before_or_after_the_two_scans_is_not_counted() {
        let journal = MemoryCleanupJournal::default();
        record(&journal, THEN - 1, vec![item(0, "alpha.caches", "/home/a", 1_000 * MB)]);
        record(&journal, THEN + DAY, vec![item(0, "alpha.caches", "/home/b", 200 * MB)]);
        record(&journal, NOW + 1, vec![item(0, "alpha.caches", "/home/c", 4_000 * MB)]);

        assert_eq!(cleaned(journal), 200);
    }

    #[test]
    fn what_was_put_back_is_not_counted_as_cleaned() {
        let journal = MemoryCleanupJournal::default();
        let items = vec![item(0, "alpha.caches", "/home/a", 200 * MB), item(1, "beta.deps", "/home/b", 50 * MB)];
        let id = record(&journal, THEN + DAY, items);
        let at = Timestamp::from_secs(THEN + 2 * DAY);
        journal
            .put_back(&PutBackRecord { cleanup: id, index: 0, at, outcome: PutBackOutcome::PutBack, back: vec![] })
            .unwrap();

        assert_eq!(cleaned(journal), 50);
    }
    #[test]
    fn a_history_that_cannot_be_read_reads_no_journal_and_finds_nothing() {
        let points = RecordingPoints::failing_past(PointsError::Unreadable);
        let fixture = fixture(ScriptedWalk::new(), points, &[]).journal(cleaned_journal());
        let journal = Arc::clone(&fixture.journal);

        let history = fixture.engine().history();

        assert_eq!((history.findings, journal.reads()), (vec![], 0));
    }

    #[test]
    fn a_history_of_two_scans_finds_nothing() {
        let journal = MemoryCleanupJournal::default();
        record(&journal, THEN + DAY, vec![item(0, "alpha.caches", "/home/a", 700 * MB)]);
        let fixture = fixture(ScriptedWalk::new(), RecordingPoints::with_past(kept()), &[]).journal(journal);
        let journal = Arc::clone(&fixture.journal);

        let history = fixture.engine().history();

        assert_eq!((history.findings, journal.reads()), (vec![], 0));
    }

    #[test]
    fn a_category_ignored_now_has_no_finding() {
        let settings = [("core.ignore.categories", json!(["alpha.caches"]))];
        let engine = fixture(ScriptedWalk::new(), RecordingPoints::with_past(growing()), &settings).engine();

        assert_eq!(found(&engine.history()), [("Projects", 500), ("beta.deps", 300)]);
    }

    #[test]
    fn a_folder_ignored_now_has_no_finding() {
        let settings = [("core.ignore.paths", json!(["/home/Projects"]))];
        let engine = fixture(ScriptedWalk::new(), RecordingPoints::with_past(growing()), &settings).engine();

        assert_eq!(found(&engine.history()), [("alpha.caches", 500), ("beta.deps", 300)]);
    }

    #[test]
    fn a_category_counted_by_status_has_no_finding() {
        let engine = fixture(ScriptedWalk::new(), RecordingPoints::with_past(growing()), &[]).engine();

        assert!(!found(&engine.history()).iter().any(|(id, _)| *id == "alpha.logs"));
    }

    #[test]
    fn a_cleanup_put_back_before_the_next_scan_does_not_come_back() {
        let journal = cleaned_journal();
        let id = journal.recorded()[0].cleanup;
        let at = Timestamp::from_secs(CLEANED + 1);
        journal
            .put_back(&PutBackRecord { cleanup: id, index: 0, at, outcome: PutBackOutcome::PutBack, back: vec![] })
            .unwrap();
        let points = RecordingPoints::with_past(cleaned_and_grown());
        let engine = fixture(ScriptedWalk::new(), points, &[]).journal(journal).engine();

        assert_eq!(engine.history().findings, vec![]);
    }

    #[test]
    fn a_cleanup_put_back_does_not_come_back() {
        let journal = MemoryCleanupJournal::default();
        let items =
            vec![item(0, "alpha.caches", "/home/old", 200 * MB), item(1, "alpha.caches", "/home/new", 500 * MB)];
        let id = record(&journal, CLEANED, items);
        let at = Timestamp::from_secs(MID + DAY);
        journal
            .put_back(&PutBackRecord { cleanup: id, index: 1, at, outcome: PutBackOutcome::PutBack, back: vec![] })
            .unwrap();
        let points = RecordingPoints::with_past(cleaned_and_grown());
        let engine = fixture(ScriptedWalk::new(), points, &[]).journal(journal).engine();

        assert_eq!(engine.history().findings, vec![]);
    }

    #[test]
    fn a_put_back_of_a_cleanup_before_the_oldest_scan_does_not_come_back() {
        let journal = cleaned_journal();
        let older = record(&journal, THEN - DAY, vec![item(0, "alpha.caches", "/home/older", 500 * MB)]);
        let at = Timestamp::from_secs(MID + DAY);
        journal
            .put_back(&PutBackRecord { cleanup: older, index: 0, at, outcome: PutBackOutcome::PutBack, back: vec![] })
            .unwrap();
        let points = RecordingPoints::with_past(cleaned_and_grown());
        let engine = fixture(ScriptedWalk::new(), points, &[]).journal(journal).engine();

        assert_eq!(engine.history().findings, vec![]);
    }

    #[test]
    fn an_unreadable_journal_still_finds_what_keeps_growing() {
        let points = RecordingPoints::with_past(growing());
        let fixture = fixture(ScriptedWalk::new(), points, &[]).journal(MemoryCleanupJournal::unreadable());
        let journal = Arc::clone(&fixture.journal);

        let history = fixture.engine().history();

        assert_eq!(found(&history), [("Projects", 500), ("alpha.caches", 500), ("beta.deps", 300)]);
        assert_eq!(journal.reads(), 1);
    }
}

mod positive {
    use fresher_core::Event;
    use fresher_core::growth::Direction;
    use fresher_core::history::Pattern;

    use super::*;
    use crate::testing::wait_for_finish;

    #[test]
    fn the_history_lists_every_kept_scan_with_its_used_space() {
        let history = engine(&[]).history();

        let at: Vec<u64> = history.scans.iter().map(|scan| scan.at.secs()).collect();
        let used: Vec<Option<u64>> =
            history.used.iter().map(|value| value.bytes.map(|used| used.bytes() / MB)).collect();
        assert_eq!(history.problem, None);
        assert_eq!(at, [THEN, NOW]);
        assert_eq!(used, [Some(10_000), Some(11_000)]);
        assert_eq!(history.capacity, Some(ByteSize::new(100_000 * MB)));
        let tiles: Vec<&str> = history.categories.iter().map(|series| series.category.as_str()).collect();
        assert_eq!(tiles, ["beta.deps", "alpha.caches"]);
        assert_eq!(history.pair, Some(pair()));
    }

    #[test]
    fn two_scans_are_compared_with_what_was_cleaned_between_them() {
        let journal = MemoryCleanupJournal::default();
        record(&journal, THEN + DAY, vec![item(0, "alpha.caches", "/home/a", 200 * MB)]);
        let engine = fixture(ScriptedWalk::new(), RecordingPoints::with_past(kept()), &[]).journal(journal).engine();

        let comparison = engine.compare_scans(pair()).unwrap();

        assert_eq!((comparison.from, comparison.to), (pair().from, pair().to));
        let disk = comparison.disk.unwrap();
        assert_eq!((disk.from.bytes() / MB, disk.to.bytes() / MB), (10_000, 11_000));
        assert_eq!(disk.moved.map(|moved| moved.direction), Some(Direction::Grew));
        assert_eq!(compared(&comparison), [("beta.deps", 500), ("alpha.caches", 300)]);
        assert_eq!(places(&comparison), [("Recordings", 800), ("Projects", 500), ("Example", 300)]);
        assert_eq!(comparison.cleaned, ByteSize::new(200 * MB));
        assert_eq!(comparison.notes, []);
    }

    #[test]
    fn the_history_is_read_anew_at_each_ask() {
        let fixture = fixture(ScriptedWalk::new(), RecordingPoints::with_past(kept()), &[]);
        let (points, journal) = (Arc::clone(&fixture.points), Arc::clone(&fixture.journal));
        let engine = fixture.engine();

        engine.history();
        engine.history();
        assert_eq!(points.reads(), 2);

        engine.compare_scans(pair()).unwrap();
        engine.compare_scans(pair()).unwrap();
        assert_eq!((points.reads(), journal.reads()), (4, 2));
    }

    #[test]
    fn the_history_is_read_while_a_scan_runs() {
        let (walk, gate) = ScriptedWalk::new().hold();
        let fixture = fixture(walk, RecordingPoints::with_past(kept()), &[]);
        let points = Arc::clone(&fixture.points);
        let engine = fixture.engine();
        let events = engine.subscribe();
        engine.start_scan(crate::ScanMode::Auto).unwrap();
        while !matches!(events.recv().unwrap(), Event::ScanStarted { .. }) {}

        let history = engine.history();
        let comparison = engine.compare_scans(pair());

        assert_eq!((history.scans.len(), points.reads()), (2, 2));
        assert!(comparison.is_some());
        gate.release();
        wait_for_finish(&events);
    }

    #[test]
    fn a_folder_that_grew_at_three_scans_keeps_growing() {
        let engine = fixture(ScriptedWalk::new(), RecordingPoints::with_past(growing()), &[]).engine();

        let history = engine.history();

        assert_eq!(found(&history), [("Projects", 500), ("alpha.caches", 500), ("beta.deps", 300)]);
        let folder = &history.findings[0];
        assert_eq!(folder.subject, FindingSubject::Folder { name: "Projects".into() });
        assert_eq!(folder.pattern, Pattern::KeepsGrowing);
        assert_eq!((folder.since, folder.scans), (Timestamp::from_secs(THEN), 3));
        assert_eq!(folder.per_day, ByteSize::new(500 * MB / 9));
    }

    #[test]
    fn a_category_cleaned_and_grown_again_came_back_with_its_cleanup() {
        let points = RecordingPoints::with_past(cleaned_and_grown());
        let engine = fixture(ScriptedWalk::new(), points, &[]).journal(cleaned_journal()).engine();

        let history = engine.history();

        assert_eq!(found(&history), [("alpha.caches", 500)]);
        let finding = &history.findings[0];
        let cleaned_at = Timestamp::from_secs(CLEANED);
        assert_eq!(finding.pattern, Pattern::CameBack { cleaned: ByteSize::new(700 * MB), cleaned_at });
        assert_eq!((finding.since, finding.scans), (Timestamp::from_secs(MID), 2));
        assert_eq!(finding.per_day, ByteSize::new(100 * MB));
    }

    #[test]
    fn the_journal_is_read_anew_at_each_ask() {
        let points = RecordingPoints::with_past(cleaned_and_grown());
        let fixture = fixture(ScriptedWalk::new(), points, &[]);
        let journal = Arc::clone(&fixture.journal);
        let engine = fixture.engine();

        let before = engine.history();
        record(&journal, CLEANED, vec![item(0, "alpha.caches", "/home/cache", 700 * MB)]);
        let after = engine.history();

        assert_eq!(before.findings, vec![]);
        assert_eq!(found(&after), [("alpha.caches", 500)]);
        assert_eq!(journal.reads(), 2);
    }
}
