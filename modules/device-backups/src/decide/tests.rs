//! The decision table on plain values: each row's keep before its offer, then the precedence of the rows.

use fresher_core::{EntryKind, Inside, Timestamp};

use super::{Backup, Reason, Scan, Verdict, shape, time};
use crate::description::Description;

const DAY: u64 = 24 * 60 * 60;
const NOW: u64 = 1_767_225_600;

fn at(secs: u64) -> Timestamp {
    Timestamp::from_secs(secs)
}

fn scan(days: u32) -> Scan {
    Scan { now: at(NOW), days }
}

fn description() -> Description {
    Description { device: "Anna's phone".into(), model: "iPhone".into(), made: at(NOW - 40 * DAY) }
}

/// A folder read in full holding both signature files, `inside` as given.
fn backup(inside: Inside) -> Backup {
    Backup { kind: EntryKind::Folder, holds_info: true, holds_manifest: true, inside: Some(inside) }
}

fn changed(secs: u64) -> Inside {
    Inside { newest_change: Some(at(secs)), ..Inside::EMPTY }
}

mod negative {
    use super::*;

    #[test]
    fn a_file_a_link_and_an_other_entry_are_not_claimed() {
        for kind in [EntryKind::File, EntryKind::Symlink, EntryKind::Other] {
            let backup = Backup { kind, ..backup(Inside::EMPTY) };

            assert_eq!(shape(&backup), Err(Verdict::NotClaimed));
        }
    }

    #[test]
    fn a_folder_not_read_in_full_cannot_be_told() {
        let backup = backup(Inside { complete: false, ..Inside::EMPTY });

        assert_eq!(shape(&backup), Err(Verdict::LeftOut(Reason::CannotTell)));
    }

    #[test]
    fn a_folder_without_an_inside_cannot_be_told() {
        let backup = Backup { inside: None, ..backup(Inside::EMPTY) };

        assert_eq!(shape(&backup), Err(Verdict::LeftOut(Reason::CannotTell)));
    }

    #[test]
    fn a_folder_without_info_plist_cannot_be_told() {
        let backup = Backup { holds_info: false, ..backup(Inside::EMPTY) };

        assert_eq!(shape(&backup), Err(Verdict::LeftOut(Reason::CannotTell)));
    }

    #[test]
    fn a_folder_without_manifest_plist_cannot_be_told() {
        let backup = Backup { holds_manifest: false, ..backup(Inside::EMPTY) };

        assert_eq!(shape(&backup), Err(Verdict::LeftOut(Reason::CannotTell)));
    }

    #[test]
    fn a_special_entry_inside_is_kept_as_special() {
        let backup = backup(Inside { special: true, ..Inside::EMPTY });

        assert_eq!(shape(&backup), Err(Verdict::LeftOut(Reason::Special)));
    }

    #[test]
    fn a_foreign_entry_inside_is_not_yours() {
        let backup = backup(Inside { foreign: true, ..Inside::EMPTY });

        assert_eq!(shape(&backup), Err(Verdict::LeftOut(Reason::NotYours)));
    }

    #[test]
    fn special_wins_over_foreign() {
        let backup = backup(Inside { special: true, foreign: true, ..Inside::EMPTY });

        assert_eq!(shape(&backup), Err(Verdict::LeftOut(Reason::Special)));
    }

    #[test]
    fn no_description_cannot_be_told() {
        assert_eq!(time(&changed(NOW - 90 * DAY), None, &scan(30)), Verdict::LeftOut(Reason::CannotTell));
    }

    #[test]
    fn an_unknown_newest_change_is_recent() {
        assert_eq!(time(&Inside::EMPTY, Some(&description()), &scan(30)), Verdict::LeftOut(Reason::Recent));
    }

    #[test]
    fn a_change_one_second_in_the_future_is_recent() {
        let verdict = time(&changed(NOW + 1), Some(&description()), &scan(30));

        assert_eq!(verdict, Verdict::LeftOut(Reason::Recent));
    }

    #[test]
    fn twenty_nine_days_and_twenty_three_hours_old_is_held() {
        let newest = NOW - (30 * DAY - 3600);

        let verdict = time(&changed(newest), Some(&description()), &scan(30));

        assert_eq!(verdict, Verdict::Held { newest: at(newest) });
    }

    #[test]
    fn the_reasons_are_the_ones_the_module_declares() {
        let keys = [Reason::CannotTell, Reason::Special, Reason::NotYours, Reason::Recent].map(Reason::key);

        assert_eq!(keys, crate::REASONS.map(|(key, _)| key));
    }
}

mod positive {
    use super::*;

    #[test]
    fn a_folder_read_in_full_with_both_files_gives_its_inside() {
        let inside = changed(NOW - 40 * DAY);

        assert_eq!(shape(&backup(inside)), Ok(inside));
    }

    #[test]
    fn exactly_thirty_days_old_is_offered() {
        let newest = NOW - 30 * DAY;

        let verdict = time(&changed(newest), Some(&description()), &scan(30));

        assert_eq!(verdict, Verdict::Offered { newest: at(newest) });
    }

    #[test]
    fn the_setting_at_ninety_days_moves_the_edge() {
        let newest = NOW - 60 * DAY;

        assert_eq!(time(&changed(newest), Some(&description()), &scan(30)), Verdict::Offered { newest: at(newest) });
        assert_eq!(time(&changed(newest), Some(&description()), &scan(90)), Verdict::Held { newest: at(newest) });
    }
}
