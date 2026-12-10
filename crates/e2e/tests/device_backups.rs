//! The device-backups module end to end: a fixture sandbox's home with a backup made 40 days ago, a backup changed 3
//! days ago and a folder without a description under `Library/Application Support/MobileSync/Backup`; the real scanner
//! (its reader seen through the facts lens), the module the app registers, the real settings file, scan cache and
//! journal, and the real `DiskCleaner` reaching only inside the sandbox, with a fake Trash. The first scan's report is
//! the golden file.
//!
//! `UPDATE_GOLDEN=1 cargo nextest run -p fresher-e2e --test device_backups` rewrites
//! `fixtures/golden/device-backups-flow.json`; the diff is reviewed.

#[cfg(test)]
mod support;

#[cfg(test)]
#[path = "support/tree.rs"]
mod tree;

#[cfg(test)]
#[path = "device_backups_home/mod.rs"]
mod flow;

#[cfg(test)]
mod flows {
    use std::collections::BTreeMap;
    use std::fs::{self, OpenOptions};
    use std::io::Write as _;
    use std::path::PathBuf;
    use std::time::{Duration, SystemTime};

    use fresher_core::{
        Availability, Capability, CleanupPlanView, CommandError, Confirmation, DangerLevel, Event, FindingId,
        FindingOrder, FindingSet, FindingsQuery, ItemOutcome, PutBackOutcome, SkipReason, Subject,
    };
    use fresher_testing::FIXTURE_NOW;
    use serde_json::{Value, json};

    use crate::flow::{Flow, LOCAL_BACKUPS, left_out, select_backups};
    use crate::tree::contents;

    const BACKUP: &str = "home/Library/Application Support/MobileSync/Backup";
    const MOBILE_SYNC: &str = "home/Library/Application Support/MobileSync";
    /// The backup made 40 days ago, offered.
    const OLD: &str = "home/Library/Application Support/MobileSync/Backup/0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c";
    /// The backup changed 3 days ago, held back.
    const RECENT: &str = "home/Library/Application Support/MobileSync/Backup/4f5a6b7c8d9e0f1a2b3c4d5e6f7a8b9c0d1e2f3a";
    /// The folder without an `Info.plist`, left out.
    const UNDESCRIBED: &str =
        "home/Library/Application Support/MobileSync/Backup/2d3e4f5a6b7c8d9e0f1a2b3c4d5e6f7a8b9c0d1e";

    fn offered() -> Vec<(String, String)> {
        vec![(LOCAL_BACKUPS.to_owned(), OLD.to_owned())]
    }

    /// The module's findings held back, as category and path relative to the sandbox, sorted; each is checked to be
    /// High.
    fn held(flow: &Flow) -> Vec<(String, String)> {
        let query = FindingsQuery::new(None, None, FindingOrder::Found, 0, 1000).of_set(FindingSet::HeldBack);
        let page = flow.engine.findings(&query).unwrap();
        let mut held: Vec<(String, String)> = page
            .findings
            .iter()
            .map(|finding| {
                let finding = finding.finding();
                assert_eq!(finding.danger(), DangerLevel::High);
                let Subject::Path(path) = finding.subject() else { unreachable!("a backup is a path") };
                (finding.category().as_str().to_owned(), flow.relative_path(path))
            })
            .collect();
        held.sort();
        held
    }

    /// The id of the held finding at `relative`.
    fn held_id(flow: &Flow, relative: &str) -> FindingId {
        let query = FindingsQuery::new(None, None, FindingOrder::Found, 0, 1000).of_set(FindingSet::HeldBack);
        let page = flow.engine.findings(&query).unwrap();
        page.findings
            .iter()
            .find(|finding| matches!(finding.finding().subject(), Subject::Path(path) if *path == flow.path(relative)))
            .expect("the backup is held back")
            .id()
    }

    /// The paths of the plan's items, relative to the sandbox.
    fn planned(flow: &Flow, view: &CleanupPlanView) -> Vec<String> {
        view.groups
            .iter()
            .flat_map(|group| &group.items)
            .filter_map(|item| Some(flow.relative_path(item.path.as_ref()?)))
            .collect()
    }

    /// The confirmation of `view` to the Trash as the dialog shows it, the High tick as given.
    fn echo(view: &CleanupPlanView, high_risk_understood: bool) -> Confirmation {
        let summary = view.summary;
        let echo = json!({ "plan": view.plan, "count": summary.count, "allocated": summary.sizes.allocated,
                           "highest": summary.highest, "method": "trash", "highRiskUnderstood": high_risk_understood });
        serde_json::from_value(echo).unwrap()
    }

    /// Every file of the home and its Trash, with its bytes.
    fn every_file(flow: &Flow) -> BTreeMap<PathBuf, Vec<u8>> {
        [flow.sandbox.home(), flow.sandbox.trash()].iter().flat_map(|folder| contents(folder)).collect()
    }

    /// The bytes of every file under `relative`, by path.
    fn files_of(flow: &Flow, relative: &str) -> BTreeMap<PathBuf, Vec<u8>> {
        contents(&flow.path(relative))
    }

    /// The paths the journal's item records moved, relative to the sandbox, sorted.
    fn journaled(flow: &Flow) -> Vec<String> {
        let mut paths: Vec<String> = flow
            .journal()
            .iter()
            .filter(|record| record["type"] == "item")
            .flat_map(|record| record["trashed"].as_array().cloned().unwrap_or_default())
            .filter_map(|trashed| trashed["original"].as_str().map(|path| flow.relative_path(path.as_ref())))
            .collect();
        paths.sort();
        paths
    }

    /// The module's findings as the engine answers them (titles and reasons included), relative to the sandbox, by
    /// identity, without their ids.
    fn backups_findings(flow: &Flow) -> Value {
        let page = flow.engine.findings(&FindingsQuery::new(None, None, FindingOrder::Found, 0, 1000)).unwrap();
        let mut ours: Vec<Value> = page
            .findings
            .iter()
            .map(|finding| {
                let mut value = serde_json::to_value(finding).unwrap();
                value.as_object_mut().unwrap().remove("id");
                value
            })
            .collect();
        ours.sort_by_key(|value| value["key"]["identity"].as_str().unwrap_or_default().to_owned());
        flow.relative(&json!(ours))
    }

    /// The first scan's report: what is offered, what is held back, what is left out, and the findings as the engine
    /// answers them.
    fn first_scan(flow: &Flow, events: &[Event]) -> Value {
        let report = json!({
            "offered": flow.findings(),
            "held": held(flow),
            "leftOut": left_out(events),
            "backups": backups_findings(flow),
        });
        flow.relative(&report)
    }

    /// Flow 1: the category's whole plan holds the old backup only: the held one and the left-out folder are in no
    /// plan and no total; the held one is in `FindingSet::HeldBack`, the other in the left-out count.
    pub(crate) fn the_whole_plan_holds_the_old_backup_only() {
        let flow = Flow::new();

        let events = flow.scan();

        assert_eq!(flow.findings(), offered());
        assert_eq!(held(&flow), [(LOCAL_BACKUPS.to_owned(), RECENT.to_owned())]);
        let cannot_tell = ("device-backups.local-backups", "device-backups.left-out.cannot-tell", 1);
        assert_eq!(left_out(&events), [(cannot_tell.0.to_owned(), cannot_tell.1.to_owned(), cannot_tell.2)]);
        let view = flow.engine.prepare_cleanup(&select_backups()).unwrap();
        assert_eq!(planned(&flow, &view), [OLD]);
        assert_eq!((view.summary.count, view.summary.highest), (1, DangerLevel::High));
    }

    /// Flow 2: a plan with the old backup, confirmed without the High tick, is refused and nothing moves.
    pub(crate) fn a_plan_without_the_high_tick_is_refused() {
        let flow = Flow::new();
        flow.scan();
        let view = flow.engine.prepare_cleanup(&select_backups()).unwrap();
        let before = every_file(&flow);

        let error = flow.engine.confirm_cleanup(&echo(&view, false));

        assert_eq!(view.summary.highest, DangerLevel::High);
        assert_eq!(error, Err(CommandError::HighRiskNotUnderstood));
        assert_eq!(every_file(&flow), before, "nothing moved");
        assert_eq!(flow.engine.cleanups(0, 10).total, 0);
    }

    /// Flow 3: a file written into the old backup after the scan: the cleaner skips it as changed after the scan,
    /// and nothing moves.
    pub(crate) fn a_backup_written_after_the_scan_is_skipped_changed() {
        let flow = Flow::new();
        flow.scan();
        let view = flow.engine.prepare_cleanup(&select_backups()).unwrap();
        let mut file = OpenOptions::new().append(true).open(flow.path(&format!("{OLD}/Manifest.db"))).unwrap();
        file.write_all(b"written later").unwrap();
        file.set_modified(SystemTime::UNIX_EPOCH + Duration::from_secs(FIXTURE_NOW - 24 * 60 * 60)).unwrap();
        let before = every_file(&flow);

        let (_, cleaned) = flow.clean(&view);

        let changed = ItemOutcome::Skipped { reason: SkipReason::Changed };
        assert_eq!(flow.outcomes(&view, &cleaned), [(OLD.to_owned(), changed)]);
        assert_eq!(every_file(&flow), before, "nothing moved");
        assert!(contents(&flow.sandbox.trash()).is_empty());
    }

    /// Flow 4: with Full Disk Access `Denied` the category is `Limited`, not `Unavailable`: it still finds what it
    /// can see.
    pub(crate) fn a_denied_full_disk_access_limits_the_category() {
        let flow = Flow::with_full_disk(fresher_core::Access::Denied);

        flow.scan();

        let modules = flow.engine.modules();
        let categories: Vec<_> = modules.iter().flat_map(|module| &module.categories).collect();
        assert_eq!(categories.len(), 1);
        assert_eq!(categories[0].availability, Availability::Limited { missing: vec![Capability::AllFiles] });
        assert_eq!(flow.findings(), offered());
    }

    /// Flow 5: `MobileSync` and `Backup` are never in a plan, whole or picked, and the held backup's id leaves them
    /// out too.
    pub(crate) fn the_backup_folders_themselves_are_never_planned() {
        let flow = Flow::new();
        flow.scan();
        let picked = serde_json::from_value(json!({ "findings": [held_id(&flow, RECENT)],
                                                     "categories": [{ "category": LOCAL_BACKUPS, "except": [] }] }))
        .unwrap();

        let view = flow.engine.prepare_cleanup(&picked).unwrap();

        let planned = planned(&flow, &view);
        assert_eq!(planned.len(), 2, "{planned:?}");
        assert!(planned.iter().all(|path| path != MOBILE_SYNC && path != BACKUP), "{planned:?}");
        assert!(flow.findings().iter().all(|(_, path)| path != MOBILE_SYNC && path != BACKUP));
        assert!(held(&flow).iter().all(|(_, path)| path != MOBILE_SYNC && path != BACKUP));
    }

    /// Flow 6: the old backup picked whole and confirmed with the High tick: its folder moves to the Trash, `Backup`
    /// and the other two folders stay, the journal names it, and put back brings it back byte for byte. Gives the
    /// first scan's report.
    pub(crate) fn the_old_backup_goes_to_the_trash_and_comes_back() -> Value {
        let flow = Flow::new();
        let events = flow.scan();
        let report = first_scan(&flow, &events);
        let before = files_of(&flow, OLD);
        let kept = [files_of(&flow, RECENT), files_of(&flow, UNDESCRIBED)];
        let view = flow.engine.prepare_cleanup(&select_backups()).unwrap();

        let (cleanup, cleaned) = flow.clean(&view);

        assert_eq!(flow.outcomes(&view, &cleaned), [(OLD.to_owned(), ItemOutcome::Moved)]);
        assert!(!flow.path(OLD).exists());
        assert!(flow.path(BACKUP).is_dir() && flow.path(RECENT).is_dir() && flow.path(UNDESCRIBED).is_dir());
        assert_eq!([files_of(&flow, RECENT), files_of(&flow, UNDESCRIBED)], kept, "the other folders are untouched");
        let trashed = contents(&flow.sandbox.trash());
        let mut trashed_bytes: Vec<&Vec<u8>> = trashed.values().collect();
        trashed_bytes.sort();
        let mut moved_bytes: Vec<&Vec<u8>> = before.values().collect();
        moved_bytes.sort();
        assert_eq!(trashed_bytes, moved_bytes, "the whole folder is in the Trash");
        assert_eq!(journaled(&flow), [OLD.to_owned()]);

        let back = flow.engine.put_back(cleanup, None).unwrap();

        assert!(back.items.iter().all(|item| item.outcome == PutBackOutcome::PutBack), "{back:?}");
        assert_eq!(files_of(&flow, OLD), before, "put back byte for byte");
        assert!(contents(&flow.sandbox.trash()).is_empty());
        report
    }

    /// Flow 7: the held backup picked by its id is planned alone, at High, and moves to the Trash; the old backup
    /// stays.
    pub(crate) fn the_held_backup_picked_by_its_id_goes_at_high() {
        let flow = Flow::new();
        flow.scan();
        let before = files_of(&flow, OLD);
        let picked = serde_json::from_value(json!({ "findings": [held_id(&flow, RECENT)], "categories": [] })).unwrap();

        let view = flow.engine.prepare_cleanup(&picked).unwrap();

        assert_eq!(planned(&flow, &view), [RECENT]);
        assert_eq!((view.summary.count, view.summary.highest), (1, DangerLevel::High));
        let (_, cleaned) = flow.clean(&view);
        assert_eq!(flow.outcomes(&view, &cleaned), [(RECENT.to_owned(), ItemOutcome::Moved)]);
        assert!(!flow.path(RECENT).exists());
        assert_eq!(files_of(&flow, OLD), before, "the old backup stays");
        assert_eq!(fs::read_dir(flow.sandbox.trash()).unwrap().count(), 1);
    }
}

mod negative {
    use crate::flows;

    #[test]
    fn the_whole_plan_holds_the_old_backup_only() {
        flows::the_whole_plan_holds_the_old_backup_only();
    }

    #[test]
    fn a_plan_without_the_high_tick_is_refused_and_moves_nothing() {
        flows::a_plan_without_the_high_tick_is_refused();
    }

    #[test]
    fn a_backup_written_after_the_scan_is_skipped_and_moves_nothing() {
        flows::a_backup_written_after_the_scan_is_skipped_changed();
    }

    #[test]
    fn a_denied_full_disk_access_makes_the_category_limited_not_unavailable() {
        flows::a_denied_full_disk_access_limits_the_category();
    }

    #[test]
    fn the_backup_folders_themselves_are_never_planned() {
        flows::the_backup_folders_themselves_are_never_planned();
    }
}

mod positive {
    use crate::flows;
    use crate::support::check_golden;

    #[test]
    fn the_old_backup_goes_to_the_trash_and_put_back_brings_it_back() {
        check_golden("device-backups-flow", &flows::the_old_backup_goes_to_the_trash_and_comes_back());
    }

    #[test]
    fn the_held_backup_picked_by_its_id_is_planned_alone_at_high_and_moves() {
        flows::the_held_backup_picked_by_its_id_goes_at_high();
    }
}
