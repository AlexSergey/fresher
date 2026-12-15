//! History end to end (plan 010): the engine with the real scanner on the growth flows' home, the real `points.jsonl`
//! and points written by hand, dated 30 and 8 days before the test's clock, their entries copied from a first real
//! scan. The timeline lists every scan of the file, and two scans compare only what may be compared.

#[cfg(test)]
#[expect(dead_code, reason = "the history flows write no golden file")]
mod support;

#[cfg(test)]
#[path = "growth_home/mod.rs"]
#[expect(dead_code, reason = "the growth flows' home is shared; the history flows use its engine and scans only")]
mod growth_home;

#[cfg(test)]
mod history {
    use std::fs;

    use fresher_core::Timestamp;
    use fresher_core::history::{ScanComparison, ScanPair};
    use fresher_testing::FIXTURE_NOW;
    use serde_json::Value;

    use crate::growth_home::{DAY, Home};

    /// Rewrites the history by hand: its one point, the first scan's, as one point per age in `ages` (days before the
    /// clock, oldest first), each line as `edit` leaves it. Gives their dates.
    pub(super) fn rewritten(home: &Home, ages: &[u64], edit: impl Fn(&mut Value)) -> Vec<u64> {
        let text = fs::read_to_string(home.history()).unwrap();
        let (header, line) = text.trim_end().split_once('\n').unwrap();
        let point: Value = serde_json::from_str(line).unwrap();
        let mut lines = vec![header.to_owned()];
        let dates: Vec<u64> = ages.iter().map(|age| FIXTURE_NOW - age * DAY).collect();
        for at in &dates {
            let mut copy = point.clone();
            copy["at"] = (*at).into();
            edit(&mut copy);
            lines.push(copy.to_string());
        }
        fs::write(home.history(), lines.join("\n") + "\n").unwrap();
        dates
    }

    /// The comparison of the scans of `from` and `to`, which both must be kept.
    pub(super) fn compared(home: &Home, from: u64, to: u64) -> ScanComparison {
        let pair = ScanPair { from: Timestamp::from_secs(from), to: Timestamp::from_secs(to) };
        home.flow.engine.compare_scans(pair).unwrap()
    }

    /// The apps and folders of `comparison`, by kind and name.
    pub(super) fn places(comparison: &ScanComparison) -> Vec<(String, String)> {
        let kind = |value| serde_json::to_value(value).unwrap().as_str().unwrap().to_owned();
        comparison.places.iter().map(|place| (kind(place.kind), place.name.clone())).collect()
    }
}

#[cfg(test)]
mod negative {
    use fresher_core::Timestamp;
    use fresher_core::history::HistoryProblem;

    use super::history::{compared, places, rewritten};
    use crate::growth_home::{Home, KEEP};

    /// Every difference between the scans of an unchanged home would be a false change.
    #[test]
    fn two_scans_of_an_unchanged_home_compare_to_nothing() {
        let home = Home::on_a_disk();
        let first = home.scanned();
        let dates = rewritten(&home, &[30, 8], |_| {});

        let now = home.scanned();

        assert_eq!(now, first);
        for from in dates {
            let comparison = compared(&home, from, now.at.secs());
            assert_eq!((comparison.places.len(), comparison.categories.len()), (0, 0), "{comparison:?}");
            assert_eq!(comparison.disk.map(|disk| disk.moved), Some(None), "{comparison:?}");
            assert_eq!((comparison.cleaned.bytes(), comparison.notes.len()), (0, 0), "{comparison:?}");
        }
    }

    /// A file that cannot be read, or one of a newer version, is a problem; one that is not a points file holds no
    /// scan, as the next scan moves it aside. None of them lists a scan or compares any.
    #[test]
    fn a_points_file_unreadable_or_newer_is_a_problem_and_a_broken_one_is_no_history() {
        const NEWER: &str = "{\"format\":\"scan-points\",\"version\":2}\n{\"at\":1}\n";
        let pair = || fresher_core::history::ScanPair { from: Timestamp::from_secs(1), to: Timestamp::from_secs(2) };
        let cases = [
            (None, Some(HistoryProblem::Unreadable)),
            (Some(NEWER), Some(HistoryProblem::Newer)),
            (Some("not a points file\n"), None),
        ];
        for (text, problem) in cases {
            let home = Home::on_a_disk();
            // A folder in the file's place cannot be read.
            match text {
                Some(text) => std::fs::write(home.history(), text).unwrap(),
                None => std::fs::create_dir(home.history()).unwrap(),
            }

            let history = home.flow.engine.history();

            assert_eq!(history.problem, problem);
            assert!(
                history.scans.is_empty() && history.used.is_empty() && history.categories.is_empty(),
                "{problem:?}"
            );
            assert_eq!((history.pair, history.capacity), (None, None), "{problem:?}");
            assert_eq!(home.flow.engine.compare_scans(pair()), None, "{problem:?}");
        }
    }

    #[test]
    fn a_folder_ignored_now_is_not_in_the_comparison() {
        let home = Home::on_a_disk();
        home.scanned();
        let from = rewritten(&home, &[30, 8], |_| {})[0];
        home.add_large("home/Recordings/new.bin");
        let now = home.scanned();
        let recordings = ("folder".to_owned(), "Recordings".to_owned());
        assert!(places(&compared(&home, from, now.at.secs())).contains(&recordings));

        home.ignore_paths(&[KEEP, "home/Library/Application Support/com.example.Editor/old", "home/Recordings"]);

        let comparison = compared(&home, from, now.at.secs());
        assert!(!places(&comparison).contains(&recordings), "{comparison:?}");
    }
}

#[cfg(test)]
mod positive {
    use fresher_core::growth::Direction;
    use fresher_core::history::Link;

    use super::history::{compared, places, rewritten};
    use crate::growth_home::{DAY, Home, LARGE};

    /// The files of the fixture are small: what each moved by is the new file and nothing else.
    #[test]
    fn a_large_file_added_between_two_scans_is_in_their_comparison() {
        let home = Home::on_a_disk();
        home.scanned();
        let from = rewritten(&home, &[30, 8], |_| {})[0];
        for path in ["home/Recordings/new.bin", "home/Library/Caches/com.example.Editor/new.db"] {
            home.add_large(path);
        }

        let now = home.scanned();

        let comparison = compared(&home, from, now.at.secs());
        let mut listed = places(&comparison);
        listed.sort();
        assert_eq!(listed, [("app".to_owned(), "Editor".to_owned()), ("folder".to_owned(), "Recordings".to_owned())]);
        let categories: Vec<_> = comparison.categories.iter().map(|line| line.category.as_str()).collect();
        assert_eq!(categories, ["app-caches.library-caches"]);
        let large = LARGE as u64;
        let moves =
            comparison.places.iter().map(|place| place.moved).chain(comparison.categories.iter().map(|c| c.moved));
        for moved in moves {
            assert_eq!(moved.direction, Direction::Grew, "{comparison:?}");
            assert!((large..large + 65_536).contains(&moved.by.bytes()), "{comparison:?}");
        }
        let disk = comparison.disk.unwrap();
        assert_eq!((disk.to, disk.moved), (disk.from, None), "the fake disk does not move");
        assert!(comparison.notes.is_empty(), "{comparison:?}");
    }

    #[test]
    fn every_scan_of_the_file_is_on_the_timeline_oldest_first() {
        let home = Home::on_a_disk();
        home.scanned();
        let mut dates = rewritten(&home, &[30, 8], |_| {});
        home.add_large("home/Library/Caches/com.example.Editor/new.db");

        dates.push(home.scanned().at.secs());

        let history = home.flow.engine.history();
        assert_eq!(history.problem, None);
        let scans: Vec<u64> = history.scans.iter().map(|scan| scan.at.secs()).collect();
        assert_eq!(scans, dates);
        let links: Vec<Link> = history.used.iter().map(|value| value.link).collect();
        assert_eq!(links, [Link::None, Link::Gap, Link::Joined], "22 days, then 8");
        assert!(history.used.iter().all(|value| value.bytes.is_some()), "{history:?}");
        let pair = history.pair.unwrap();
        assert_eq!((pair.from.secs(), pair.to.secs()), (dates[1], dates[2]));
        let caches = history.categories.iter().find(|tile| tile.category.as_str() == "app-caches.library-caches");
        let change = caches.and_then(|tile| tile.change).unwrap();
        assert_eq!((change.direction, change.since.secs()), (Direction::Grew, dates[0]));
        assert_eq!(dates[1] - dates[0], 22 * DAY);
    }

    /// A line of 0.4.0: no macOS version, no empty category, no whole, no data folders, no trace of what was ignored.
    #[test]
    fn a_point_of_the_older_form_gives_the_used_space_only() {
        let home = Home::on_a_disk();
        home.scanned();
        let then = rewritten(&home, &[8], |point| {
            point["app"] = "0.4.0".into();
            let fields = point.as_object_mut().unwrap();
            fields.remove("macos");
            fields.remove("empty");
            for (list, newer) in [
                ("categories", ["whole", "without"].as_slice()),
                ("apps", ["data", "without", "names"].as_slice()),
                ("folders", ["without"].as_slice()),
            ] {
                for entry in point[list].as_array_mut().unwrap() {
                    entry.as_object_mut().unwrap().retain(|field, _| !newer.contains(&field.as_str()));
                }
            }
        })[0];

        let now = home.scanned();

        let history = home.flow.engine.history();
        let used: Vec<_> = history.used.iter().map(|value| (value.bytes.is_some(), value.link)).collect();
        assert_eq!(used, [(true, Link::None), (true, Link::Joined)]);
        assert!(history.categories.is_empty(), "no category is known at the older scan: {history:?}");
        let comparison = compared(&home, then, now.at.secs());
        assert_eq!(comparison.notes, [fresher_core::history::ComparisonNote::OlderScan]);
        assert!(comparison.categories.is_empty() && comparison.disk.is_some(), "{comparison:?}");
    }
}
