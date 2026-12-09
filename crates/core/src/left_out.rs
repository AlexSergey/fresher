//! What a module recognized and chose not to offer, and the engine's sums of it.

use std::cmp::Ordering;
use std::path::PathBuf;

use serde::Serialize;
use ts_rs::TS;

use crate::{ByteSize, CategoryId, Sizes, Text, TextArg, TextKey};

/// How many items of one listed count the engine keeps to show, the largest first; the rest are only counted.
pub const LEFT_OUT_SHOWN: usize = 10;

/// The arg of a step text that names what the step frees: the count's allocated size.
const STEP_SIZE_ARG: &str = "size";

/// The arg of a step text that names the open app, when the left-outs of its count say which.
const STEP_SUBJECT_ARG: &str = "subject";

/// The args a step text may name: the size it frees and its subject.
pub const STEP_ARGS: [&str; 2] = [STEP_SIZE_ARG, STEP_SUBJECT_ARG];

/// The key of the step text of the left-out `reason`, the title of what the user can do: `<reason>.step`.
pub fn step_key(reason: &TextKey) -> TextKey {
    TextKey::from_valid(format!("{}.step", reason.as_str()))
}

/// An item a module recognized and did not offer, reported with `FindingSink::left_out`. Left-outs of one category,
/// one reason and one subject add up into one count; the largest of a reason whose kind lists them are kept to be
/// shown by name and path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftOutItem {
    pub category: CategoryId,
    /// Why it was not offered: one of the problems the module declares (`ModuleDescriptor::with_problems`); its kind
    /// is the module's (`ModuleDescriptor::with_kinds`).
    pub reason: TextKey,
    /// What the user would have freed.
    pub sizes: Sizes,
    /// Where it is.
    pub path: PathBuf,
    /// Its name, as a finding of it would be titled.
    pub title: Text,
    /// The open app's name, when the reason is about one app.
    pub subject: Option<String>,
}

/// Why a module keeps what it left out: for good, only until time passes, until the user does something, or because
/// Fresher cannot remove it (it needs an administrator, or the user locked it).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum LeftOutKind {
    /// The item is in use, or never a candidate by its nature (the version you use, a socket, the system's file):
    /// nothing is to be done and the next scan keeps it too. The Scan screen does not show it.
    Kept,
    /// The item would be offered, but it is held back only by time: changed within the days set in Settings, an app
    /// removed lately, a log written lately. Each item is shown; the next scan after enough days offers it.
    Recent,
    /// The item would be offered, but it is held back until the user does something: an app is open, a download
    /// runs, a list could not be read, Fresher could not tell, a partial scan. Each item is shown with what to do.
    NeedsStep,
    /// Only an administrator can remove it (it is the system's or another user's): each item is shown, gathered with
    /// every module's in one block, with what the user can do.
    NeedsAdministrator,
    /// The user locked it in Finder: each item is shown, gathered like `NeedsAdministrator`.
    Locked,
}

impl LeftOutKind {
    /// Whether the items of a count of this kind are listed by name and path.
    pub const fn lists_items(self) -> bool {
        !matches!(self, Self::Kept)
    }
}

/// One item of a listed count, as the UI lists it: its name, its path and its size.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LeftOutEntry {
    pub title: Text,
    #[ts(as = "String")]
    pub path: PathBuf,
    pub sizes: Sizes,
}

/// The engine's sum of the left-outs of one category, one reason and one subject.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LeftOutCount {
    pub category: CategoryId,
    pub reason: Text,
    pub kind: LeftOutKind,
    /// The open app's name its left-outs give, when the reason is about one app.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub subject: Option<String>,
    /// What the user can do to free it, titled with the size it frees: set by `finish_step`, only for `NeedsStep`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub step: Option<Text>,
    pub items: u32,
    pub sizes: Sizes,
    /// The largest items of a count whose kind lists them, at most `LEFT_OUT_SHOWN`, the largest first, then by path;
    /// none of a kept one. `items` counts the rest too.
    pub shown: Vec<LeftOutEntry>,
}

impl LeftOutCount {
    /// No item yet of `category` left out for `reason`, of `kind`, about `subject`.
    pub const fn new(category: CategoryId, reason: Text, kind: LeftOutKind, subject: Option<String>) -> Self {
        Self { category, reason, kind, subject, step: None, items: 0, sizes: Sizes::ZERO, shown: Vec::new() }
    }

    /// Titles the step of a count that needs one, once every item is added: the text `<reason>.step` with the
    /// allocated size it frees as `size` and the subject, when known, as `subject`. A count of another kind has none.
    pub fn finish_step(&mut self) {
        self.step = (self.kind == LeftOutKind::NeedsStep).then(|| {
            let step = Text::new(step_key(self.reason.key())).with(STEP_SIZE_ARG, TextArg::Size(self.sizes.allocated));
            match &self.subject {
                Some(name) => step.with(STEP_SUBJECT_ARG, TextArg::Text(name.clone())),
                None => step,
            }
        });
    }

    /// Counts one more item: the count and the sizes saturate instead of overflowing, and the weakest completeness is
    /// kept. An item of a kind that lists them is kept to be shown while it is among the `LEFT_OUT_SHOWN` largest.
    pub fn add(&mut self, item: LeftOutItem) {
        self.items = self.items.saturating_add(1);
        let sizes = item.sizes;
        let saturating = |a: ByteSize, b: ByteSize| ByteSize::new(a.bytes().saturating_add(b.bytes()));
        self.sizes = Sizes {
            logical: saturating(self.sizes.logical, sizes.logical),
            allocated: saturating(self.sizes.allocated, sizes.allocated),
            reclaimable: saturating(self.sizes.reclaimable, sizes.reclaimable),
            completeness: self.sizes.completeness.max(sizes.completeness),
        };
        if self.kind.lists_items() {
            self.keep(LeftOutEntry { title: item.title, path: item.path, sizes });
        }
    }

    fn keep(&mut self, entry: LeftOutEntry) {
        let at = self.shown.partition_point(|shown| shown_order(shown, &entry) != Ordering::Greater);
        if at < LEFT_OUT_SHOWN {
            self.shown.insert(at, entry);
            self.shown.truncate(LEFT_OUT_SHOWN);
        }
    }
}

/// The larger first, then by path, so the same scan always shows the same items.
fn shown_order(a: &LeftOutEntry, b: &LeftOutEntry) -> Ordering {
    b.sizes.allocated.cmp(&a.sizes.allocated).then_with(|| a.path.cmp(&b.path))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use crate::{ByteSize, CategoryId, LeftOutCount, LeftOutItem, LeftOutKind, ModuleId, Sizes, Text, TextKey};

    fn count(kind: LeftOutKind) -> LeftOutCount {
        let category = CategoryId::new(ModuleId::new("demo").unwrap(), "demo.caches").unwrap();
        LeftOutCount::new(category, Text::new(TextKey::new("demo.left-out.open").unwrap()), kind, None)
    }

    fn item(path: &str, sizes: Sizes) -> LeftOutItem {
        LeftOutItem {
            category: CategoryId::new(ModuleId::new("demo").unwrap(), "demo.caches").unwrap(),
            reason: TextKey::new("demo.left-out.open").unwrap(),
            sizes,
            path: PathBuf::from(path),
            title: Text::new(TextKey::new("demo.finding.title").unwrap()),
            subject: None,
        }
    }

    fn of(bytes: u64) -> Sizes {
        Sizes::complete(ByteSize::new(bytes), ByteSize::new(bytes))
    }

    fn shown_paths(count: &LeftOutCount) -> Vec<&str> {
        count.shown.iter().map(|entry| entry.path.to_str().unwrap()).collect()
    }

    mod negative {
        use super::{count, item, of, shown_paths};
        use crate::{ByteSize, LEFT_OUT_SHOWN, LeftOutKind, Sizes};

        #[test]
        fn a_left_out_count_never_overflows() {
            let mut sum = count(LeftOutKind::NeedsStep);
            sum.items = u32::MAX;
            let huge = Sizes::complete(ByteSize::new(u64::MAX), ByteSize::new(u64::MAX));

            sum.add(item("/a", huge));
            sum.add(item("/b", huge));

            assert_eq!(sum.items, u32::MAX);
            assert_eq!(sum.sizes, huge);
        }

        #[test]
        fn a_kept_count_shows_no_item() {
            let mut sum = count(LeftOutKind::Kept);

            sum.add(item("/a", of(1)));

            assert_eq!((sum.items, sum.shown.len()), (1, 0));
        }

        #[test]
        fn a_count_of_what_needs_an_administrator_or_is_locked_shows_its_items() {
            for kind in [LeftOutKind::NeedsAdministrator, LeftOutKind::Locked] {
                let mut sum = count(kind);

                sum.add(item("/a", of(1)));

                assert_eq!(shown_paths(&sum), ["/a"], "{kind:?}");
            }
        }

        #[test]
        fn a_count_that_needs_a_step_shows_only_its_largest_items() {
            let mut sum = count(LeftOutKind::NeedsStep);

            for bytes in 1..=u64::try_from(LEFT_OUT_SHOWN).unwrap() + 5 {
                sum.add(item(&format!("/{bytes:02}"), of(bytes)));
            }

            assert_eq!(sum.items, 15);
            assert_eq!(sum.shown.len(), LEFT_OUT_SHOWN);
            assert_eq!(shown_paths(&sum).first(), Some(&"/15"));
            assert_eq!(shown_paths(&sum).last(), Some(&"/06"));
        }

        #[test]
        fn a_recent_count_shows_only_its_largest_items() {
            let mut sum = count(LeftOutKind::Recent);

            for bytes in 1..=u64::try_from(LEFT_OUT_SHOWN).unwrap() + 5 {
                sum.add(item(&format!("/{bytes:02}"), of(bytes)));
            }

            assert_eq!(sum.items, 15);
            assert_eq!(sum.shown.len(), LEFT_OUT_SHOWN);
            assert_eq!(shown_paths(&sum).first(), Some(&"/15"));
            assert_eq!(shown_paths(&sum).last(), Some(&"/06"));
        }

        #[test]
        fn a_count_of_another_kind_has_no_step() {
            for kind in [LeftOutKind::Kept, LeftOutKind::Recent, LeftOutKind::NeedsAdministrator, LeftOutKind::Locked] {
                let mut sum = count(kind);
                sum.add(item("/a", of(1)));

                sum.finish_step();

                assert_eq!(sum.step, None, "{kind:?}");
            }
        }
    }

    mod positive {
        use super::{count, item, of, shown_paths};
        use crate::{ByteSize, Completeness, LeftOutKind, Sizes, TextArg};

        #[test]
        fn left_out_counts_add_items_and_sizes() {
            let mut sum = count(LeftOutKind::Kept);
            let partial =
                Sizes { completeness: Completeness::Partial, ..Sizes::complete(ByteSize::new(2), ByteSize::new(4)) };

            sum.add(item("/a", Sizes::new(ByteSize::new(1), ByteSize::new(10), ByteSize::new(5))));
            sum.add(item("/b", partial));

            assert_eq!(sum.items, 2);
            assert_eq!(sum.sizes.logical, ByteSize::new(3));
            assert_eq!(sum.sizes.allocated, ByteSize::new(14));
            assert_eq!(sum.sizes.reclaimable, ByteSize::new(9));
            assert_eq!(sum.sizes.completeness, Completeness::Partial);
        }

        #[test]
        fn a_count_that_needs_a_step_shows_its_items_largest_first_then_by_path() {
            let mut sum = count(LeftOutKind::NeedsStep);

            sum.add(item("/small", of(1)));
            sum.add(item("/b", of(5)));
            sum.add(item("/a", of(5)));

            assert_eq!(shown_paths(&sum), ["/a", "/b", "/small"]);
            assert_eq!(sum.shown[0].title.key().as_str(), "demo.finding.title");
        }

        #[test]
        fn a_needs_step_count_titles_its_step_with_its_size() {
            let mut sum = count(LeftOutKind::NeedsStep);
            sum.add(item("/a", Sizes::complete(ByteSize::new(1), ByteSize::new(4096))));
            sum.add(item("/b", Sizes::complete(ByteSize::new(1), ByteSize::new(8192))));

            sum.finish_step();

            let step = sum.step.unwrap();
            assert_eq!(step.key().as_str(), "demo.left-out.open.step");
            assert_eq!(step.args().len(), 1);
            assert_eq!(step.args().get("size"), Some(&TextArg::Size(ByteSize::new(12_288))));
        }

        #[test]
        fn a_subject_reaches_the_step() {
            let mut sum = count(LeftOutKind::NeedsStep);
            sum.subject = Some("Xcode".into());
            sum.add(item("/a", of(4096)));

            sum.finish_step();

            let step = sum.step.unwrap();
            assert_eq!(step.args().get("subject"), Some(&TextArg::Text("Xcode".into())));
            assert_eq!(step.args().get("size"), Some(&TextArg::Size(ByteSize::new(4096))));
        }
    }
}
