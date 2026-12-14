//! What the user cleaned since a moment, summed from the cleanup journal.

use std::collections::BTreeMap;

use fresher_core::{ByteSize, JournalItem, Timestamp};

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
        for item in cleanup.begin.items.iter().filter(|item| cleanup.cleaned(item.index) && !hidden(ignored, item)) {
            let size = item.sizes.allocated;
            sums.total = ByteSize::new(sums.total.bytes().saturating_add(size.bytes()));
            let sum = sums.categories.entry(item.category.clone()).or_default();
            *sum = ByteSize::new(sum.bytes().saturating_add(size.bytes()));
        }
    }
    sums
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

    use super::{CleanedSums, cleaned_since};
    use crate::settings::Ignored;
    use crate::testing::{Fixture, ScriptedWalk};

    fn sums(journal: MemoryCleanupJournal, ignored: &Ignored) -> CleanedSums {
        let engine = Fixture::new(ScriptedWalk::new()).journal(journal).engine();
        let ports = engine.shared.cleanup.as_ref().unwrap();
        cleaned_since(ports, Timestamp::from_secs(100), Timestamp::from_secs(200), ignored)
    }

    mod negative {
        use fresher_core::{
            ByteSize, CleanupJournal, JournalItem, JournalPart, ModuleId, PutBackOutcome, PutBackRecord, Timestamp,
        };
        use fresher_testing::MemoryCleanupJournal;

        use super::{CleanedSums, sums};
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
    }

    mod positive {
        use fresher_core::ByteSize;
        use fresher_testing::MemoryCleanupJournal;

        use super::sums;
        use crate::cleanup::testing::{item, record};
        use crate::settings::Ignored;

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
    }
}
