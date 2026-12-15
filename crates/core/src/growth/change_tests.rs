//! Tests of the change between two past points, either way, over points built from a few numbers.

use super::{Changed, Direction, Moved, change};
use crate::growth::test_points::*;
use crate::growth::{GrowthRules, compare};
use crate::{
    BundleId, ByteSize, PastApp, PastCategory, PastEmpty, PastFolder, PastPoint, PointApp, PointSize, ScanPoint,
};

use Direction::{Grew, Shrank};

/// What moved, with the rules of the app and no category by status.
fn changed(from: &PastPoint, to: &PastPoint, between: &[PastPoint]) -> Changed {
    change(from, to, between, &GrowthRules::DEFAULT, |_| false)
}

/// Each category that moved: its id, which way and by how much, in MB.
fn categories_of(changed: &Changed) -> Vec<(String, Direction, u64)> {
    changed.categories.iter().map(|of| (of.id.clone(), of.moved.direction, of.moved.by.bytes() / MB)).collect()
}

/// Each app that moved: its name, which way and by how much, in MB.
fn apps_of(changed: &Changed) -> Vec<(String, Direction, u64)> {
    changed.apps.iter().map(|of| (of.name.clone(), of.moved.direction, of.moved.by.bytes() / MB)).collect()
}

/// Each folder that moved: its name, which way and by how much, in MB.
fn folders_of(changed: &Changed) -> Vec<(String, Direction, u64)> {
    changed.folders.iter().map(|of| (of.name.clone(), of.moved.direction, of.moved.by.bytes() / MB)).collect()
}

/// The category `demo.caches` that moved from `from` to `to`, with nothing between.
fn categories(from: PastCategory, to: PastCategory) -> Vec<(String, Direction, u64)> {
    let (from, to) = (with_category(from, 2 * DAY), with_category(to, DAY));
    categories_of(&changed(&from, &to, &[]))
}

/// The app that moved from `from` to `to`, with nothing between.
fn apps(from: PastApp, to: PastApp) -> Vec<(String, Direction, u64)> {
    let from = PastPoint { apps: vec![from], ..past(2 * DAY) };
    let to = PastPoint { apps: vec![to], ..past(DAY) };
    apps_of(&changed(&from, &to, &[]))
}

/// The folders that moved from `from` to `to`, with nothing between.
fn folders(from: Vec<PastFolder>, to: Vec<PastFolder>) -> Vec<(String, Direction, u64)> {
    let from = PastPoint { folders: from, ..past(2 * DAY) };
    let to = PastPoint { folders: to, ..past(DAY) };
    folders_of(&changed(&from, &to, &[]))
}

/// A point made `ago` seconds before [`NOW`] that lists `category` alone.
fn with_category(category: PastCategory, ago: u64) -> PastPoint {
    PastPoint { categories: vec![category], ..past(ago) }
}

/// The category `demo.caches`, offered and whole alike.
fn caches(size: PointSize) -> PastCategory {
    past_category(size, size)
}

/// A size of `bytes` known in full.
fn bytes(bytes: u64) -> PointSize {
    PointSize { bytes: ByteSize::new(bytes), partial: false }
}

/// Nothing moved.
const NOTHING: [(String, Direction, u64); 0] = [];

mod negative {
    use super::*;

    #[test]
    fn the_same_point_twice_changes_nothing() {
        let point = PastPoint {
            categories: vec![caches(mb(900))],
            empty: vec![PastEmpty { id: "demo.logs".into(), revision: 1 }],
            apps: vec![past_app(mb(900))],
            folders: vec![past_folder("Movies", mb(900))],
            ..past(DAY)
        };

        assert_eq!(
            changed(&point, &point.clone(), &[]),
            Changed { apps: Vec::new(), folders: Vec::new(), categories: Vec::new() }
        );
    }

    #[test]
    fn a_move_under_the_threshold_is_not_told_either_way() {
        let (low, high) = (mb(100), bytes(200 * MB - 1));
        for (from, to) in [(low, high), (high, low)] {
            assert_eq!(categories(caches(from), caches(to)), NOTHING);
            assert_eq!(apps(past_app(from), past_app(to)), NOTHING);
            assert_eq!(folders(vec![past_folder("Movies", from)], vec![past_folder("Movies", to)]), NOTHING);
        }
    }

    #[test]
    fn a_category_of_another_revision_is_not_told_shrinking() {
        let now = PastCategory { revision: 2, ..caches(mb(100)) };

        assert_eq!(categories(caches(mb(900)), now), NOTHING);
    }

    #[test]
    fn a_category_with_another_number_of_what_is_ignored_is_not_told() {
        for (from, to) in [(None, Some(7)), (Some(7), None), (Some(7), Some(8))] {
            let from = PastCategory { without: from, ..caches(mb(900)) };
            let to = PastCategory { without: to, ..caches(mb(100)) };

            assert_eq!(categories(from.clone(), to.clone()), NOTHING, "{from:?} {to:?}");
        }
    }

    #[test]
    fn a_category_partial_in_either_point_is_not_told() {
        let (small, large) = (mb(100), mb(900));
        for (from, to) in [
            (past_category(small, partial(100)), caches(large)),
            (caches(small), past_category(large, partial(900))),
            (past_category(large, partial(900)), caches(small)),
            (caches(large), past_category(small, partial(100))),
        ] {
            assert_eq!(categories(from.clone(), to.clone()), NOTHING, "{from:?} {to:?}");
        }
    }

    #[test]
    fn a_category_by_status_is_not_told() {
        let (from, to) = (with_category(caches(mb(900)), 2 * DAY), with_category(caches(mb(100)), DAY));

        let changed = change(&from, &to, &[], &GrowthRules::DEFAULT, |id| id == CACHES);

        assert_eq!(categories_of(&changed), NOTHING);
    }

    #[test]
    fn a_category_of_an_older_point_is_not_told() {
        let old = PastCategory { whole: None, ..caches(mb(100)) };

        assert_eq!(categories(old.clone(), caches(mb(900))), NOTHING);
        assert_eq!(categories(caches(mb(900)), old), NOTHING);
    }

    #[test]
    fn an_app_closed_in_between_moves_no_category() {
        // What is offered moves when an app closes or an item turns old; the space the category takes does not.
        let (held, offered) = (past_category(mb(0), mb(2_000)), caches(mb(2_000)));

        assert_eq!(categories(held.clone(), offered.clone()), NOTHING);
        assert_eq!(categories(offered, held), NOTHING);
    }

    #[test]
    fn a_category_missing_from_a_point_between_is_not_told() {
        let (from, to) = (with_category(caches(mb(100)), 3 * DAY), with_category(caches(mb(900)), DAY));
        let a_path = PastCategory { without: Some(7), ..caches(mb(500)) };

        for between in [past(2 * DAY), with_category(a_path, 2 * DAY)] {
            assert_eq!(categories_of(&changed(&from, &to, std::slice::from_ref(&between))), NOTHING, "{between:?}");
        }
    }

    #[test]
    fn an_app_whose_folders_have_other_names_is_not_told_shrinking() {
        for (from, to) in [(Some(5), Some(6)), (None, Some(5)), (Some(5), None), (None, None)] {
            let from = PastApp { names: from, ..past_app(mb(900)) };
            let to = PastApp { names: to, ..past_app(mb(100)) };

            assert_eq!(apps(from.clone(), to.clone()), NOTHING, "{from:?} {to:?}");
        }
    }

    #[test]
    fn an_app_not_installed_in_both_is_not_told() {
        let removed = PastApp { installed: false, ..past_app(mb(100)) };

        assert_eq!(apps(past_app(mb(900)), removed.clone()), NOTHING);
        assert_eq!(apps(removed, past_app(mb(900))), NOTHING);
    }

    #[test]
    fn an_app_id_the_core_refuses_matches_nothing() {
        for id in ["", "no id", ".com.example", "com..example"] {
            let (from, to) =
                (PastApp { id: id.into(), ..past_app(mb(100)) }, PastApp { id: id.into(), ..past_app(mb(900)) });

            assert_eq!(apps(from, to), NOTHING, "{id:?}");
        }
    }

    #[test]
    fn a_partial_app_or_folder_is_not_told() {
        assert_eq!(apps(past_app(partial(900)), past_app(mb(100))), NOTHING);
        assert_eq!(apps(past_app(mb(100)), past_app(partial(900))), NOTHING);
        assert_eq!(apps(PastApp { data: None, ..past_app(mb(0)) }, past_app(mb(900))), NOTHING);
        assert_eq!(folders(vec![past_folder("Movies", partial(900))], vec![past_folder("Movies", mb(100))]), NOTHING);
        assert_eq!(folders(vec![past_folder("Movies", mb(100))], vec![past_folder("Movies", partial(900))]), NOTHING);
    }

    #[test]
    fn library_applications_and_hidden_folders_are_never_told() {
        for name in ["Library", "Applications", ".cache"] {
            let told = folders(vec![past_folder(name, mb(900))], vec![past_folder(name, mb(100))]);

            assert_eq!(told, NOTHING, "{name}");
        }
    }

    #[test]
    fn a_folder_with_another_number_in_a_point_between_is_not_told() {
        let from = PastPoint { folders: vec![past_folder("Movies", mb(900))], ..past(3 * DAY) };
        let to = PastPoint { folders: vec![past_folder("Movies", mb(100))], ..past(DAY) };
        let ignored = PastFolder { without: Some(7), ..past_folder("Movies", mb(500)) };

        for between in [past(2 * DAY), PastPoint { folders: vec![ignored], ..past(2 * DAY) }] {
            assert_eq!(folders_of(&changed(&from, &to, std::slice::from_ref(&between))), NOTHING, "{between:?}");
        }
    }

    #[test]
    fn a_partial_offered_size_grows_nothing_on_the_tile_though_the_space_is_told() {
        // The shared rule asks for a complete `whole` alone; the tile measures what is offered too.
        let then = with_category(past_category(mb(100), mb(100)), DAY);
        let now = ScanPoint { categories: vec![category(partial(900), mb(900))], ..now() };

        let grew = compare(&now, &then, &[], &GrowthRules::DEFAULT, |_| false);

        assert_eq!(grew.categories, []);
        assert_eq!(categories_of(&changed(&then, &PastPoint::from(&now), &[])), [(CACHES.into(), Grew, 800)]);
    }
}

mod positive {
    use super::*;

    #[test]
    fn a_folder_that_shrank_is_told_as_shrank() {
        let from = vec![past_folder("Music", mb(100)), past_folder("Movies", mb(900))];

        assert_eq!(folders(from, vec![past_folder("Movies", mb(100))]), [("Movies".into(), Shrank, 800)]);
    }

    #[test]
    fn a_category_is_measured_by_the_space_it_takes() {
        let from = past_category(mb(1_000), mb(1_000));
        let to = past_category(mb(1_500), mb(3_000));

        assert_eq!(categories(from, to), [(CACHES.into(), Grew, 2_000)]);
    }

    #[test]
    fn a_category_empty_then_and_large_now_is_told_grown() {
        let to = with_category(caches(mb(900)), DAY);

        assert_eq!(categories_of(&changed(&emptied_then(), &to, &[])), [(CACHES.into(), Grew, 900)]);
    }

    #[test]
    fn a_category_large_then_and_empty_now_is_told_shrank() {
        let from = with_category(caches(mb(900)), 2 * DAY);

        assert_eq!(categories_of(&changed(&from, &emptied_then(), &[])), [(CACHES.into(), Shrank, 900)]);
    }

    #[test]
    fn an_apps_data_that_shrank_is_told_with_its_name_in_the_later_point() {
        let from = PastApp { name: "Recorder".into(), ..past_app(mb(900)) };
        let to = PastApp { id: APP.to_ascii_uppercase(), name: "Recorder 2".into(), ..past_app(mb(100)) };

        assert_eq!(apps(from, to), [("Recorder 2".into(), Shrank, 800)]);
    }

    #[test]
    fn the_largest_move_comes_first_whatever_its_direction() {
        let from = [("Work", 900), ("Movies", 100), ("Games", 600), ("Music", 100)];
        let to = [("Work", 200), ("Movies", 500), ("Games", 200), ("Music", 300)];

        let told = folders(
            from.map(|(name, size)| past_folder(name, mb(size))).to_vec(),
            to.map(|(name, size)| past_folder(name, mb(size))).to_vec(),
        );

        assert_eq!(
            told,
            [
                ("Work".into(), Shrank, 700),
                ("Games".into(), Shrank, 400),
                ("Movies".into(), Grew, 400),
                ("Music".into(), Grew, 200),
            ]
        );
    }

    #[test]
    fn the_largest_category_move_comes_first_then_by_id() {
        let logs = |size| PastCategory { id: "demo.logs".into(), ..caches(mb(size)) };
        let trash = |size| PastCategory { id: "demo.trash".into(), ..caches(mb(size)) };
        let from = PastPoint { categories: vec![caches(mb(100)), logs(900), trash(100)], ..past(2 * DAY) };
        let to = PastPoint { categories: vec![trash(500), caches(mb(500)), logs(100)], ..past(DAY) };

        assert_eq!(
            categories_of(&changed(&from, &to, &[])),
            [("demo.logs".into(), Shrank, 800), (CACHES.into(), Grew, 400), ("demo.trash".into(), Grew, 400),]
        );
    }

    #[test]
    fn the_threshold_itself_is_told_either_way() {
        for (from, to, direction) in [(100, 200, Grew), (200, 100, Shrank)] {
            let (from, to) = (mb(from), mb(to));

            assert_eq!(categories(caches(from), caches(to)), [(CACHES.into(), direction, 100)]);
            assert_eq!(apps(past_app(from), past_app(to)), [("Recorder".into(), direction, 100)]);
            assert_eq!(
                folders(vec![past_folder("Movies", from)], vec![past_folder("Movies", to)]),
                [("Movies".into(), direction, 100)]
            );
        }
    }

    #[test]
    fn a_move_of_bytes_is_the_move_of_complete_sizes() {
        let min = ByteSize::new(100 * MB);
        for (from, to) in [(100, 900), (900, 100), (100, 150), (300, 300)] {
            let (from, to) = (mb(from), mb(to));

            assert_eq!(Moved::of(from.bytes, to.bytes, min), Moved::between(from, to, min), "{from:?} {to:?}");
        }
    }

    #[test]
    fn what_compare_tells_of_apps_and_folders_change_tells_alike() {
        let other =
            |names| PastApp { id: "com.example.Other".into(), name: "Other".into(), names, ..past_app(mb(100)) };
        let then = PastPoint {
            apps: vec![past_app(mb(100)), other(Some(5))],
            folders: [("Movies", 100), ("Music", 100), ("Work", 100), ("Library", 100), ("Games", 600)]
                .map(|(name, size)| past_folder(name, mb(size)))
                .to_vec(),
            ..past(DAY)
        };
        let to = PastPoint {
            apps: vec![past_app(mb(900)), PastApp { data: Some(mb(900)), ..other(Some(6)) }],
            folders: [("Movies", 900), ("Music", 150), ("Work", 300), ("Library", 900), ("Games", 50)]
                .map(|(name, size)| past_folder(name, mb(size)))
                .to_vec(),
            ..past(0)
        };
        let now = ScanPoint {
            apps: vec![
                app(mb(900)),
                PointApp {
                    id: BundleId::new("com.example.Other").unwrap(),
                    name: "Other".into(),
                    names: Some(6),
                    ..app(mb(900))
                },
            ],
            folders: to.folders.iter().map(|of| folder(&of.name, of.size)).collect(),
            ..now()
        };
        assert_eq!(PastPoint::from(&now), to);

        let grew = compare(&now, &then, &[], &GrowthRules::DEFAULT, |_| false);
        let changed = changed(&then, &to, &[]);

        let grown = |told: Vec<(String, Direction, u64)>| -> Vec<(String, u64)> {
            told.into_iter().filter(|(_, direction, _)| *direction == Grew).map(|(name, _, by)| (name, by)).collect()
        };
        let compared: Vec<(String, u64)> =
            grew.apps.iter().map(|app| (app.name.clone(), app.by.bytes() / MB)).collect();
        let folders: Vec<(String, u64)> =
            grew.folders.iter().map(|folder| (folder.name.clone(), folder.by.bytes() / MB)).collect();
        assert_eq!(compared, [("Recorder".into(), 800)]);
        assert_eq!(folders, [("Movies".into(), 800), ("Work".into(), 200)]);
        assert_eq!(grown(apps_of(&changed)), compared);
        assert_eq!(grown(folders_of(&changed)), folders);
    }
}
