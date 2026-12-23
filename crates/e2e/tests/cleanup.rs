//! A cleanup end to end, on files: the engine scans `fixtures/homes/cleanup.toml` with the reference walk, the
//! `trial` module and a build module of the test's own; the selection becomes a plan, the confirmation a cleanup
//! through the real `DiskCleaner` (`Reach::Sandbox`, a fake Trash next to the home) and the real journal; then the
//! history and put back. A stop in the middle of an item comes from the Trash itself, at a known move, so no test waits
//! on time. Outside the fixture tree nothing is touched, and inside it the link's target outside the
//! scan root never changes.
//!
//! `UPDATE_GOLDEN=1 cargo nextest run -p fresher-e2e --test cleanup` rewrites `fixtures/golden/cleanup-*.json`; the
//! diff is reviewed.

#[cfg(test)]
mod support;

#[cfg(test)]
#[path = "cleaning/mod.rs"]
#[expect(dead_code, reason = "the cleanup home is shared; only the agreement flows restart it")]
mod cleaning;

#[cfg(test)]
mod checks {
    use std::collections::BTreeSet;
    use std::ffi::OsString;
    use std::fs;
    use std::path::{Path, PathBuf};

    use fresher_core::{
        ByteSize, CleanupId, CleanupItemView, CleanupPlanView, CleanupSelection, CommandError, Completeness, Ended,
        Event, ItemOutcome, ItemReport, OutcomeCounts, PutBackOutcome, RecordedOutcome, Sizes, TrashState,
    };
    use fresher_testing::TreeReport;
    use serde_json::{Value, json};

    use crate::cleaning::{Home, Modules, Setup, TOGETHER_EXTENSION, home};

    /// The folder the trial module empties.
    pub(crate) const EMPTIED: &str = "home/sandbox/Old sample downloads";
    /// The files that go as one item, in its order.
    pub(crate) const TOGETHER: [&str; 4] = ["part-1", "part-2", "part-3", "part-4"];

    /// The file `part` of the item of several paths.
    pub(crate) fn part(home: &Home, part: &str) -> PathBuf {
        home.path("home/sandbox").join(part).with_extension(TOGETHER_EXTENSION)
    }

    /// A cleanup the Trash stopped after two moves, and what was planned.
    pub(crate) struct Stopped {
        pub(crate) home: Home,
        pub(crate) view: CleanupPlanView,
        pub(crate) before: TreeReport,
        pub(crate) cleanup: CleanupId,
        pub(crate) events: Vec<Event>,
    }

    /// The folder of five entries emptied into the Trash, a build folder after it, stopped after two entries.
    pub(crate) fn stopped_emptying() -> Stopped {
        let home = home(Setup { stop_after: Some(2), ..Setup::DEFAULT });
        for name in ["a.bin", "b.bin", "c.bin"] {
            fs::write(home.path(EMPTIED).join(name), name).unwrap();
        }
        stopped(home, &["trial.kept", "build.folders"])
    }

    /// The item of four files, stopped after two of them.
    pub(crate) fn stopped_together() -> Stopped {
        let home = home(Setup { stop_after: Some(2), modules: Modules::WithTogether, ..Setup::DEFAULT });
        for name in TOGETHER {
            fs::write(part(&home, name), name).unwrap();
        }
        stopped(home, &["set.files"])
    }

    /// The selection of every finding of `categories`.
    pub(crate) fn whole(categories: &[&str]) -> CleanupSelection {
        let picks: Vec<_> = categories.iter().map(|name| json!({ "category": name, "except": [] })).collect();
        serde_json::from_value(json!({ "findings": [], "categories": picks })).unwrap()
    }

    fn stopped(home: Home, categories: &[&str]) -> Stopped {
        home.scan();
        let before = home.tree();
        let view = home.engine.prepare_cleanup(&whole(categories)).unwrap();
        let (cleanup, events) = home.clean_stopped(&view);
        Stopped { home, view, before, cleanup, events }
    }

    /// The items' ends as the events told them, in order.
    pub(crate) fn ends(events: &[Event]) -> Vec<ItemOutcome> {
        let items = events.iter().filter_map(|event| match event {
            Event::CleanupItems { items, .. } => Some(items),
            _ => None,
        });
        items.flatten().map(|ItemReport { outcome, .. }| outcome.clone()).collect()
    }

    /// The names in `folder`.
    pub(crate) fn names(folder: &Path) -> BTreeSet<OsString> {
        fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().file_name()).collect()
    }

    /// Asserts a confirmation of what `stopped` selected finds nothing to clean, and nothing changed since.
    pub(crate) fn assert_nothing_to_confirm(stopped: &Stopped, view: &CleanupPlanView) {
        let before = stopped.home.tree();
        assert_eq!(view.summary.count, 0);
        let error = stopped.home.engine.confirm_cleanup(&crate::cleaning::echo(view, "trash"));
        assert_eq!(error, Err(CommandError::NothingToClean));
        assert_eq!(stopped.home.tree(), before, "the tree changed");
    }

    /// The journal's records of the items' ends, in order.
    pub(crate) fn item_records(home: &Home) -> Vec<Value> {
        home.journal().into_iter().filter(|record| record["type"] == "item").collect()
    }

    /// The event, the report, the journal and the history of `stopped` say the same of its first item: two of its
    /// parts went to the Trash. No size is claimed for it, and `not_reached` items were not touched.
    pub(crate) fn assert_says_what_went(stopped: &Stopped, not_reached: u32) {
        let home = &stopped.home;
        assert_eq!(ends(&stopped.events)[0], ItemOutcome::PartlyMoved { gone: 2 });
        let Some(Event::CleanupFinished { report, .. }) = stopped.events.last() else { unreachable!() };
        let counts = OutcomeCounts { partly: 1, not_reached, ..OutcomeCounts::default() };
        assert_eq!((report.ended, report.counts), (Ended::Cancelled, counts));
        let not_known = Sizes { completeness: Completeness::Partial, ..Sizes::ZERO };
        assert_eq!((report.moved, report.deleted), (not_known, Sizes::ZERO), "no size is claimed");
        let record = &item_records(home)[0];
        assert_eq!(record["outcome"], json!({ "kind": "partly-moved", "gone": 2 }));
        let trashed = record["trashed"].as_array().unwrap();
        assert_eq!(trashed.len(), 2);
        for item in trashed {
            assert!(!Path::new(item["original"].as_str().unwrap()).exists());
            assert!(fs::symlink_metadata(item["landed"].as_str().unwrap()).is_ok());
        }
        let page = home.engine.cleanups(0, 10);
        assert_eq!(page.waiting, ByteSize::ZERO, "the size in the Trash is not known");
        assert_eq!((page.cleanups[0].counts, page.cleanups[0].in_trash), (counts, 1));
        assert_eq!((page.cleanups[0].moved, page.cleanups[0].deleted), (not_known, Sizes::ZERO), "nor in the history");
        let item = &home.engine.cleanup(stopped.cleanup).unwrap().items[0];
        assert_eq!(item.outcome, RecordedOutcome::PartlyMoved { gone: 2 });
        assert_eq!(item.trash, Some(TrashState::InTrash));
        assert_eq!(item.path, stopped.view.groups[0].items[0].path);
    }

    /// Put back returns what went: the home is as it was before the cleanup.
    pub(crate) fn assert_comes_back(stopped: &Stopped) {
        let home = &stopped.home;

        let back = home.engine.put_back(stopped.cleanup, None).unwrap();

        assert_eq!(back.items.iter().map(|item| &item.outcome).collect::<Vec<_>>(), [&PutBackOutcome::PutBack]);
        assert_eq!(names(&home.path("trash")).len(), 0);
        let mut after = home.tree();
        after.entries.retain(|entry| entry.path != "trash");
        assert_eq!(after, stopped.before);
        assert_eq!(home.engine.cleanups(0, 10).cleanups[0].in_trash, 0);
    }

    /// The link's target outside the scan root and the hard link's other name, as the fixture made them.
    pub(crate) fn assert_outside_untouched(home: &Home, before: &TreeReport) {
        assert_eq!(&outside(home), before, "the outside target changed");
        assert_eq!(fs::metadata(home.path("home/notes/shared.bin")).unwrap().len(), 4096);
    }

    /// The index of the item at `path` (relative to the fixture) in `items`.
    pub(crate) fn index_of(home: &Home, items: &[CleanupItemView], path: &str) -> u32 {
        let path = home.path(path);
        items.iter().find(|item| item.path.as_deref() == Some(path.as_path())).unwrap().index
    }

    /// The folder outside the scan root that the link points into.
    pub(crate) fn outside(home: &Home) -> TreeReport {
        TreeReport::of(&home.path("outside")).unwrap()
    }

    /// Nothing was removed and nothing journalled: the tree as before, no cleanup in the history.
    pub(crate) fn assert_nothing_done(home: &Home, before: &TreeReport) {
        assert_eq!(&home.tree(), before, "the tree changed");
        assert!(!home.path("trash").exists(), "something went to the Trash");
        assert_eq!(home.engine.cleanups(0, 10).total, 0);
        assert!(home.journal().iter().all(|record| record.get("type").is_none()), "{:?}", home.journal());
    }
}

mod negative {
    use std::fs::{self, Permissions};
    use std::os::unix::fs::PermissionsExt as _;
    use std::time::Duration;

    use fresher_core::{BlockedReason, CommandError, DangerLevel, LeftOut, PLAN_LIFETIME, SkipReason};
    use serde_json::json;

    use crate::checks::{
        EMPTIED, assert_nothing_done, assert_nothing_to_confirm, part, stopped_emptying, stopped_together, whole,
    };
    use crate::cleaning::{JournalKind, Setup, echo, home};

    #[test]
    fn a_confirmation_with_a_wrong_count_moves_and_journals_nothing() {
        let home = home(Setup::DEFAULT);
        home.scan();
        let before = home.tree();
        let view = home.prepare();
        let wrong = json!({ "plan": view.plan, "count": view.summary.count + 1,
                            "allocated": view.summary.sizes.allocated, "highest": view.summary.highest,
                            "method": "trash", "highRiskUnderstood": view.summary.highest == DangerLevel::High });

        let error = home.engine.confirm_cleanup(&serde_json::from_value(wrong).unwrap());

        assert_eq!(error, Err(CommandError::PlanMismatch));
        assert_nothing_done(&home, &before);
        assert_eq!(home.engine.confirm_cleanup(&echo(&view, "trash")), Err(CommandError::PlanGone));
    }

    #[test]
    fn a_plan_older_than_its_lifetime_is_refused() {
        let home = home(Setup::DEFAULT);
        home.scan();
        let before = home.tree();
        let view = home.prepare();
        home.clock.advance(PLAN_LIFETIME + Duration::from_secs(1));

        let error = home.engine.confirm_cleanup(&echo(&view, "trash"));

        assert_eq!(error, Err(CommandError::PlanGone));
        assert_nothing_done(&home, &before);
    }

    #[test]
    fn a_cleanup_outside_a_sandbox_is_refused_and_journals_nothing() {
        let home = home(Setup { marked: false, ..Setup::DEFAULT });
        home.scan();
        let before = home.tree();

        let view = home.prepare();

        let reasons: Vec<&SkipReason> = view.left_out.iter().map(LeftOut::reason).collect();
        let not_in_sandbox = &SkipReason::NotInSandbox;
        assert_eq!(view.summary.count, 0);
        assert_eq!(
            reasons,
            [
                not_in_sandbox,
                not_in_sandbox,
                not_in_sandbox,
                &SkipReason::Covered,
                not_in_sandbox,
                not_in_sandbox,
                not_in_sandbox
            ]
        );
        let error = home.engine.confirm_cleanup(&echo(&view, "trash"));

        assert_eq!(error, Err(CommandError::NothingToClean));
        assert_nothing_done(&home, &before);
        assert_eq!(home.engine.confirm_cleanup(&echo(&view, "trash")), Err(CommandError::PlanGone));
    }

    #[test]
    fn a_journal_that_cannot_be_written_blocks_the_cleanup() {
        let home = home(Setup::DEFAULT);
        home.scan();
        let before = home.tree();
        let view = home.prepare();
        fs::set_permissions(home.data.path(), Permissions::from_mode(0o500)).unwrap();

        let error = home.engine.confirm_cleanup(&echo(&view, "trash"));

        fs::set_permissions(home.data.path(), Permissions::from_mode(0o700)).unwrap();
        assert_eq!(error, Err(CommandError::CleaningBlocked { reason: BlockedReason::Journal }));
        assert_nothing_done(&home, &before);
    }

    #[test]
    fn a_full_disk_blocks_the_cleanup() {
        let home = home(Setup { journal: JournalKind::DiskFull, ..Setup::DEFAULT });
        home.scan();
        let before = home.tree();
        let view = home.prepare();

        let error = home.engine.confirm_cleanup(&echo(&view, "trash"));

        assert_eq!(error, Err(CommandError::CleaningBlocked { reason: BlockedReason::DiskFull }));
        assert_nothing_done(&home, &before);
    }

    #[test]
    fn a_folder_emptied_in_part_is_not_planned_again_before_a_new_scan() {
        let stopped = stopped_emptying();
        let home = &stopped.home;
        let folder = whole(&["trial.kept"]);

        let view = home.engine.prepare_cleanup(&folder).unwrap();

        let reasons: Vec<&SkipReason> = view.left_out.iter().map(LeftOut::reason).collect();
        assert_eq!(reasons, [&SkipReason::Changed]);
        assert_nothing_to_confirm(&stopped, &view);
        home.scan();
        let view = home.engine.prepare_cleanup(&folder).unwrap();
        assert_eq!((view.summary.count, view.left_out.len()), (1, 0), "a new scan offers what is left");
    }

    #[test]
    fn an_item_of_several_paths_moved_in_part_is_not_planned_again_before_a_new_scan() {
        let stopped = stopped_together();
        let home = &stopped.home;

        let error = home.engine.prepare_cleanup(&whole(&["set.files"])).unwrap_err();

        assert_eq!(error, CommandError::NothingToClean, "its subject went, so its finding left the results");
        home.scan();
        let view = home.engine.prepare_cleanup(&whole(&["set.files"])).unwrap();
        let item = &view.groups[0].items[0];
        assert_eq!(item.path, Some(part(home, "part-3")), "a new scan offers what is left");
        assert_eq!(item.more, [part(home, "part-4")]);
    }

    #[test]
    fn a_stopped_cleanup_never_says_the_folder_was_emptied_and_leaves_the_rest_as_it_was() {
        let stopped = stopped_emptying();
        let home = &stopped.home;

        let said = serde_json::to_string(&(&stopped.events, home.journal())).unwrap();
        assert!(!said.contains(r#""kind":"emptied""#), "{said}");
        let left = home.tree();
        let stayed: Vec<_> = left.entries.iter().filter(|entry| entry.path.starts_with(EMPTIED)).collect();
        assert_eq!(stayed.len(), 4, "the folder and three of its five entries");
        assert!(stayed.iter().all(|entry| stopped.before.entries.contains(entry)), "{stayed:?}");
    }
}

mod positive {
    use std::fs;
    use std::sync::Arc;
    use std::time::Duration;

    use fresher_core::{CleanupDetail, Ended, Event, ItemOutcome, PutBackOutcome, TrashState};
    use serde_json::json;

    use crate::checks::{
        EMPTIED, TOGETHER, assert_comes_back, assert_outside_untouched, assert_says_what_went, ends, index_of,
        item_records, names, outside, part, stopped_emptying, stopped_together,
    };
    use crate::cleaning::{Home, Setup, echo, home, home_sharing, until_finished};
    use crate::support::{check_golden, fixtures};

    #[test]
    fn the_whole_path_moves_journals_lists_and_puts_back() {
        let home = home(Setup::DEFAULT);
        home.scan();
        let outside_before = outside(&home);
        let view = home.prepare();

        let (cleanup, events) = home.clean(&view, "trash");

        let tree_after_cleanup = home.tree();
        let findings = home.findings();
        let history = home.engine.cleanups(0, 10);
        let detail = home.engine.cleanup(cleanup).unwrap();
        let cache = index_of(&home, &detail.items, "home/sandbox/Sample app cache");
        let back = home.engine.put_back(cleanup, Some(&[cache])).unwrap();
        let again = home.engine.put_back(cleanup, Some(&[cache])).unwrap();
        assert_eq!(back.items[0].outcome, PutBackOutcome::PutBack);
        assert_eq!(again.items[0].outcome, PutBackOutcome::PutBack);
        assert_eq!(detail.items[cache as usize].trash, Some(TrashState::InTrash));
        assert!(home.path("home/sandbox/Sample app cache/nested/blob.bin").exists());
        assert!(!home.path("home/sandbox/fresher-e2e-build").exists());
        assert!(home.path("home/sandbox/keep-me.txt").exists());
        assert!(home.path("home/sandbox/Old sample downloads").is_dir());
        assert_outside_untouched(&home, &outside_before);
        let report = json!({
            "plan": view,
            "events": events,
            "findingsAfter": findings,
            "overviewAfter": home.engine.overview().unwrap(),
            "treeAfterCleanup": tree_after_cleanup,
            "history": history,
            "detail": detail,
            "putBack": back,
            "putBackAgain": again,
            "detailAfterPutBack": home.engine.cleanup(cleanup).unwrap(),
            "journal": home.journal(),
            "treeAfterPutBack": home.tree(),
        });
        check_golden("cleanup-whole-path", &home.relative(&report));
    }

    #[test]
    fn a_cancel_after_the_first_item_leaves_the_rest_unreached() {
        let mut home = home(Setup { pause: true, ..Setup::DEFAULT });
        home.scan();
        let outside_before = outside(&home);
        let view = home.prepare();
        let events = home.engine.subscribe();
        let paused = home.paused.take().unwrap();

        let cleanup = home.engine.confirm_cleanup(&echo(&view, "trash")).unwrap();
        paused.recv_timeout(Duration::from_secs(30)).unwrap();
        home.engine.cancel_cleanup().unwrap();

        let events = until_finished(&events);
        assert!(
            matches!(events.last(), Some(Event::CleanupFinished { report, .. }) if report.ended == Ended::Cancelled)
        );
        let detail = home.engine.cleanup(cleanup).unwrap();
        assert_eq!(detail.summary.ended, Ended::Cancelled);
        assert_outside_untouched(&home, &outside_before);
        let report = json!({ "events": events, "journal": home.journal(), "tree": home.tree() });
        check_golden("cleanup-cancelled", &home.relative(&report));
    }

    #[test]
    fn an_item_replaced_after_prepare_is_skipped_and_the_rest_done() {
        let home = home(Setup::DEFAULT);
        home.scan();
        let outside_before = outside(&home);
        let view = home.prepare();
        let cache = home.path("home/sandbox/Sample app cache");
        fs::rename(&cache, home.path("home/sandbox/Sample app cache-old")).unwrap();
        fs::create_dir(&cache).unwrap();
        fs::write(cache.join("blob.bin"), b"a new folder of the same name").unwrap();

        let (_, events) = home.clean(&view, "trash");

        assert!(cache.join("blob.bin").exists(), "the replaced folder stays");
        assert!(!home.path("home/sandbox/fresher-e2e-build").exists());
        assert_outside_untouched(&home, &outside_before);
        let report = json!({ "events": events, "journal": home.journal(), "tree": home.tree() });
        check_golden("cleanup-replaced", &home.relative(&report));
    }

    #[test]
    fn a_permanent_cleanup_deletes_and_leaves_the_link_target_alone() {
        let home = home(Setup::DEFAULT);
        home.scan();
        let outside_before = outside(&home);
        let view = home.prepare();
        assert!(view.permanent_available);

        let (cleanup, events) = home.clean(&view, "permanent");

        assert!(!home.path("trash").exists(), "nothing goes to the Trash");
        assert!(!home.path("home/sandbox/Sample app cache").exists());
        assert!(!home.path("home/sandbox/fresher-e2e-build").exists());
        assert_eq!(fs::read_dir(home.path("home/sandbox/Old sample downloads")).unwrap().count(), 0);
        assert_outside_untouched(&home, &outside_before);
        let report = json!({
            "events": events,
            "detail": home.engine.cleanup(cleanup).unwrap(),
            "journal": home.journal(),
            "tree": home.tree(),
        });
        check_golden("cleanup-permanent", &home.relative(&report));
    }

    #[test]
    fn a_folder_emptied_in_part_says_what_went_and_comes_back() {
        let stopped = stopped_emptying();
        let home = &stopped.home;
        let gone = names(&home.path("trash")).len();
        assert_eq!((gone, names(&home.path(EMPTIED)).len()), (2, 3), "two of the five entries are in the Trash");

        assert_says_what_went(&stopped, 1);

        assert_eq!(ends(&stopped.events)[1..], [ItemOutcome::NotReached], "the item after it was not reached");
        assert_comes_back(&stopped);
    }

    #[test]
    fn an_item_of_several_paths_moved_in_part_says_what_went_and_comes_back() {
        let stopped = stopped_together();
        let home = &stopped.home;
        let left = TOGETHER.map(|name| part(home, name).exists());
        assert_eq!(left, [false, false, true, true], "they go in the item's order");
        assert_eq!(names(&home.path("trash")).len(), 2);

        assert_says_what_went(&stopped, 0);

        assert_eq!(item_records(home)[0]["went"], 2, "the parts that went whole");
        assert_comes_back(&stopped);
    }

    #[test]
    fn a_journal_of_version_2_is_kept_whole_and_the_next_cleanup_starts_version_3() {
        let data = Arc::new(tempfile::tempdir().unwrap());
        // Its made-up home is moved into the test's own folder: nothing outside it is looked at.
        let elsewhere = data.path().join("elsewhere").display().to_string();
        let old = fs::read_to_string(fixtures().join("journal/v2.jsonl")).unwrap();
        let old = old.replace("\"/home", &format!("\"{elsewhere}"));
        fs::write(data.path().join("cleanups.jsonl"), &old).unwrap();
        let home = home_sharing(Setup::DEFAULT, data);
        home.scan();
        let history = home.engine.cleanups(0, 100);
        assert_eq!((history.total, history.blocked), (4, None), "the old history is read");
        let details = |home: &Home| -> Vec<CleanupDetail> {
            history.cleanups.iter().map(|one| home.engine.cleanup(one.cleanup).unwrap()).collect()
        };
        let before = details(&home);
        assert_eq!(
            fs::read_to_string(home.data.path().join("cleanups.jsonl")).unwrap(),
            old,
            "reading changes nothing"
        );

        let (cleanup, _) = home.clean(&home.prepare(), "trash");

        let after = home.engine.cleanups(0, 100);
        assert_eq!((after.total, after.blocked), (5, None));
        assert_eq!(after.cleanups[0].cleanup, cleanup, "the new one first");
        assert_eq!(after.cleanups[1..], history.cleanups[..], "the old history is whole");
        assert_eq!(details(&home), before);
        assert_eq!(home.journal()[0], json!({ "format": "cleanup-journal", "version": 3 }));
        let previous = fs::read_to_string(home.data.path().join("cleanups.previous.jsonl")).unwrap();
        assert_eq!(previous, old, "the old file is kept byte for byte");
    }
}
