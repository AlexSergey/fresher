//! Tests of the timeline over points built from a few numbers: the links, the tiles, their runs and the pair.

use super::timeline;
use crate::growth::test_points::*;
use crate::history::test_scans::*;
use crate::history::{CategorySeries, History, Link, ScanPair, SeriesChange};
use crate::{ByteSize, PastCategory, PastEmpty, PastPoint, Timestamp};

use crate::growth::Direction::{Grew, Shrank};
use Link::{Gap, Joined, None as Unlinked};

/// The timeline with the rules of the app, every category of [`IDS`] shown.
fn history(past: &[PastPoint]) -> History {
    timeline(past, &RULES, &GROWTH, shown)
}

/// The links of a series.
fn links(values: &[crate::history::SeriesValue]) -> Vec<Link> {
    values.iter().map(|value| value.link).collect()
}

/// The values of a series in MB, `None` where not known.
fn sizes(values: &[crate::history::SeriesValue]) -> Vec<Option<u64>> {
    values.iter().map(|value| value.bytes.map(|bytes| bytes.bytes() / MB)).collect()
}

/// The tile of `demo.caches`.
fn caches_tile(history: &History) -> Option<&CategorySeries> {
    history.categories.iter().find(|series| series.category.as_str() == CACHES)
}

/// Points made a day apart, the oldest `days` days before `NOW`, each listing `demo.caches` at the size given, or not
/// knowing it at `None`.
fn caches_over(days: u64, sizes: &[Option<PastCategory>]) -> Vec<PastPoint> {
    sizes
        .iter()
        .enumerate()
        .map(|(index, category)| listing((days - index as u64) * DAY, category.iter().cloned().collect()))
        .collect()
}

fn at(ago: u64) -> Timestamp {
    Timestamp::from_secs(NOW - ago)
}

mod negative {
    use super::*;

    #[test]
    fn no_points_have_no_scans_and_no_pair() {
        let history = history(&[]);

        assert_eq!(history.problem, None);
        assert_eq!(history.scans, []);
        assert_eq!(history.used, []);
        assert_eq!(history.categories, []);
        assert_eq!(history.capacity, None);
        assert_eq!(history.pair, None);
    }

    #[test]
    fn one_scan_has_no_pair() {
        let history = history(&[on_disk(0, 500)]);

        assert_eq!(history.scans.len(), 1);
        assert_eq!(history.pair, None);
    }

    #[test]
    fn the_first_value_is_never_linked() {
        let past = caches_over(1, &[Some(whole(CACHES, mb(300))), Some(whole(CACHES, mb(400)))]);
        let past: Vec<PastPoint> =
            past.into_iter().map(|point| PastPoint { volume: Some(disk(500, 1_000_000)), ..point }).collect();

        let history = history(&past);

        assert_eq!(links(&history.used), [Unlinked, Joined]);
        assert_eq!(links(&caches_tile(&history).unwrap().values), [Unlinked, Joined]);
    }

    #[test]
    fn two_scans_on_disks_of_other_sizes_are_not_linked() {
        let past = [
            PastPoint { volume: Some(disk(500, 1_000_000)), ..past(DAY) },
            PastPoint { volume: Some(disk(500, 2_000_000)), ..past(0) },
        ];

        let history = history(&past);

        assert_eq!(sizes(&history.used), [Some(500), Some(500)]);
        assert_eq!(links(&history.used), [Unlinked, Unlinked]);
    }

    #[test]
    fn a_scan_without_a_volume_breaks_the_used_line() {
        let past = [on_disk(2 * DAY, 500), past(DAY), on_disk(0, 700)];

        let history = history(&past);

        assert_eq!(sizes(&history.used), [Some(500), None, Some(700)]);
        assert_eq!(links(&history.used), [Unlinked, Unlinked, Unlinked]);
    }

    #[test]
    fn a_scan_dated_before_the_one_before_is_not_linked() {
        let earlier = [on_disk(DAY, 500), on_disk(2 * DAY, 600), on_disk(2 * DAY, 700), on_disk(0, 800)];

        let history = history(&earlier);

        assert_eq!(
            history.scans.iter().map(|scan| scan.at).collect::<Vec<_>>(),
            [at(DAY), at(2 * DAY), at(2 * DAY), at(0)]
        );
        assert_eq!(links(&history.used), [Unlinked, Unlinked, Unlinked, Joined]);
    }

    #[test]
    fn a_category_missing_from_a_scan_between_breaks_its_line() {
        let caches = Some(whole(CACHES, mb(300)));
        let past = caches_over(3, &[caches.clone(), None, caches.clone(), caches]);

        let tile = history(&past).categories.into_iter().next().unwrap();

        assert_eq!(sizes(&tile.values), [Some(300), None, Some(300), Some(300)]);
        assert_eq!(links(&tile.values), [Unlinked, Unlinked, Unlinked, Joined]);
    }

    #[test]
    fn a_category_of_another_revision_is_not_linked() {
        let revised = PastCategory { revision: 2, ..whole(CACHES, mb(300)) };
        let past = caches_over(2, &[Some(whole(CACHES, mb(300))), Some(revised.clone()), Some(revised)]);

        let tile = history(&past).categories.into_iter().next().unwrap();

        assert_eq!(links(&tile.values), [Unlinked, Unlinked, Joined]);
    }

    #[test]
    fn a_partial_value_is_kept_partial_and_not_linked() {
        let complete = Some(whole(CACHES, mb(300)));
        let past = caches_over(3, &[complete.clone(), Some(whole(CACHES, partial(200))), complete.clone(), complete]);

        let tile = history(&past).categories.into_iter().next().unwrap();

        assert_eq!(sizes(&tile.values), [Some(300), Some(200), Some(300), Some(300)]);
        assert_eq!(tile.values.iter().map(|value| value.partial).collect::<Vec<_>>(), [false, true, false, false]);
        assert_eq!(links(&tile.values), [Unlinked, Unlinked, Unlinked, Joined]);
    }

    #[test]
    fn a_category_by_status_or_hidden_now_has_no_tile() {
        let both = |size| vec![whole(CACHES, mb(size)), whole("demo.leftovers", mb(size))];
        let past = [listing(DAY, both(300)), listing(0, both(500))];

        let everything = timeline(&past, &RULES, &GROWTH, |id| shown(id).or_else(|| shown(CACHES)));
        let history = history(&past);

        assert_eq!(everything.categories.len(), 2);
        assert_eq!(history.categories.len(), 1);
        assert_eq!(history.categories[0].category.as_str(), CACHES);
        assert_eq!(timeline(&past, &RULES, &GROWTH, |_| None).categories, []);
    }

    #[test]
    fn a_category_known_in_one_scan_only_has_no_tile() {
        let past = caches_over(2, &[None, Some(whole(CACHES, mb(300))), None]);

        assert_eq!(history(&past).categories, []);
    }

    #[test]
    fn an_older_point_gives_no_category_value() {
        let older = PastPoint {
            categories: vec![PastCategory { whole: None, ..whole("demo.a", mb(100)) }],
            empty: vec![PastEmpty { id: CACHES.into(), revision: 1 }],
            ..past(2 * DAY)
        };
        assert!(older.is_older_form());
        let past = [older, listing(DAY, vec![whole(CACHES, mb(300))]), listing(0, vec![whole(CACHES, mb(300))])];

        let history = history(&past);

        let tile = caches_tile(&history).unwrap();
        assert_eq!(sizes(&tile.values), [None, Some(300), Some(300)]);
        assert_eq!(links(&tile.values), [Unlinked, Unlinked, Joined]);
        assert_eq!(history.categories.len(), 1);
    }

    #[test]
    fn a_change_under_the_threshold_is_not_told() {
        let past = caches_over(1, &[Some(whole(CACHES, mb(300))), Some(whole(CACHES, mb(399)))]);

        let tile = history(&past).categories.into_iter().next().unwrap();

        assert_eq!(links(&tile.values), [Unlinked, Joined]);
        assert_eq!(tile.change, None);
    }

    #[test]
    fn an_unchanged_or_unknown_macos_gives_no_mark() {
        let versions = [None, Some(version(26, 1)), Some(version(26, 1)), None, Some(version(26, 1))];
        let past: Vec<PastPoint> = versions
            .iter()
            .enumerate()
            .map(|(index, macos)| PastPoint { macos: *macos, ..past((5 - index as u64) * DAY) })
            .collect();

        let history = history(&past);

        assert!(history.scans.iter().all(|scan| scan.macos.is_none()));
    }
}

mod positive {
    use super::*;

    #[test]
    fn the_used_space_of_each_scan_is_listed_oldest_first() {
        let past = [
            on_disk(2 * DAY, 100),
            on_disk(DAY, 200),
            PastPoint { outcome: crate::PointOutcome::Partial, ..on_disk(0, 300) },
        ];

        let history = history(&past);

        assert_eq!(history.scans.iter().map(|scan| scan.at).collect::<Vec<_>>(), [at(2 * DAY), at(DAY), at(0)]);
        assert_eq!(history.scans.iter().map(|scan| scan.partial).collect::<Vec<_>>(), [false, false, true]);
        assert_eq!(sizes(&history.used), [Some(100), Some(200), Some(300)]);
        assert!(history.used.iter().all(|value| !value.partial));
        assert_eq!(links(&history.used), [Unlinked, Joined, Joined]);
    }

    #[test]
    fn two_scans_more_than_fourteen_days_apart_are_a_gap() {
        let past = [on_disk(14 * DAY + 1, 100), on_disk(0, 200)];

        assert_eq!(links(&history(&past).used), [Unlinked, Gap]);
    }

    #[test]
    fn exactly_fourteen_days_is_joined() {
        let past = [on_disk(14 * DAY, 100), on_disk(0, 200)];

        assert_eq!(links(&history(&past).used), [Unlinked, Joined]);
    }

    #[test]
    fn the_tiles_are_the_largest_categories_at_most_twelve() {
        let at_size = |size: u64| -> Vec<PastCategory> {
            IDS.iter().enumerate().map(|(index, id)| whole(id, mb(size + 200 * (index as u64 / 2)))).collect()
        };
        let past = [listing(DAY, at_size(1_000)), listing(0, at_size(1_000))];

        let history = history(&past);

        let tiles: Vec<(&str, u64)> =
            history.categories.iter().map(|tile| (tile.category.as_str(), tile.latest.bytes() / MB)).collect();
        assert_eq!(
            tiles,
            [
                ("demo.l", 2_200),
                ("demo.m", 2_200),
                ("demo.j", 2_000),
                ("demo.k", 2_000),
                ("demo.h", 1_800),
                ("demo.i", 1_800),
                ("demo.f", 1_600),
                ("demo.g", 1_600),
                ("demo.d", 1_400),
                ("demo.e", 1_400),
                ("demo.b", 1_200),
                ("demo.c", 1_200),
            ]
        );
    }

    #[test]
    fn an_empty_category_counts_as_a_complete_zero_and_links() {
        let emptied = PastPoint { empty: vec![PastEmpty { id: CACHES.into(), revision: 1 }], ..past(DAY) };
        let past = [emptied, listing(0, vec![whole(CACHES, mb(300))])];

        let tile = history(&past).categories.into_iter().next().unwrap();

        assert_eq!(sizes(&tile.values), [Some(0), Some(300)]);
        assert!(tile.values.iter().all(|value| !value.partial));
        assert_eq!(links(&tile.values), [Unlinked, Joined]);
        assert_eq!(tile.change, Some(SeriesChange { direction: Grew, by: ByteSize::new(300 * MB), since: at(DAY) }));
    }

    #[test]
    fn the_change_is_measured_over_the_newest_unbroken_run() {
        let caches = |size| Some(whole(CACHES, mb(size)));
        let past = caches_over(6, &[caches(1_000), caches(150), None, caches(200), caches(350), caches(500), None]);

        let tile = history(&past).categories.into_iter().next().unwrap();

        assert_eq!(links(&tile.values), [Unlinked, Joined, Unlinked, Unlinked, Joined, Joined, Unlinked]);
        assert_eq!(tile.latest, ByteSize::new(500 * MB));
        assert_eq!(
            tile.change,
            Some(SeriesChange { direction: Grew, by: ByteSize::new(300 * MB), since: at(3 * DAY) })
        );
    }

    #[test]
    fn a_shrinking_run_is_told_shrank() {
        let past = caches_over(1, &[Some(whole(CACHES, mb(900))), Some(whole(CACHES, mb(400)))]);

        let tile = history(&past).categories.into_iter().next().unwrap();

        assert_eq!(tile.change, Some(SeriesChange { direction: Shrank, by: ByteSize::new(500 * MB), since: at(DAY) }));
    }

    #[test]
    fn a_macos_update_marks_the_first_scan_on_the_new_version() {
        let versions = [Some(version(26, 1)), Some(version(26, 1)), None, Some(version(27, 0)), Some(version(27, 0))];
        let past: Vec<PastPoint> = versions
            .iter()
            .enumerate()
            .map(|(index, macos)| PastPoint { macos: *macos, ..past((5 - index as u64) * DAY) })
            .collect();

        let history = history(&past);

        let marks: Vec<Option<&str>> = history.scans.iter().map(|scan| scan.macos.as_deref()).collect();
        assert_eq!(marks, [None, None, None, Some("27.0"), None]);
    }

    #[test]
    fn the_capacity_is_that_of_the_newest_scan_with_a_volume() {
        let past = [
            PastPoint { volume: Some(disk(100, 500)), ..past(2 * DAY) },
            PastPoint { volume: Some(disk(100, 1_000)), ..past(DAY) },
            past(0),
        ];

        assert_eq!(history(&past).capacity, Some(ByteSize::new(1_000 * MB)));
    }

    #[test]
    fn the_default_pair_is_the_newest_and_its_reference() {
        let past = [past(10 * DAY), past(3 * DAY), past(2 * HOUR), past(0)];

        assert_eq!(history(&past).pair, Some(ScanPair { from: at(3 * DAY), to: at(0) }));
    }

    #[test]
    fn the_default_pair_falls_back_to_the_scan_just_before() {
        let apart = [past(5 * HOUR), past(2 * HOUR), past(0)];
        let same_second = [past(5 * HOUR), past(0), past(0)];

        assert_eq!(history(&apart).pair, Some(ScanPair { from: at(2 * HOUR), to: at(0) }));
        assert_eq!(history(&same_second).pair, Some(ScanPair { from: at(5 * HOUR), to: at(0) }));
    }
}
