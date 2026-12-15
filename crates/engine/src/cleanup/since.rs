//! What the user cleaned since a moment, summed from the cleanup journal.

use std::collections::BTreeMap;

use fresher_core::history::PastCleanup;
use fresher_core::{ByteSize, JournalItem, PutBackOutcome, RecordedCleanup, Timestamp};

use crate::engine::CleanupPorts;
use crate::settings::Ignored;

/// What the user cleaned: in all, and by category id.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct CleanedSums {
    pub(crate) total: ByteSize,
    pub(crate) categories: BTreeMap<String, ByteSize>,
}

impl CleanedSums {
    /// Takes the categories `ignored` hides out of the sums. What only an ignored path hides leaves them when the
    /// journal is read again.
    pub(crate) fn leave_out(&mut self, ignored: &Ignored) {
        let hidden = self.categories.extract_if(.., |category, _| ignored.hides_category_id(category));
        let out = hidden.fold(0_u64, |sum, (_, size)| sum.saturating_add(size.bytes()));
        self.total = ByteSize::new(self.total.bytes().saturating_sub(out));
    }
}

/// The items cleaned from `since` to `now`, less what `ignored` hides. A journal that cannot be read gives nothing
/// (logged without a path).
pub(crate) fn cleaned_since(ports: &CleanupPorts, since: Timestamp, now: Timestamp, ignored: &Ignored) -> CleanedSums {
    let cleanups = match ports.journal.since(since) {
        Ok(cleanups) => cleanups,
        Err(error) => {
            tracing::warn!(%error, "the cleanups since the last scan could not be read");
            return CleanedSums::default();
        }
    };
    let mut sums = CleanedSums::default();
    for cleanup in cleanups.iter().filter(|cleanup| cleanup.begin.at <= now) {
        for item in cleaned_items(cleanup, ignored) {
            let size = item.sizes.allocated;
            sums.total = ByteSize::new(sums.total.bytes().saturating_add(size.bytes()));
            let sum = sums.categories.entry(item.category.clone()).or_default();
            *sum = ByteSize::new(sum.bytes().saturating_add(size.bytes()));
        }
    }
    sums
}

/// Each cleanup of the journal, oldest first, with what it removed of each category if begun at or after `since`: the
/// items that went and were not put back, less what `ignored` hides now; and when an item of each category was last
/// put back, a part of it included, hidden or not, whenever the cleanup began. A cleanup with neither is left out. The
/// journal unreadable: none, logged without a path.
pub(crate) fn cleanups_since(ports: &CleanupPorts, since: Timestamp, ignored: &Ignored) -> Vec<PastCleanup> {
    let cleanups = match ports.journal.since(Timestamp::from_secs(0)) {
        Ok(cleanups) => cleanups,
        Err(error) => {
            tracing::warn!(%error, "the cleanups for the history could not be read");
            return Vec::new();
        }
    };
    cleanups
        .iter()
        .filter_map(|cleanup| {
            let mut categories: Vec<(String, ByteSize)> = Vec::new();
            for item in cleaned_items(cleanup, ignored).filter(|_| cleanup.begin.at >= since) {
                let size = item.sizes.allocated.bytes();
                match categories.iter_mut().find(|(id, _)| *id == item.category) {
                    Some((_, sum)) => *sum = ByteSize::new(sum.bytes().saturating_add(size)),
                    None => categories.push((item.category.clone(), ByteSize::new(size))),
                }
            }
            let put_back = put_back(cleanup);
            (!categories.is_empty() || !put_back.is_empty()).then_some(PastCleanup {
                at: cleanup.begin.at,
                categories,
                put_back,
            })
        })
        .collect()
}

/// Each category of `cleanup` with the time an item of it, or a part of one, was last put back.
fn put_back(cleanup: &RecordedCleanup) -> Vec<(String, Timestamp)> {
    let mut times: Vec<(String, Timestamp)> = Vec::new();
    let records =
        cleanup.put_backs.iter().filter(|record| record.outcome == PutBackOutcome::PutBack || !record.back.is_empty());
    for record in records {
        let Some(item) = cleanup.begin.items.iter().find(|item| item.index == record.index) else { continue };
        match times.iter_mut().find(|(id, _)| *id == item.category) {
            Some((_, at)) => *at = (*at).max(record.at),
            None => times.push((item.category.clone(), record.at)),
        }
    }
    times
}

/// The items of `cleanup` that went, were not put back and are not hidden by `ignored`.
fn cleaned_items<'a>(cleanup: &'a RecordedCleanup, ignored: &'a Ignored) -> impl Iterator<Item = &'a JournalItem> {
    cleanup.begin.items.iter().filter(move |item| cleanup.cleaned(item.index) && !hidden(ignored, item))
}

/// Whether `ignored` hides `item`: its category, its module, or a path of it at or below an ignored path.
fn hidden(ignored: &Ignored, item: &JournalItem) -> bool {
    let mut paths = item.path.iter().chain(item.more.iter().map(|part| &part.path));
    ignored.hides_category_id(&item.category) || paths.any(|path| ignored.hides_path(path))
}

#[cfg(test)]
mod tests {
    use fresher_core::Timestamp;
    use fresher_testing::MemoryCleanupJournal;

    use super::{CleanedSums, cleaned_since, cleanups_since};
    use crate::settings::Ignored;
    use crate::testing::{Fixture, ScriptedWalk};

    fn sums(journal: MemoryCleanupJournal, ignored: &Ignored) -> CleanedSums {
        let engine = Fixture::new(ScriptedWalk::new()).journal(journal).engine();
        let ports = engine.shared.cleanup.as_ref().unwrap();
        cleaned_since(ports, Timestamp::from_secs(100), Timestamp::from_secs(200), ignored)
    }

    fn cleanups(journal: MemoryCleanupJournal, ignored: &Ignored) -> Vec<fresher_core::history::PastCleanup> {
        let engine = Fixture::new(ScriptedWalk::new()).journal(journal).engine();
        let ports = engine.shared.cleanup.as_ref().unwrap();
        cleanups_since(ports, Timestamp::from_secs(100), ignored)
    }

    mod negative {
        use fresher_core::{
            ByteSize, CleanupJournal, JournalItem, JournalPart, ModuleId, PutBackOutcome, PutBackRecord, Timestamp,
        };
        use fresher_testing::MemoryCleanupJournal;

        use super::{CleanedSums, cleanups, sums};
        use crate::cleanup::testing::{item, record};
        use crate::settings::Ignored;

        #[test]
        fn a_journal_that_cannot_be_read_gives_nothing() {
            assert_eq!(sums(MemoryCleanupJournal::unreadable(), &Ignored::default()), CleanedSums::default());
        }

        #[test]
        fn a_cleanup_dated_after_now_is_not_counted() {
            let journal = MemoryCleanupJournal::default();
            record(&journal, 201, vec![item(0, "demo.caches", "/home/a", 10)]);

            assert_eq!(sums(journal, &Ignored::default()), CleanedSums::default());
        }

        #[test]
        fn an_ignored_category_module_or_path_is_not_counted() {
            let journal = MemoryCleanupJournal::default();
            record(
                &journal,
                150,
                vec![
                    item(0, "demo.caches", "/home/a", 1),
                    item(1, "other.logs", "/home/b", 2),
                    item(2, "third.junk", "/home/kept/c", 4),
                    item(3, "third.junk", "/home/kept", 8),
                    item(4, "third.junk", "/home/keptnot", 16),
                ],
            );
            let ignored = Ignored {
                categories: vec!["demo.caches".into()],
                paths: vec!["/home/kept".into()],
                hidden_modules: vec![ModuleId::new("other").unwrap()],
                ..Ignored::default()
            };

            let got = sums(journal, &ignored);

            assert_eq!(got.total, ByteSize::new(16));
            assert_eq!(got.categories.keys().collect::<Vec<_>>(), ["third.junk"]);
        }

        #[test]
        fn an_item_of_several_paths_with_one_ignored_is_not_counted() {
            let journal = MemoryCleanupJournal::default();
            let more = vec![JournalPart { path: "/home/kept/layer".into(), identity: None }];
            let together = JournalItem { more, ..item(0, "demo.models", "/home/model", 10) };
            record(&journal, 150, vec![together, item(1, "demo.models", "/home/other", 5)]);
            let ignored = Ignored { paths: vec!["/home/kept".into()], ..Ignored::default() };

            assert_eq!(sums(journal, &ignored).total, ByteSize::new(5));
        }

        #[test]
        fn a_category_or_a_module_ignored_later_leaves_the_sums() {
            let journal = MemoryCleanupJournal::default();
            let of = |index, category| item(index, category, "/home/a", 1 << index);
            record(&journal, 150, vec![of(0, "demo.caches"), of(1, "demo.logs"), of(2, "other.logs")]);
            let mut got = sums(journal, &Ignored::default());

            got.leave_out(&Ignored {
                categories: vec!["demo.caches".into()],
                hidden_modules: vec![ModuleId::new("other").unwrap()],
                ..Ignored::default()
            });

            assert_eq!(got.total, ByteSize::new(2));
            assert_eq!(got.categories.keys().collect::<Vec<_>>(), ["demo.logs"]);
        }

        #[test]
        fn an_item_put_back_is_not_counted() {
            let journal = MemoryCleanupJournal::default();
            let id = record(
                &journal,
                150,
                vec![item(0, "demo.caches", "/home/a", 10), item(1, "demo.caches", "/home/b", 5)],
            );
            let at = Timestamp::from_secs(160);
            journal
                .put_back(&PutBackRecord { cleanup: id, index: 0, at, outcome: PutBackOutcome::PutBack, back: vec![] })
                .unwrap();

            assert_eq!(sums(journal, &Ignored::default()).total, ByteSize::new(5));
        }

        #[test]
        fn a_cleanup_begun_before_the_time_is_not_read() {
            let journal = MemoryCleanupJournal::default();
            record(&journal, 99, vec![item(0, "demo.caches", "/home/a", 10)]);

            assert_eq!(cleanups(journal, &Ignored::default()), vec![]);
        }

        #[test]
        fn an_item_put_back_skipped_or_failed_counts_nothing() {
            let journal = MemoryCleanupJournal::default();
            let id =
                record(&journal, 150, vec![item(0, "demo.caches", "/home/a", 10), item(1, "demo.logs", "/home/b", 5)]);
            let at = Timestamp::from_secs(160);
            journal
                .put_back(&PutBackRecord { cleanup: id, index: 0, at, outcome: PutBackOutcome::PutBack, back: vec![] })
                .unwrap();

            let got = cleanups(journal, &Ignored::default());

            assert_eq!(got.len(), 1);
            assert_eq!(got[0].categories, [("demo.logs".to_string(), ByteSize::new(5))]);
        }

        #[test]
        fn an_item_ignored_now_counts_nothing() {
            let journal = MemoryCleanupJournal::default();
            record(
                &journal,
                150,
                vec![
                    item(0, "demo.caches", "/home/a", 1),
                    item(1, "demo.logs", "/home/kept/b", 2),
                    item(2, "demo.junk", "/home/c", 4),
                ],
            );
            let ignored = Ignored {
                categories: vec!["demo.caches".into()],
                paths: vec!["/home/kept".into()],
                ..Ignored::default()
            };

            let got = cleanups(journal, &ignored);

            assert_eq!(got[0].categories, [("demo.junk".to_string(), ByteSize::new(4))]);
        }

        #[test]
        fn a_cleanup_with_nothing_left_is_not_listed() {
            let journal = MemoryCleanupJournal::default();
            record(&journal, 150, vec![item(0, "demo.caches", "/home/a", 1)]);
            record(&journal, 160, vec![item(0, "demo.logs", "/home/b", 2)]);
            let ignored = Ignored { categories: vec!["demo.caches".into()], ..Ignored::default() };

            let got = cleanups(journal, &ignored);

            assert_eq!(got.len(), 1);
            assert_eq!(got[0].at, Timestamp::from_secs(160));
        }

        #[test]
        fn an_unreadable_journal_lists_no_cleanup() {
            assert_eq!(cleanups(MemoryCleanupJournal::unreadable(), &Ignored::default()), vec![]);
        }
    }

    mod positive {
        use std::collections::BTreeMap;

        use fresher_core::{ByteSize, CleanupJournal as _, PutBackOutcome, PutBackRecord, Timestamp};
        use fresher_testing::MemoryCleanupJournal;

        use super::{cleaned_since, cleanups, cleanups_since, sums};
        use crate::cleanup::testing::{item, record};
        use crate::settings::Ignored;
        use crate::testing::{Fixture, ScriptedWalk};

        #[test]
        fn two_cleanups_add_up_by_category() {
            let journal = MemoryCleanupJournal::default();
            record(&journal, 100, vec![item(0, "demo.caches", "/home/a", 10), item(1, "demo.logs", "/home/b", 1)]);
            record(&journal, 200, vec![item(0, "demo.caches", "/home/c", 5)]);
            record(&journal, 99, vec![item(0, "demo.caches", "/home/d", 1000)]);

            let got = sums(journal, &Ignored::default());

            assert_eq!(got.total, ByteSize::new(16));
            assert_eq!(got.categories["demo.caches"], ByteSize::new(15));
            assert_eq!(got.categories["demo.logs"], ByteSize::new(1));
        }

        #[test]
        fn an_uninstall_counts_in_the_total() {
            let journal = MemoryCleanupJournal::default();
            record(&journal, 150, vec![item(0, "core.uninstall-everything", "/Applications/App.app", 700)]);

            let got = sums(journal, &Ignored::default());

            assert_eq!(got.total, ByteSize::new(700));
            assert_eq!(got.categories["core.uninstall-everything"], ByteSize::new(700));
        }

        #[test]
        fn each_cleanup_is_listed_oldest_first_with_its_time() {
            let journal = MemoryCleanupJournal::default();
            record(&journal, 100, vec![item(0, "demo.logs", "/home/b", 2)]);
            record(&journal, 120, vec![item(0, "demo.caches", "/home/a", 1)]);
            record(&journal, 300, vec![item(0, "demo.caches", "/home/c", 4)]);

            let got = cleanups(journal, &Ignored::default());

            let times: Vec<u64> = got.iter().map(|cleanup| cleanup.at.secs()).collect();
            assert_eq!(times, [100, 120, 300]);
        }

        #[test]
        fn a_cleanup_sums_each_of_its_categories_once() {
            let journal = MemoryCleanupJournal::default();
            let of = |index, category, bytes| item(index, category, "/home/a", bytes);
            record(
                &journal,
                150,
                vec![of(0, "demo.logs", 1), of(1, "demo.caches", 10), of(2, "demo.logs", 2), of(3, "demo.caches", 20)],
            );

            let got = cleanups(journal, &Ignored::default());

            let expected =
                [("demo.logs".to_string(), ByteSize::new(3)), ("demo.caches".to_string(), ByteSize::new(30))];
            assert_eq!(got[0].categories, expected);
        }

        #[test]
        fn each_category_put_back_is_listed_with_its_newest_time_ignored_or_not() {
            let journal = MemoryCleanupJournal::default();
            let of = |index, category, path| item(index, category, path, 10);
            let items =
                vec![of(0, "demo.caches", "/home/a"), of(1, "demo.caches", "/home/b"), of(2, "demo.logs", "/home/c")];
            let id = record(&journal, 150, items);
            for (index, at) in [(1, 170), (0, 160), (2, 165)] {
                let at = Timestamp::from_secs(at);
                journal
                    .put_back(&PutBackRecord { cleanup: id, index, at, outcome: PutBackOutcome::PutBack, back: vec![] })
                    .unwrap();
            }
            let ignored = Ignored { categories: vec!["demo.logs".into()], ..Ignored::default() };

            let got = cleanups(journal, &ignored);

            let expected = [
                ("demo.caches".to_string(), Timestamp::from_secs(170)),
                ("demo.logs".to_string(), Timestamp::from_secs(165)),
            ];
            assert_eq!((got.len(), got[0].categories.len()), (1, 0));
            assert_eq!(got[0].put_back, expected);
        }

        #[test]
        fn a_cleanup_begun_before_the_time_lists_only_its_put_backs() {
            let journal = MemoryCleanupJournal::default();
            let items = vec![item(0, "demo.caches", "/home/a", 10), item(1, "demo.logs", "/home/b", 5)];
            let id = record(&journal, 99, items);
            let at = Timestamp::from_secs(160);
            journal
                .put_back(&PutBackRecord { cleanup: id, index: 0, at, outcome: PutBackOutcome::PutBack, back: vec![] })
                .unwrap();

            let got = cleanups(journal, &Ignored::default());

            assert_eq!(got.len(), 1);
            assert_eq!(got[0].categories, []);
            assert_eq!(got[0].put_back, [("demo.caches".to_string(), at)]);
        }

        #[test]
        fn what_cleaned_since_counts_the_cleanups_count_alike() {
            let journal = MemoryCleanupJournal::default();
            record(&journal, 100, vec![item(0, "demo.caches", "/home/a", 10), item(1, "demo.logs", "/home/b", 1)]);
            let id =
                record(&journal, 150, vec![item(0, "demo.caches", "/home/c", 5), item(1, "demo.logs", "/home/d", 7)]);
            journal
                .put_back(&PutBackRecord {
                    cleanup: id,
                    index: 1,
                    at: Timestamp::from_secs(160),
                    outcome: PutBackOutcome::PutBack,
                    back: vec![],
                })
                .unwrap();
            let ignored = Ignored { paths: vec!["/home/a".into()], ..Ignored::default() };
            let engine = Fixture::new(ScriptedWalk::new()).journal(journal).engine();
            let ports = engine.shared.cleanup.as_ref().unwrap();
            let since = Timestamp::from_secs(100);

            let sums = cleaned_since(ports, since, Timestamp::from_secs(200), &ignored);
            let listed = cleanups_since(ports, since, &ignored);

            let mut by_category: BTreeMap<String, ByteSize> = BTreeMap::new();
            for (id, size) in listed.iter().flat_map(|cleanup| &cleanup.categories) {
                let sum = by_category.entry(id.clone()).or_default();
                *sum = ByteSize::new(sum.bytes() + size.bytes());
            }
            assert_eq!(by_category, sums.categories);
            assert_eq!(by_category.values().map(|size| size.bytes()).sum::<u64>(), sums.total.bytes());
        }
    }
}
