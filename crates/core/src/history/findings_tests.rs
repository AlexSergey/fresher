//! Tests of the findings over points built from a few numbers: the runs that keep growing, what came back after a
//! cleanup, and the order.

use super::{PastCleanup, findings};
use crate::growth::test_points::*;
use crate::history::test_scans::*;
use crate::history::{Finding, FindingSubject, HistoryRules, Pattern};
use crate::{ByteSize, PastApp, PastCategory, PastEmpty, PastPoint, Timestamp};

const DOCUMENTS: &str = "Documents";

/// The findings with the rules of the app, every category of [`IDS`] and every folder shown.
fn found(past: &[PastPoint], cleanups: &[PastCleanup]) -> Vec<Finding> {
    findings(past, cleanups, &RULES, shown, |_| true)
}

fn at(ago: u64) -> Timestamp {
    Timestamp::from_secs(NOW - ago)
}

/// A point per `(seconds ago, MB)`, each holding the folder Documents of that size.
fn documents(sizes: &[(u64, u64)]) -> Vec<PastPoint> {
    sizes.iter().map(|&(ago, size)| folder_at(ago, DOCUMENTS, mb(size))).collect()
}

/// A point per `(seconds ago, MB)`, each listing `demo.caches` of that size.
fn caches(sizes: &[(u64, u64)]) -> Vec<PastPoint> {
    sizes.iter().map(|&(ago, size)| listing(ago, vec![whole(CACHES, mb(size))])).collect()
}

/// A cleanup begun `ago` seconds before `NOW` that removed each `(category, MB)`.
fn cleanup(ago: u64, categories: &[(&str, u64)]) -> PastCleanup {
    PastCleanup {
        at: at(ago),
        categories: categories.iter().map(|&(id, size)| (id.to_owned(), ByteSize::new(size * MB))).collect(),
        put_back: Vec::new(),
    }
}

/// `demo.caches` of 900 MB eight days ago, 200 MB after a cleanup, then 400, 300 and 600 MB now: grown by 400 MB
/// since the scan after the cleanup, never three scans in a row.
fn regrown() -> Vec<PastPoint> {
    caches(&[(8 * DAY, 900), (6 * DAY, 200), (4 * DAY, 400), (2 * DAY, 300), (0, 600)])
}

/// The cleanup of 700 MB of `demo.caches` seven days ago, between the first two scans of [`regrown`].
fn cleaned() -> PastCleanup {
    cleanup(7 * DAY, &[(CACHES, 700)])
}

fn category(id: &str) -> FindingSubject {
    let shown = shown(id).unwrap();
    FindingSubject::Category { category: shown.id, icon: shown.icon, danger: shown.danger }
}

fn in_folder(name: &str) -> FindingSubject {
    FindingSubject::Folder { name: name.into() }
}

/// A finding grown by `by` MB since `since` seconds before `NOW`, over `scans` scans, `per_day` bytes a day.
fn finding(subject: FindingSubject, pattern: Pattern, by: u64, since: u64, scans: u32, per_day: u64) -> Finding {
    Finding { subject, pattern, by: ByteSize::new(by * MB), since: at(since), scans, per_day: ByteSize::new(per_day) }
}

/// Each finding's subject key and growth in MB, in their order.
fn keys(findings: &[Finding]) -> Vec<(String, u64)> {
    findings
        .iter()
        .map(|finding| {
            let key = match &finding.subject {
                FindingSubject::Category { category, .. } => format!("category {}", category.as_str()),
                FindingSubject::App { name } => format!("app {name}"),
                FindingSubject::Folder { name } => format!("folder {name}"),
            };
            (key, finding.by.bytes() / MB)
        })
        .collect()
}

mod negative {
    use super::*;

    #[test]
    fn no_scan_or_one_scan_finds_nothing() {
        assert_eq!(found(&[], &[cleaned()]), []);
        assert_eq!(found(&caches(&[(0, 900)]), &[cleaned()]), []);
        assert_eq!(found(&documents(&[(0, 900)]), &[]), []);
    }

    #[test]
    fn two_growing_scans_are_not_a_trend() {
        assert_eq!(found(&documents(&[(10 * DAY, 100), (0, 900)]), &[]), []);
    }

    #[test]
    fn a_step_that_stayed_the_same_ends_the_run() {
        let past = documents(&[(6 * DAY, 100), (4 * DAY, 300), (2 * DAY, 300), (0, 500)]);

        assert_eq!(found(&past, &[]), []);
    }

    #[test]
    fn a_step_that_shrank_ends_the_run() {
        let past = documents(&[(6 * DAY, 100), (4 * DAY, 400), (2 * DAY, 300), (0, 500)]);

        assert_eq!(found(&past, &[]), []);
    }

    #[test]
    fn a_run_over_less_than_three_days_is_not_told() {
        let past = documents(&[(3 * DAY - 1, 100), (DAY, 300), (0, 500)]);

        assert_eq!(found(&past, &[]), []);
    }

    #[test]
    fn a_run_that_grew_under_the_least_is_not_told() {
        let mut past = documents(&[(4 * DAY, 100), (2 * DAY, 150), (0, 0)]);
        past[2].folders[0].size.bytes = ByteSize::new(100 * MB + 99_999_999);

        assert_eq!(found(&past, &[]), []);
    }

    #[test]
    fn a_run_that_does_not_reach_the_newest_scan_is_not_told() {
        let shrank = documents(&[(8 * DAY, 100), (6 * DAY, 300), (4 * DAY, 500), (2 * DAY, 700), (0, 600)]);
        let unknown = [
            documents(&[(8 * DAY, 100), (6 * DAY, 300), (4 * DAY, 500), (2 * DAY, 700)]),
            vec![folder_at(0, "Music", mb(10))],
        ]
        .concat();

        assert_eq!(found(&shrank, &[]), []);
        assert_eq!(found(&unknown, &[]), []);
    }

    #[test]
    fn a_partial_value_ends_the_run() {
        let mut middle = documents(&[(6 * DAY, 100), (4 * DAY, 300), (2 * DAY, 500), (0, 700)]);
        middle[1].folders[0].size = partial(300);
        let mut newest = documents(&[(6 * DAY, 100), (4 * DAY, 300), (2 * DAY, 500), (0, 700)]);
        newest[3].folders[0].size = partial(700);

        assert_eq!(found(&middle, &[]), []);
        assert_eq!(found(&newest, &[]), []);
    }

    #[test]
    fn a_category_of_another_revision_ends_the_run() {
        let mut past = caches(&[(6 * DAY, 100), (4 * DAY, 300), (2 * DAY, 500), (0, 700)]);
        past[2].categories[0].revision = 2;
        past[3].categories[0].revision = 2;

        assert_eq!(found(&past, &[]), []);
    }

    #[test]
    fn another_number_of_what_is_ignored_ends_the_run() {
        let mut folders = documents(&[(6 * DAY, 100), (4 * DAY, 300), (2 * DAY, 500), (0, 700)]);
        let mut categories = caches(&[(6 * DAY, 100), (4 * DAY, 300), (2 * DAY, 500), (0, 700)]);
        for point in 2..4 {
            folders[point].folders[0].without = Some(1);
            categories[point].categories[0].without = Some(1);
        }

        assert_eq!(found(&folders, &[]), []);
        assert_eq!(found(&categories, &[]), []);
    }

    #[test]
    fn a_scan_dated_before_the_one_before_ends_the_run() {
        let earlier = documents(&[(6 * DAY, 100), (4 * DAY, 200), (5 * DAY, 300), (0, 500)]);
        let same = documents(&[(6 * DAY, 100), (4 * DAY, 200), (4 * DAY, 300), (0, 500)]);

        assert_eq!(found(&earlier, &[]), []);
        assert_eq!(found(&same, &[]), []);
    }

    #[test]
    fn an_older_point_ends_a_category_run() {
        let older = PastPoint {
            categories: vec![PastCategory { whole: None, ..whole("demo.a", mb(100)) }],
            empty: vec![PastEmpty { id: CACHES.into(), revision: 1 }],
            ..past(4 * DAY)
        };
        assert!(older.is_older_form());
        let mut past = caches(&[(6 * DAY, 100), (4 * DAY, 0), (2 * DAY, 300), (0, 500)]);
        past[1] = older;

        assert_eq!(found(&past, &[]), []);
        assert_eq!(found(&past, &[cleanup(5 * DAY, &[(CACHES, 700)])]), []);
    }

    #[test]
    fn an_app_not_installed_in_both_ends_the_run() {
        let mut past: Vec<PastPoint> = [(6 * DAY, 100), (4 * DAY, 300), (2 * DAY, 500), (0, 700)]
            .iter()
            .map(|&(ago, size)| app_at(ago, mb(size)))
            .collect();
        past[1].apps[0].installed = false;

        assert_eq!(found(&past, &[]), []);
    }

    #[test]
    fn a_category_not_shown_now_is_never_found() {
        let past: Vec<PastPoint> = [(8 * DAY, 900), (6 * DAY, 100), (4 * DAY, 300), (2 * DAY, 500), (0, 700)]
            .iter()
            .map(|&(ago, size)| listing(ago, vec![whole("demo.hidden", mb(size))]))
            .collect();

        assert_eq!(found(&past, &[cleanup(7 * DAY, &[("demo.hidden", 800)])]), []);
    }

    #[test]
    fn a_folder_hidden_now_or_named_library_is_never_found() {
        let sizes = [(4 * DAY, 100), (2 * DAY, 300), (0, 500)];
        let past: Vec<PastPoint> = sizes
            .iter()
            .map(|&(ago, size)| PastPoint {
                folders: ["Library", "Applications", ".hidden", DOCUMENTS]
                    .iter()
                    .map(|name| past_folder(name, mb(size)))
                    .collect(),
                ..past(ago)
            })
            .collect();

        assert_eq!(findings(&past, &[], &RULES, shown, |name| name != DOCUMENTS), []);
    }

    #[test]
    fn nothing_came_back_without_a_cleanup_of_the_category() {
        assert_eq!(found(&regrown(), &[]), []);
        assert_eq!(found(&regrown(), &[cleanup(7 * DAY, &[("demo.a", 700)])]), []);
    }

    #[test]
    fn a_cleanup_under_the_least_finds_nothing_came_back() {
        let mut cleanup = cleanup(7 * DAY, &[]);
        cleanup.categories.push((CACHES.into(), ByteSize::new(99_999_999)));

        assert_eq!(found(&regrown(), &[cleanup]), []);
    }

    #[test]
    fn a_cleanup_after_the_newest_scan_finds_nothing_came_back() {
        let after = PastCleanup { at: Timestamp::from_secs(NOW + HOUR), ..cleanup(0, &[(CACHES, 700)]) };

        assert_eq!(found(&regrown(), &[cleaned(), after]), []);
        assert_eq!(found(&regrown(), &[cleaned(), cleanup(0, &[(CACHES, 700)])]), []);
    }

    #[test]
    fn a_cleanup_put_back_after_the_scan_before_the_base_did_not_come_back() {
        let put_back = |ago| PastCleanup { put_back: vec![(CACHES.into(), at(ago))], ..cleaned() };
        let older = PastCleanup { put_back: vec![(CACHES.into(), at(DAY))], ..cleanup(9 * DAY, &[]) };

        assert_eq!(found(&regrown(), &[put_back(DAY)]), []);
        assert_eq!(found(&regrown(), &[put_back(7 * DAY - HOUR)]), []);
        assert_eq!(found(&regrown(), &[older, cleaned()]), []);
    }

    #[test]
    fn a_cleanup_before_the_oldest_scan_kept_finds_nothing_came_back() {
        let cleanups = [cleanup(9 * DAY, &[(CACHES, 300)]), cleanup(7 * DAY, &[(CACHES, 700)])];

        assert_eq!(found(&regrown()[1..], &cleanups), []);
    }

    #[test]
    fn a_cleanup_with_one_scan_after_it_finds_nothing_came_back() {
        assert_eq!(found(&regrown(), &[cleaned(), cleanup(DAY, &[(CACHES, 700)])]), []);
    }

    #[test]
    fn a_category_that_did_not_grow_since_the_scan_after_the_cleanup_did_not_come_back() {
        let under = caches(&[(8 * DAY, 900), (6 * DAY, 200), (4 * DAY, 600), (0, 250)]);
        let shrank = caches(&[(8 * DAY, 900), (6 * DAY, 200), (4 * DAY, 600), (0, 150)]);

        assert_eq!(found(&under, &[cleaned()]), []);
        assert_eq!(found(&shrank, &[cleaned()]), []);
    }

    #[test]
    fn a_category_missing_from_a_scan_after_the_cleanup_did_not_come_back() {
        let mut points = regrown();
        points[2] = past(4 * DAY);

        assert_eq!(found(&points, &[cleaned()]), []);
    }

    #[test]
    fn a_scan_after_the_cleanup_dated_before_the_one_before_did_not_come_back() {
        let points = caches(&[(8 * DAY, 900), (6 * DAY, 200), (6 * DAY + HOUR, 400), (2 * DAY, 300), (0, 600)]);

        assert_eq!(found(&points, &[cleaned()]), []);
    }

    #[test]
    fn came_back_over_less_than_three_days_is_not_told() {
        let past = caches(&[(4 * DAY, 900), (3 * DAY - 1, 200), (DAY, 400), (0, 600)]);

        assert_eq!(found(&past, &[cleanup(3 * DAY + HOUR, &[(CACHES, 700)])]), []);
    }

    #[test]
    fn an_app_with_another_number_of_data_folders_ends_the_run() {
        let points: Vec<PastPoint> = [(6 * DAY, 100, 5), (4 * DAY, 300, 5), (2 * DAY, 500, 6), (0, 700, 6)]
            .iter()
            .map(|&(ago, size, names)| PastPoint {
                apps: vec![PastApp { names: Some(names), ..past_app(mb(size)) }],
                ..past(ago)
            })
            .collect();

        assert_eq!(found(&points, &[]), []);
    }
}

mod positive {
    use super::*;

    #[test]
    fn a_folder_that_grew_at_each_of_three_scans_keeps_growing() {
        let past = documents(&[(4 * DAY, 100), (2 * DAY, 300), (0, 500)]);

        assert_eq!(
            found(&past, &[]),
            [finding(in_folder(DOCUMENTS), Pattern::KeepsGrowing, 400, 4 * DAY, 3, 100 * MB)]
        );
    }

    #[test]
    fn the_run_is_the_newest_one_and_counts_its_scans() {
        let past = documents(&[
            (14 * DAY, 100),
            (12 * DAY, 300),
            (10 * DAY, 500),
            (8 * DAY, 400),
            (6 * DAY, 500),
            (4 * DAY, 600),
            (2 * DAY, 700),
            (0, 800),
        ]);

        assert_eq!(found(&past, &[]), [finding(in_folder(DOCUMENTS), Pattern::KeepsGrowing, 400, 8 * DAY, 5, 50 * MB)]);
    }

    #[test]
    fn an_apps_data_that_grew_at_each_scan_keeps_growing_with_its_newest_name() {
        let mut past: Vec<PastPoint> =
            [(4 * DAY, 100), (2 * DAY, 300), (0, 500)].iter().map(|&(ago, size)| app_at(ago, mb(size))).collect();
        past[2].apps[0].name = "Recorder Pro".into();
        past[2].apps[0].id = APP.to_uppercase();

        assert_eq!(
            found(&past, &[]),
            [finding(
                FindingSubject::App { name: "Recorder Pro".into() },
                Pattern::KeepsGrowing,
                400,
                4 * DAY,
                3,
                100 * MB
            )]
        );
    }

    #[test]
    fn a_category_empty_then_growing_keeps_growing() {
        let mut points = caches(&[(4 * DAY, 0), (2 * DAY, 300), (0, 500)]);
        points[0] = PastPoint { empty: vec![PastEmpty { id: CACHES.into(), revision: 1 }], ..past(4 * DAY) };

        assert_eq!(found(&points, &[]), [finding(category(CACHES), Pattern::KeepsGrowing, 500, 4 * DAY, 3, 125 * MB)]);
    }

    #[test]
    fn a_gap_of_weeks_does_not_end_a_run() {
        let past = documents(&[(60 * DAY, 100), (30 * DAY, 300), (0, 500)]);

        assert_eq!(
            found(&past, &[]),
            [finding(in_folder(DOCUMENTS), Pattern::KeepsGrowing, 400, 60 * DAY, 3, 6_666_666)]
        );
    }

    #[test]
    fn a_macos_update_does_not_end_a_run() {
        let mut past = caches(&[(4 * DAY, 100), (2 * DAY, 300), (0, 500)]);
        past[0].macos = Some(version(26, 4));
        past[1].macos = Some(version(27, 0));
        past[2].macos = Some(version(27, 2));

        assert_eq!(found(&past, &[]), [finding(category(CACHES), Pattern::KeepsGrowing, 400, 4 * DAY, 3, 100 * MB)]);
    }

    #[test]
    fn an_older_point_does_not_end_a_folder_run() {
        let mut past = documents(&[(4 * DAY, 100), (2 * DAY, 300), (0, 500)]);
        past[0].categories = vec![PastCategory { whole: None, ..whole("demo.a", mb(100)) }];
        assert!(past[0].is_older_form());

        assert_eq!(
            found(&past, &[]),
            [finding(in_folder(DOCUMENTS), Pattern::KeepsGrowing, 400, 4 * DAY, 3, 100 * MB)]
        );
    }

    #[test]
    fn the_rate_is_the_growth_over_the_days_of_the_measure() {
        let past = documents(&[(3 * DAY, 100), (DAY, 600), (0, 1_100)]);

        assert_eq!(
            found(&past, &[]),
            [finding(in_folder(DOCUMENTS), Pattern::KeepsGrowing, 1_000, 3 * DAY, 3, 333_333_333)]
        );
    }

    #[test]
    fn a_category_grown_again_after_a_cleanup_came_back_with_what_was_cleaned_and_when() {
        let came_back = Pattern::CameBack { cleaned: ByteSize::new(700 * MB), cleaned_at: at(7 * DAY) };

        assert_eq!(
            found(&regrown(), &[cleaned()]),
            [finding(category(CACHES), came_back, 400, 6 * DAY, 4, 66_666_666)]
        );
    }

    #[test]
    fn the_cleanups_between_the_scan_before_and_the_base_are_summed() {
        let cleanups = [
            cleanup(9 * DAY, &[(CACHES, 300)]),
            cleanup(7 * DAY + HOUR, &[(CACHES, 400), ("demo.a", 50)]),
            cleanup(7 * DAY, &[(CACHES, 300)]),
            cleanup(6 * DAY + HOUR, &[("demo.a", 50)]),
        ];
        let between = Pattern::CameBack { cleaned: ByteSize::new(700 * MB), cleaned_at: at(7 * DAY) };

        assert_eq!(found(&regrown(), &cleanups), [finding(category(CACHES), between, 400, 6 * DAY, 4, 66_666_666)]);
    }

    #[test]
    fn a_put_back_before_the_scan_before_the_base_or_of_another_category_still_came_back() {
        let came_back = Pattern::CameBack { cleaned: ByteSize::new(700 * MB), cleaned_at: at(7 * DAY) };
        let before = PastCleanup { put_back: vec![(CACHES.into(), at(9 * DAY))], ..cleanup(10 * DAY, &[]) };
        let other = PastCleanup { put_back: vec![("demo.a".into(), at(DAY))], ..cleaned() };

        let expected = [finding(category(CACHES), came_back, 400, 6 * DAY, 4, 66_666_666)];
        assert_eq!(found(&regrown(), &[before, cleaned()]), expected);
        assert_eq!(found(&regrown(), &[other]), expected);
    }

    #[test]
    fn came_back_wins_over_keeps_growing_for_one_category() {
        let past = caches(&[(8 * DAY, 900), (6 * DAY, 200), (4 * DAY, 400), (2 * DAY, 600), (0, 800)]);
        let came_back = Pattern::CameBack { cleaned: ByteSize::new(700 * MB), cleaned_at: at(7 * DAY) };

        assert_eq!(found(&past, &[cleaned()]), [finding(category(CACHES), came_back, 600, 6 * DAY, 4, 100 * MB)]);
    }

    #[test]
    fn the_largest_growth_comes_first_and_at_most_six_are_told() {
        let grown = [("demo.a", 800), ("demo.b", 500), ("demo.c", 400), ("demo.d", 300)];
        let folders = [("Music", 700), ("Alpha", 500), ("demo.c", 400), ("Zed", 200)];
        let past: Vec<PastPoint> = [(4 * DAY, 0), (2 * DAY, 1), (0, 2)]
            .iter()
            .map(|&(ago, step)| PastPoint {
                categories: grown.iter().map(|&(id, by)| whole(id, mb(100 + by * step / 2))).collect(),
                folders: folders.iter().map(|&(name, by)| past_folder(name, mb(100 + by * step / 2))).collect(),
                apps: vec![past_app(mb(100 + 600 * step / 2))],
                ..past(ago)
            })
            .collect();

        assert_eq!(
            keys(&found(&past, &[])),
            [
                ("category demo.a".into(), 800),
                ("folder Music".into(), 700),
                ("app Recorder".into(), 600),
                ("folder Alpha".into(), 500),
                ("category demo.b".into(), 500),
                ("category demo.c".into(), 400),
            ]
        );
        assert_eq!(
            keys(&findings(&past, &[], &HistoryRules { findings: 9, ..RULES }, shown, |_| true))[6..],
            [("folder demo.c".into(), 400), ("category demo.d".into(), 300), ("folder Zed".into(), 200),]
        );
    }

    #[test]
    fn exactly_the_least_and_exactly_three_days_are_told() {
        let mut past = caches(&[(5 * DAY, 900), (3 * DAY, 200), (DAY, 150), (0, 300)]);
        for (point, size) in past.iter_mut().zip([200, 100, 150, 200]) {
            point.folders = vec![past_folder(DOCUMENTS, mb(size))];
        }
        let came_back = Pattern::CameBack { cleaned: ByteSize::new(100 * MB), cleaned_at: at(4 * DAY) };

        assert_eq!(
            found(&past, &[cleanup(4 * DAY, &[(CACHES, 100)])]),
            [
                finding(in_folder(DOCUMENTS), Pattern::KeepsGrowing, 100, 3 * DAY, 3, 33_333_333),
                finding(category(CACHES), came_back, 100, 3 * DAY, 3, 33_333_333),
            ]
        );
    }
}
