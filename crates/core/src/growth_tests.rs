//! Tests of the reference's choice and of the comparison of two points, over points built from a few numbers.

use super::{Grew, GrowthRules, compare};
use crate::{
    BundleId, ByteSize, CategoryIcon, CategoryId, ModuleId, PastApp, PastCategory, PastEmpty, PastFolder, PastPoint,
    PointApp, PointCategory, PointEmpty, PointFolder, PointOutcome, PointRest, PointSize, ScanPoint, SystemVersion,
    Timestamp,
};

const MB: u64 = 1_000_000;
const HOUR: u64 = 3_600;
const DAY: u64 = 24 * HOUR;
/// When the scan compared was made.
const NOW: u64 = 1_800_000_000;
const CACHES: &str = "demo.caches";
const APP: &str = "com.example.Recorder";

fn mb(size: u64) -> PointSize {
    PointSize { bytes: ByteSize::new(size * MB), partial: false }
}

fn partial(size: u64) -> PointSize {
    PointSize { partial: true, ..mb(size) }
}

fn now() -> ScanPoint {
    ScanPoint {
        at: Timestamp::from_secs(NOW),
        app_version: "0.5.0".into(),
        macos: None,
        outcome: PointOutcome::Completed,
        volume: None,
        categories: Vec::new(),
        empty: Vec::new(),
        modules: Vec::new(),
        apps: Vec::new(),
        folders: Vec::new(),
        rest: PointRest::default(),
    }
}

/// A point made `ago` seconds before [`NOW`], with nothing in it.
fn past(ago: u64) -> PastPoint {
    PastPoint {
        at: Timestamp::from_secs(NOW - ago),
        macos: None,
        categories: Vec::new(),
        empty: Vec::new(),
        apps: Vec::new(),
        folders: Vec::new(),
    }
}

fn then() -> PastPoint {
    past(DAY)
}

/// The point of then, the category `demo.caches` of revision 1 proven empty.
fn emptied_then() -> PastPoint {
    PastPoint { empty: vec![PastEmpty { id: CACHES.into(), revision: 1 }], ..then() }
}

/// The category `demo.caches` of revision 1 now.
fn category(size: PointSize, whole: PointSize) -> PointCategory {
    let module = ModuleId::new("demo").unwrap();
    PointCategory {
        id: CategoryId::new(module, CACHES).unwrap(),
        revision: 1,
        name: "Caches".into(),
        kind: CategoryIcon::Cache,
        module,
        size,
        whole,
        without: None,
    }
}

/// The category `demo.caches` of revision 1 then.
fn past_category(size: PointSize, whole: PointSize) -> PastCategory {
    PastCategory { id: CACHES.into(), revision: 1, size, whole: Some(whole), without: None }
}

/// The installed app now, its data `data`, its folders' names the number 5.
fn app(data: PointSize) -> PointApp {
    PointApp {
        id: BundleId::new(APP).unwrap(),
        name: "Recorder".into(),
        installed: true,
        size: mb(1),
        data,
        without: None,
        names: Some(5),
    }
}

/// The installed app then.
fn past_app(data: PointSize) -> PastApp {
    PastApp { id: APP.into(), installed: true, size: mb(1), data: Some(data), without: None, names: Some(5) }
}

fn folder(name: &str, size: PointSize) -> PointFolder {
    PointFolder { name: name.into(), size, without: None }
}

fn past_folder(name: &str, size: PointSize) -> PastFolder {
    PastFolder { name: name.into(), size, without: None }
}

/// What grew, with the rules of the app and no category by status.
fn grew(now: &ScanPoint, then: &PastPoint, between: &[PastPoint]) -> Grew {
    compare(now, then, between, &GrowthRules::DEFAULT, |_| false)
}

/// The growth of each category, in MB, with nothing between.
fn categories(now: PointCategory, then: PastCategory) -> Vec<u64> {
    let now = ScanPoint { categories: vec![now], ..self::now() };
    categories_of(&grew(&now, &PastPoint { categories: vec![then], ..self::then() }, &[]))
}

fn categories_of(grew: &Grew) -> Vec<u64> {
    grew.categories.iter().map(|(_, by)| by.bytes() / MB).collect()
}

/// The name of each app that grew and by how much, in MB, with nothing between.
fn apps(now: PointApp, then: PastApp) -> Vec<(String, u64)> {
    let now = ScanPoint { apps: vec![now], ..self::now() };
    let grew = grew(&now, &PastPoint { apps: vec![then], ..self::then() }, &[]);
    grew.apps.into_iter().map(|app| (app.name, app.by.bytes() / MB)).collect()
}

/// The name of each folder that grew and by how much, in MB, with nothing between.
fn folders(now: Vec<PointFolder>, then: Vec<PastFolder>) -> Vec<(String, u64)> {
    folders_after(now, then, &[])
}

fn folders_after(now: Vec<PointFolder>, then: Vec<PastFolder>, between: &[PastPoint]) -> Vec<(String, u64)> {
    let now = ScanPoint { folders: now, ..self::now() };
    let grew = grew(&now, &PastPoint { folders: then, ..self::then() }, between);
    grew.folders.into_iter().map(|folder| (folder.name, folder.by.bytes() / MB)).collect()
}

/// The seconds before [`NOW`] of the reference among `points`, and how many points come after it.
fn reference(points: &[PastPoint]) -> Option<(u64, usize)> {
    let (then, between) = GrowthRules::DEFAULT.reference(Timestamp::from_secs(NOW), points)?;
    Some((NOW - then.at.secs(), between.len()))
}

/// No app and no folder grew.
const NOTHING: [(String, u64); 0] = [];
/// No category grew.
const NO_CATEGORY: [u64; 0] = [];

mod negative {
    use super::*;

    #[test]
    fn no_history_has_no_reference() {
        assert_eq!(reference(&[]), None);
    }

    #[test]
    fn a_point_of_ten_minutes_ago_is_no_reference() {
        assert_eq!(reference(&[past(600)]), None);
        assert_eq!(reference(&[past(20 * HOUR - 1)]), None);
    }

    #[test]
    fn a_point_from_the_future_is_passed_over() {
        let future = PastPoint { at: Timestamp::from_secs(NOW + 30 * DAY), ..past(0) };

        assert_eq!(reference(std::slice::from_ref(&future)), None);
        assert_eq!(reference(&[past(2 * DAY), future]), Some((2 * DAY, 1)));
    }

    #[test]
    fn a_point_dated_decades_ago_is_passed_over() {
        assert_eq!(reference(&[past(NOW)]), None);
        assert_eq!(reference(&[past(730 * DAY + 1)]), None);
        assert_eq!(reference(&[past(2 * DAY), past(NOW)]), Some((2 * DAY, 1)));
    }

    #[test]
    fn an_app_closed_since_then_grows_nothing() {
        assert_eq!(categories(category(mb(2_000), mb(2_000)), past_category(mb(0), mb(2_000))), NO_CATEGORY);
    }

    #[test]
    fn a_cache_of_an_open_app_grows_nothing_on_the_tile() {
        assert_eq!(categories(category(mb(300), mb(2_000)), past_category(mb(300), mb(300))), NO_CATEGORY);
    }

    #[test]
    fn another_revision_is_not_compared() {
        let now = PointCategory { revision: 2, ..category(mb(900), mb(900)) };

        assert_eq!(categories(now, past_category(mb(0), mb(0))), NO_CATEGORY);
    }

    #[test]
    fn a_category_by_status_is_not_compared() {
        let now = ScanPoint { categories: vec![category(mb(900), mb(900))], ..now() };
        let then = PastPoint { categories: vec![past_category(mb(0), mb(0))], ..then() };

        let grew = compare(&now, &then, &[], &GrowthRules::DEFAULT, |id| id.as_str() == CACHES);

        assert_eq!(categories_of(&grew), NO_CATEGORY);
    }

    #[test]
    fn a_category_unknown_then_is_not_compared() {
        let now = ScanPoint { categories: vec![category(mb(900), mb(900))], ..now() };
        let other = PastCategory { id: "demo.logs".into(), ..past_category(mb(0), mb(0)) };
        let empty = vec![PastEmpty { id: "demo.other".into(), revision: 1 }];
        let then = PastPoint { categories: vec![other], empty, ..then() };

        assert_eq!(categories_of(&grew(&now, &then, &[])), NO_CATEGORY);
    }

    #[test]
    fn an_older_point_without_a_whole_is_not_compared() {
        let old = PastCategory { whole: None, ..past_category(mb(0), mb(0)) };

        assert_eq!(categories(category(mb(900), mb(900)), old), NO_CATEGORY);
    }

    #[test]
    fn a_partial_size_on_either_side_is_not_compared() {
        let (small, large) = (mb(100), mb(900));
        for (now, then) in [
            (category(partial(900), large), past_category(small, small)),
            (category(large, partial(900)), past_category(small, small)),
            (category(large, large), past_category(partial(100), small)),
            (category(large, large), past_category(small, partial(100))),
        ] {
            assert_eq!(categories(now.clone(), then.clone()), NO_CATEGORY, "{now:?} {then:?}");
        }
    }

    #[test]
    fn another_number_of_what_is_ignored_is_not_compared() {
        for (now, then) in [(None, Some(7)), (Some(7), None), (Some(7), Some(8))] {
            let now = PointCategory { without: now, ..category(mb(900), mb(900)) };
            let then = PastCategory { without: then, ..past_category(mb(100), mb(100)) };

            assert_eq!(categories(now.clone(), then.clone()), NO_CATEGORY, "{now:?} {then:?}");
        }
    }

    #[test]
    fn an_empty_category_of_another_revision_is_not_compared() {
        let other = PointCategory { revision: 2, ..category(mb(900), mb(900)) };
        let now = ScanPoint { categories: vec![other], ..now() };

        assert_eq!(categories_of(&grew(&now, &emptied_then(), &[])), NO_CATEGORY);
    }

    #[test]
    fn an_empty_category_is_not_compared_when_something_is_ignored_now() {
        let ignoring = PointCategory { without: Some(7), ..category(mb(900), mb(900)) };
        let now = ScanPoint { categories: vec![ignoring], ..now() };

        assert_eq!(categories_of(&grew(&now, &emptied_then(), &[])), NO_CATEGORY);
    }

    #[test]
    fn a_growth_under_the_threshold_is_not_told() {
        let almost = PointSize { bytes: ByteSize::new(200 * MB - 1), partial: false };

        assert_eq!(categories(category(almost, almost), past_category(mb(100), mb(100))), NO_CATEGORY);
        assert_eq!(apps(app(almost), past_app(mb(100))), NOTHING);
        assert_eq!(folders(vec![folder("Movies", almost)], vec![past_folder("Movies", mb(100))]), NOTHING);
    }

    #[test]
    fn what_shrank_is_not_told() {
        assert_eq!(categories(category(mb(100), mb(100)), past_category(mb(900), mb(900))), NO_CATEGORY);
        assert_eq!(categories(category(mb(900), mb(100)), past_category(mb(100), mb(900))), NO_CATEGORY);
        assert_eq!(apps(app(mb(100)), past_app(mb(900))), NOTHING);
        assert_eq!(folders(vec![folder("Movies", mb(100))], vec![past_folder("Movies", mb(900))]), NOTHING);
    }

    #[test]
    fn an_app_not_in_both_points_is_not_compared() {
        for id in ["com.example.Recorder.helper", "com.example.Record", "", "no id"] {
            let other = PastApp { id: id.into(), ..past_app(mb(100)) };

            assert_eq!(apps(app(mb(900)), other), NOTHING, "{id:?}");
        }
    }

    #[test]
    fn an_app_installed_since_then_is_not_compared() {
        let removed = PastApp { installed: false, ..past_app(mb(100)) };
        assert_eq!(apps(app(mb(900)), removed), NOTHING);

        let removed = PointApp { installed: false, ..app(mb(900)) };
        assert_eq!(apps(removed, past_app(mb(100))), NOTHING);
    }

    #[test]
    fn an_app_of_an_older_point_is_not_compared() {
        assert_eq!(apps(app(mb(900)), PastApp { data: None, names: None, ..past_app(mb(0)) }), NOTHING);
        assert_eq!(apps(app(mb(900)), PastApp { data: None, ..past_app(mb(0)) }), NOTHING);
    }

    #[test]
    fn an_app_whose_folders_have_other_names_is_not_compared() {
        for (now, then) in [(Some(5), Some(6)), (None, Some(5)), (Some(5), None), (None, None)] {
            let now = PointApp { names: now, ..app(mb(900)) };
            let then = PastApp { names: then, ..past_app(mb(100)) };

            assert_eq!(apps(now.clone(), then.clone()), NOTHING, "{now:?} {then:?}");
        }
    }

    #[test]
    fn partial_data_is_not_compared() {
        assert_eq!(apps(app(partial(900)), past_app(mb(100))), NOTHING);
        assert_eq!(apps(app(mb(900)), past_app(partial(100))), NOTHING);
    }

    #[test]
    fn an_ignored_path_restored_inside_an_app_grows_nothing() {
        let then = PastApp { without: Some(7), ..past_app(mb(100)) };

        assert_eq!(apps(app(mb(900)), then), NOTHING);
    }

    #[test]
    fn library_applications_and_hidden_folders_are_never_told() {
        for name in ["Library", "Applications", ".cache"] {
            let told = folders(vec![folder(name, mb(900))], vec![past_folder(name, mb(100))]);

            assert_eq!(told, NOTHING, "{name}");
        }
    }

    #[test]
    fn a_folder_partial_then_is_not_compared() {
        assert_eq!(folders(vec![folder("Movies", mb(900))], vec![past_folder("Movies", partial(100))]), NOTHING);
        assert_eq!(folders(vec![folder("Movies", partial(900))], vec![past_folder("Movies", mb(100))]), NOTHING);
    }

    #[test]
    fn a_new_folder_is_not_told() {
        assert_eq!(folders(vec![folder("Movies", mb(900))], vec![past_folder("Music", mb(100))]), NOTHING);
    }

    #[test]
    fn an_older_folder_is_not_compared_when_something_in_it_is_ignored_now() {
        let now = PointFolder { without: Some(7), ..folder("Movies", mb(900)) };

        assert_eq!(folders(vec![now], vec![past_folder("Movies", mb(100))]), NOTHING);
    }

    #[test]
    fn a_category_ignored_in_a_scan_between_is_not_compared() {
        let now = ScanPoint { categories: vec![category(mb(900), mb(900))], ..now() };
        let then = PastPoint { categories: vec![past_category(mb(100), mb(100))], ..then() };
        let whole = PastPoint { categories: then.categories.clone(), ..past(HOUR) };
        let a_path = PastCategory { without: Some(7), ..past_category(mb(100), mb(100)) };

        for between in [past(2 * HOUR), PastPoint { categories: vec![a_path], ..past(2 * HOUR) }] {
            assert_eq!(categories_of(&grew(&now, &then, &[between, whole.clone()])), NO_CATEGORY);
        }
    }

    #[test]
    fn an_app_ignored_in_a_scan_between_is_not_compared() {
        let now = ScanPoint { apps: vec![app(mb(900))], ..now() };
        let then = PastPoint { apps: vec![past_app(mb(100))], ..then() };
        let a_path = PastApp { without: Some(7), ..past_app(mb(100)) };

        for between in [past(HOUR), PastPoint { apps: vec![a_path], ..past(HOUR) }] {
            assert_eq!(grew(&now, &then, &[between]).apps, []);
        }
    }

    #[test]
    fn a_folder_with_another_number_in_a_scan_between_is_not_compared() {
        let ignored = PastFolder { without: Some(7), ..past_folder("Movies", mb(100)) };

        for between in [past(HOUR), PastPoint { folders: vec![ignored], ..past(HOUR) }] {
            let told = folders_after(
                vec![folder("Movies", mb(900))],
                vec![past_folder("Movies", mb(100))],
                std::slice::from_ref(&between),
            );

            assert_eq!(told, NOTHING, "{between:?}");
        }
    }

    #[test]
    fn an_unknown_version_names_no_update() {
        let version = Some(SystemVersion { major: 27, minor: 2 });
        for (now, then) in [(None, version), (version, None), (None, None), (version, version)] {
            let now = ScanPoint { macos: now, ..self::now() };
            let then = PastPoint { macos: then, ..self::then() };

            assert_eq!(grew(&now, &then, &[]).macos, None, "{:?} {:?}", now.macos, then.macos);
        }
    }
}

mod positive {
    use super::*;

    #[test]
    fn the_newest_old_enough_point_is_taken_in_the_files_order() {
        assert_eq!(reference(&[past(9 * DAY), past(2 * DAY), past(5 * DAY), past(HOUR)]), Some((5 * DAY, 1)));
    }

    #[test]
    fn twenty_hours_exactly_is_old_enough() {
        assert_eq!(reference(&[past(20 * HOUR)]), Some((20 * HOUR, 0)));
        assert_eq!(reference(&[past(730 * DAY)]), Some((730 * DAY, 0)));
    }

    #[test]
    fn two_scans_ten_minutes_apart_have_the_same_reference() {
        let first = [past(3 * DAY)];
        let second = [past(3 * DAY), past(600)];
        let before = Timestamp::from_secs(NOW - 600);

        let of_first = GrowthRules::DEFAULT.reference(before, &first).map(|(then, _)| then.at);
        let of_second = GrowthRules::DEFAULT.reference(Timestamp::from_secs(NOW), &second).map(|(then, _)| then.at);

        assert!(of_first.is_some());
        assert_eq!(of_first, of_second);
    }

    #[test]
    fn the_smaller_of_the_two_growths_is_told() {
        assert_eq!(categories(category(mb(900), mb(800)), past_category(mb(100), mb(500))), [300]);
        assert_eq!(categories(category(mb(500), mb(900)), past_category(mb(300), mb(400))), [200]);
    }

    #[test]
    fn a_category_that_was_empty_then_is_told() {
        let now = ScanPoint { categories: vec![category(mb(900), mb(950))], ..now() };

        assert_eq!(categories_of(&grew(&now, &emptied_then(), &[])), [900]);
    }

    #[test]
    fn the_threshold_itself_is_told() {
        assert_eq!(categories(category(mb(200), mb(200)), past_category(mb(100), mb(100))), [100]);
        assert_eq!(apps(app(mb(200)), past_app(mb(100))), [("Recorder".into(), 100)]);
        assert_eq!(
            folders(vec![folder("Movies", mb(200))], vec![past_folder("Movies", mb(100))]),
            [("Movies".into(), 100)]
        );
    }

    #[test]
    fn the_same_number_of_what_is_ignored_is_compared() {
        let now = PointCategory { without: Some(7), ..category(mb(900), mb(900)) };
        let then = PastCategory { without: Some(7), ..past_category(mb(100), mb(100)) };

        assert_eq!(categories(now, then), [800]);
    }

    #[test]
    fn an_apps_data_that_grew_is_told_with_its_name_now() {
        let now = PointApp { name: "Recorder 2".into(), ..app(mb(900)) };

        assert_eq!(apps(now, past_app(mb(100))), [("Recorder 2".into(), 800)]);
    }

    #[test]
    fn an_id_in_another_case_is_the_same_app() {
        let then = PastApp { id: APP.to_ascii_uppercase(), ..past_app(mb(100)) };

        assert_eq!(apps(app(mb(900)), then), [("Recorder".into(), 800)]);
    }

    #[test]
    fn a_folder_that_grew_is_told() {
        let then = vec![past_folder("Music", mb(100)), past_folder("Movies", mb(100))];

        assert_eq!(folders(vec![folder("Movies", mb(900))], then), [("Movies".into(), 800)]);
    }

    #[test]
    fn the_largest_growth_comes_first() {
        let now = [("Work", 900), ("Movies", 500), ("Games", 500)];
        let then = [("Games", 100), ("Movies", 100), ("Work", 700)];

        let told = folders(
            now.map(|(name, size)| folder(name, mb(size))).to_vec(),
            then.map(|(name, size)| past_folder(name, mb(size))).to_vec(),
        );

        assert_eq!(told, [("Games".into(), 400), ("Movies".into(), 400), ("Work".into(), 200)]);
    }

    #[test]
    fn an_entry_in_every_scan_between_is_compared_with_the_reference() {
        let module = ModuleId::new("demo").unwrap();
        let now = ScanPoint {
            categories: vec![category(mb(900), mb(900))],
            empty: vec![PointEmpty { id: CategoryId::new(module, "demo.logs").unwrap(), revision: 1 }],
            apps: vec![app(mb(900))],
            folders: vec![folder("Movies", mb(900))],
            ..now()
        };
        let then = PastPoint {
            categories: vec![past_category(mb(100), mb(100))],
            apps: vec![past_app(mb(100))],
            folders: vec![past_folder("Movies", mb(100))],
            ..then()
        };
        // Their sizes play no part: not known in full, or larger than now.
        let listed = PastPoint {
            categories: vec![past_category(partial(5_000), partial(5_000))],
            apps: vec![past_app(partial(5_000))],
            folders: vec![past_folder("Movies", partial(5_000))],
            ..past(2 * HOUR)
        };
        let emptied = PastPoint {
            categories: Vec::new(),
            empty: vec![PastEmpty { id: CACHES.into(), revision: 1 }],
            at: Timestamp::from_secs(NOW - HOUR),
            ..listed.clone()
        };

        let grew = grew(&now, &then, &[listed, emptied]);

        assert_eq!(grew.since, then.at);
        assert_eq!(categories_of(&grew), [800]);
        assert_eq!((grew.apps.len(), grew.folders.len()), (1, 1));
        assert_eq!((grew.apps[0].by, grew.folders[0].by), (mb(800).bytes, mb(800).bytes));
    }

    #[test]
    fn an_app_not_installed_in_a_scan_between_keeps_its_history() {
        let now = ScanPoint { apps: vec![app(mb(900))], ..now() };
        let then = PastPoint { apps: vec![past_app(mb(100))], ..then() };
        let removed = PastApp { installed: false, data: Some(mb(0)), names: None, ..past_app(mb(0)) };
        let between = PastPoint { apps: vec![removed], ..past(HOUR) };

        assert_eq!(grew(&now, &then, &[between]).apps.len(), 1);
    }

    #[test]
    fn another_revision_in_a_scan_between_keeps_the_history() {
        let now = ScanPoint { categories: vec![category(mb(900), mb(900))], ..now() };
        let then = PastPoint { categories: vec![past_category(mb(100), mb(100))], ..then() };
        let other = PastCategory { revision: 2, ..past_category(mb(100), mb(100)) };
        let between = PastPoint { categories: vec![other], ..past(HOUR) };

        assert_eq!(categories_of(&grew(&now, &then, &[between])), [800]);
    }

    #[test]
    fn another_version_is_named() {
        let now = ScanPoint { macos: Some(SystemVersion { major: 27, minor: 2 }), ..now() };
        let then = PastPoint { macos: Some(SystemVersion { major: 27, minor: 1 }), ..then() };

        assert_eq!(grew(&now, &then, &[]).macos, now.macos);
    }

    #[test]
    fn the_default_rules_are_those_of_the_design() {
        let rules = GrowthRules::DEFAULT;

        assert_eq!((rules.min.bytes(), rules.listed), (100_000_000, 5));
        assert_eq!((rules.youngest, rules.oldest), (72_000, 63_072_000));
    }
}
