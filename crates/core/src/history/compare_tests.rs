//! Tests of two scans compared and of the pair resolved, over points built from a few numbers.

use super::{comparison, resolve};
use crate::growth::Direction::{Grew, Shrank};
use crate::growth::test_points::*;
use crate::growth::{Direction, GrownKind, Moved};
use crate::history::test_scans::*;
use crate::history::{ComparisonNote, DiskChange, ScanComparison, ScanPair};
use crate::{ByteSize, PastCategory, PastPoint, PointOutcome, Timestamp};

/// The comparison of the first and the last of `past`, every category of [`IDS`] and every folder shown.
fn compared(past: &[PastPoint]) -> ScanComparison {
    comparison(past, 0, past.len() - 1, &RULES, &GROWTH, shown, |_| true, ByteSize::ZERO).unwrap()
}

/// Each place: its kind, its name, which way and by how much, in MB.
fn places_of(comparison: &ScanComparison) -> Vec<(GrownKind, String, Direction, u64)> {
    comparison
        .places
        .iter()
        .map(|place| (place.kind, place.name.clone(), place.moved.direction, place.moved.by.bytes() / MB))
        .collect()
}

/// Each category: its id, which way and by how much, in MB.
fn categories_of(comparison: &ScanComparison) -> Vec<(&'static str, Direction, u64)> {
    comparison
        .categories
        .iter()
        .map(|category| (category.category.as_str(), category.moved.direction, category.moved.by.bytes() / MB))
        .collect()
}

/// A day before and now, each listing `then` and `now`.
fn two_listing(then: Vec<PastCategory>, now: Vec<PastCategory>) -> [PastPoint; 2] {
    [listing(DAY, then), listing(0, now)]
}

fn at(ago: u64) -> Timestamp {
    Timestamp::from_secs(NOW - ago)
}

fn moved(direction: Direction, size: u64) -> Moved {
    Moved { direction, by: ByteSize::new(size * MB) }
}

mod negative {
    use super::*;

    #[test]
    fn the_same_scan_twice_resolves_to_nothing() {
        let past = [past(DAY), past(0), past(0)];

        assert_eq!(resolve(&past, ScanPair { from: at(DAY), to: at(DAY) }), None);
        assert_eq!(resolve(&past, ScanPair { from: at(0), to: at(0) }), None);
        assert!(comparison(&past, 1, 1, &RULES, &GROWTH, shown, |_| true, ByteSize::ZERO).is_none());
        assert!(comparison(&past, 1, 0, &RULES, &GROWTH, shown, |_| true, ByteSize::ZERO).is_none());
        assert!(comparison(&past, 0, 3, &RULES, &GROWTH, shown, |_| true, ByteSize::ZERO).is_none());
    }

    #[test]
    fn a_time_no_longer_kept_resolves_to_nothing() {
        let past = [past(DAY), past(0)];

        assert_eq!(resolve(&past, ScanPair { from: at(2 * DAY), to: at(0) }), None);
        assert_eq!(resolve(&past, ScanPair { from: at(DAY), to: at(HOUR) }), None);
        assert_eq!(resolve(&[], ScanPair { from: at(DAY), to: at(0) }), None);
    }

    #[test]
    fn a_category_hidden_now_is_not_compared() {
        let past = two_listing(
            vec![whole(CACHES, mb(100)), whole("demo.hidden", mb(100))],
            vec![whole(CACHES, mb(500)), whole("demo.hidden", mb(900))],
        );

        assert_eq!(categories_of(&compared(&past)), [(CACHES, Grew, 400)]);
    }

    #[test]
    fn a_folder_hidden_now_is_not_compared() {
        let folders =
            |documents, movies| vec![past_folder("Documents", mb(documents)), past_folder("Movies", mb(movies))];
        let past = [
            PastPoint { folders: folders(100, 100), ..past(DAY) },
            PastPoint { folders: folders(500, 900), ..past(0) },
        ];

        let comparison =
            comparison(&past, 0, 1, &RULES, &GROWTH, shown, |name| name != "Movies", ByteSize::ZERO).unwrap();

        assert_eq!(places_of(&comparison), [(GrownKind::Folder, "Documents".to_owned(), Grew, 400)]);
        assert_eq!(comparison.more_places, 0);
    }

    #[test]
    fn two_disks_of_other_sizes_give_no_disk_change_and_a_note() {
        let other = [
            PastPoint { volume: Some(disk(100, 500)), ..past(DAY) },
            PastPoint { volume: Some(disk(100, 1_000)), ..past(0) },
        ];
        let without = [on_disk(DAY, 100), past(0)];

        for past in [other, without] {
            let comparison = compared(&past);
            assert_eq!(comparison.disk, None);
            assert_eq!(comparison.notes, [ComparisonNote::OtherDisk]);
        }
    }

    #[test]
    fn a_used_space_moved_under_the_threshold_is_about_the_same() {
        let past = [on_disk(DAY, 1_000), on_disk(0, 1_099)];

        let comparison = compared(&past);

        assert_eq!(
            comparison.disk,
            Some(DiskChange { from: ByteSize::new(1_000 * MB), to: ByteSize::new(1_099 * MB), moved: None })
        );
        assert_eq!(comparison.notes, []);
    }
}

mod positive {
    use super::*;

    #[test]
    fn a_reversed_pair_is_compared_older_first() {
        let past = [on_disk(DAY, 100), on_disk(0, 500)];

        let (from, to) = resolve(&past, ScanPair { from: at(0), to: at(DAY) }).unwrap();
        let comparison = comparison(&past, from, to, &RULES, &GROWTH, shown, |_| true, ByteSize::ZERO).unwrap();

        assert_eq!((from, to), (0, 1));
        assert_eq!((comparison.from, comparison.to), (at(DAY), at(0)));
        assert_eq!(comparison.disk.unwrap().moved, Some(moved(Grew, 400)));
    }

    #[test]
    fn two_scans_with_the_same_time_resolve_to_the_last() {
        let past = [past(2 * DAY), past(DAY), past(0), past(DAY), past(0)];

        assert_eq!(resolve(&past, ScanPair { from: at(DAY), to: at(0) }), Some((3, 4)));
        assert_eq!(resolve(&past, ScanPair { from: at(2 * DAY), to: at(0) }), Some((0, 4)));
    }

    #[test]
    fn the_disk_change_has_both_values_and_its_move() {
        let past = [on_disk(DAY, 1_000), on_disk(0, 600)];

        let comparison = compared(&past);

        assert_eq!(
            comparison.disk,
            Some(DiskChange {
                from: ByteSize::new(1_000 * MB),
                to: ByteSize::new(600 * MB),
                moved: Some(moved(Shrank, 400)),
            })
        );
        assert_eq!(comparison.notes, []);
    }

    #[test]
    fn apps_and_folders_share_one_list_the_largest_move_first() {
        let folders =
            |documents, movies| vec![past_folder("Documents", mb(documents)), past_folder("Movies", mb(movies))];
        let past = [
            PastPoint { apps: vec![past_app(mb(100))], folders: folders(900, 100), ..past(DAY) },
            PastPoint { apps: vec![past_app(mb(400))], folders: folders(400, 400), ..past(0) },
        ];

        assert_eq!(
            places_of(&compared(&past)),
            [
                (GrownKind::Folder, "Documents".to_owned(), Shrank, 500),
                (GrownKind::Folder, "Movies".to_owned(), Grew, 300),
                (GrownKind::App, "Recorder".to_owned(), Grew, 300),
            ]
        );
    }

    #[test]
    fn the_lists_hold_eight_lines_and_count_the_rest() {
        let names: Vec<String> = (0..10).map(|index| format!("Folder {index}")).collect();
        let folders = |size: u64| -> Vec<_> {
            names.iter().enumerate().map(|(index, name)| past_folder(name, mb(size + 100 * index as u64))).collect()
        };
        let categories = |size: u64| -> Vec<_> {
            IDS.iter().take(10).enumerate().map(|(index, id)| whole(id, mb(size + 100 * index as u64))).collect()
        };
        let past = [
            PastPoint { folders: folders(100), categories: categories(100), ..past(DAY) },
            PastPoint { folders: folders(1_100), categories: categories(1_100), ..past(0) },
        ];

        let comparison = compared(&past);

        assert_eq!(comparison.places.len(), 8);
        assert_eq!(comparison.more_places, 2);
        assert_eq!(comparison.categories.len(), 8);
        assert_eq!(comparison.more_categories, 2);
        let names: Vec<&str> = comparison.places.iter().map(|place| place.name.as_str()).collect();
        assert_eq!(names, (0..8).map(|index| format!("Folder {index}")).collect::<Vec<_>>());
        let ids: Vec<&str> = categories_of(&comparison).iter().map(|(id, _, _)| *id).collect();
        assert_eq!(ids, ["demo.a", "demo.b", "demo.c", CACHES, "demo.d", "demo.e", "demo.f", "demo.g"]);
    }

    #[test]
    fn the_notes_come_in_their_order() {
        let older = PastPoint {
            categories: vec![PastCategory { whole: None, ..whole(CACHES, mb(100)) }],
            outcome: PointOutcome::Partial,
            ..on_disk(DAY, 100)
        };
        let past = [older, past(0)];

        assert_eq!(
            compared(&past).notes,
            [ComparisonNote::OlderScan, ComparisonNote::PartialScan, ComparisonNote::OtherDisk,]
        );
    }

    #[test]
    fn the_cleaned_sum_and_the_threshold_are_passed_on() {
        let past = [on_disk(DAY, 100), on_disk(0, 100)];
        let cleaned = ByteSize::new(321 * MB);

        let comparison = comparison(&past, 0, 1, &RULES, &GROWTH, shown, |_| true, cleaned).unwrap();

        assert_eq!(comparison.cleaned, cleaned);
        assert_eq!(comparison.min, GROWTH.min);
    }

    #[test]
    fn a_macos_update_between_is_named() {
        let on = |macos, ago| PastPoint { macos, ..past(ago) };

        assert_eq!(
            compared(&[on(Some(version(26, 1)), DAY), on(Some(version(27, 0)), 0)]).macos.as_deref(),
            Some("27.0")
        );
        assert_eq!(compared(&[on(None, DAY), on(Some(version(27, 0)), 0)]).macos, None);
        assert_eq!(compared(&[on(Some(version(27, 0)), DAY), on(Some(version(27, 0)), 0)]).macos, None);
    }
}
