//! What one module left out during a scan, added up per category, reason and subject, with the largest items of a
//! reason whose kind lists them and the step of a count that needs one.

use std::collections::{BTreeMap, BTreeSet};

use fresher_core::{CategoryId, LeftOutCount, LeftOutItem, ModuleDescriptor, Text, TextKey};

/// The sums of one module's left-outs, one per (category, reason, subject), each of the kind the module declares for
/// the reason: bounded by the module's categories, declared problems and subjects, and by `LEFT_OUT_SHOWN` items each,
/// never by how many items it left out.
pub(crate) struct LeftOuts<'a> {
    descriptor: &'a ModuleDescriptor,
    counts: BTreeMap<(CategoryId, TextKey, Option<String>), LeftOutCount>,
    /// The bugs already logged, so each is logged once.
    logged: BTreeSet<Bug>,
}

/// A left-out the module should not have reported as it did; logged once per key.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Bug {
    /// The reason is not one of the module's declared problems: counted all the same, the user learns why anyway.
    UndeclaredReason(TextKey),
    /// The category is not one of the module's own: dropped, the UI could not place its line.
    ForeignCategory(CategoryId),
}

impl<'a> LeftOuts<'a> {
    pub(crate) fn new(descriptor: &'a ModuleDescriptor) -> Self {
        Self { descriptor, counts: BTreeMap::new(), logged: BTreeSet::new() }
    }

    /// Whether `category` is one of the module's own.
    pub(crate) fn owns(&self, category: CategoryId) -> bool {
        self.descriptor.categories().iter().any(|own| own.id() == category)
    }

    /// Adds `item` to the sum of its category, reason and subject, unless its category is not the module's. A bug is
    /// logged the first time it is seen, and returned then.
    pub(crate) fn add(&mut self, item: LeftOutItem) -> Option<Bug> {
        let own = self.owns(item.category);
        let bug = if !own {
            Some(Bug::ForeignCategory(item.category))
        } else if !self.descriptor.problems().contains(&item.reason) {
            Some(Bug::UndeclaredReason(item.reason.clone()))
        } else {
            None
        };
        if own {
            let kind = self.descriptor.left_out_kind(&item.reason);
            self.counts
                .entry((item.category, item.reason.clone(), item.subject.clone()))
                .or_insert_with_key(|(category, reason, subject)| {
                    LeftOutCount::new(*category, Text::new(reason.clone()), kind, subject.clone())
                })
                .add(item);
        }
        let bug = bug.filter(|bug| self.logged.insert(bug.clone()))?;
        let module = self.descriptor.id().as_str();
        match &bug {
            Bug::UndeclaredReason(reason) => {
                tracing::warn!(
                    module,
                    reason = reason.as_str(),
                    "a module left out an item for a reason it does not declare"
                );
            }
            Bug::ForeignCategory(category) => {
                tracing::warn!(
                    module,
                    category = category.as_str(),
                    "a module left out an item of a category not its own"
                );
            }
        }
        Some(bug)
    }

    /// The sums so far, each with its step, sorted by category, then by reason key, then by subject (none first); the
    /// module's sums start again from nothing.
    pub(crate) fn take(&mut self) -> Vec<LeftOutCount> {
        let mut counts: Vec<LeftOutCount> = std::mem::take(&mut self.counts).into_values().collect();
        counts.iter_mut().for_each(LeftOutCount::finish_step);
        counts
    }
}

#[cfg(test)]
mod tests {
    use fresher_core::{
        CategoryDescriptor, CategoryId, DangerLevel, LeftOutItem, Locales, ModuleDescriptor, ModuleId, Sizes, TextKey,
    };

    fn key(key: &str) -> TextKey {
        TextKey::new(key).unwrap()
    }

    fn category(id: &'static str) -> CategoryId {
        CategoryId::new(ModuleId::new("alpha").unwrap(), id).unwrap()
    }

    /// Module `alpha` with two categories that declares `alpha.left-out.open` (needs a step) and
    /// `alpha.left-out.current` (kept for good).
    fn descriptor() -> ModuleDescriptor {
        let categories =
            ["alpha.caches", "alpha.logs"].map(|id| CategoryDescriptor::new(category(id), DangerLevel::Safe)).to_vec();
        ModuleDescriptor::new(
            ModuleId::new("alpha").unwrap(),
            fresher_core::ModuleGroup::Development,
            categories,
            vec![],
            Locales { en: "{}" },
        )
        .unwrap()
        .with_problems(vec![key("alpha.left-out.open"), key("alpha.left-out.current")])
        .unwrap()
        .with_kinds(vec![(key("alpha.left-out.current"), fresher_core::LeftOutKind::Kept)])
        .unwrap()
    }

    fn item(category_id: &'static str, reason: &str, bytes: u64) -> LeftOutItem {
        let size = fresher_core::ByteSize::new(bytes);
        LeftOutItem {
            category: category(category_id),
            reason: key(reason),
            sizes: Sizes::complete(size, size),
            path: format!("/home/{bytes}").into(),
            title: fresher_core::Text::new(key("alpha.finding.title")),
            subject: None,
        }
    }

    fn about(subject: Option<&str>, bytes: u64) -> LeftOutItem {
        LeftOutItem { subject: subject.map(String::from), ..item("alpha.caches", "alpha.left-out.open", bytes) }
    }

    /// The subject, the item count and the step's size arg of every count, in order.
    fn steps(counts: &[fresher_core::LeftOutCount]) -> Vec<(Option<&str>, u32, Option<&fresher_core::TextArg>)> {
        counts
            .iter()
            .map(|count| {
                let size = count.step.as_ref().and_then(|step| step.args().get("size"));
                (count.subject.as_deref(), count.items, size)
            })
            .collect()
    }

    mod negative {
        use fresher_core::{CategoryId, LeftOutItem, LeftOutKind, ModuleId};

        use fresher_core::{ByteSize, TextArg};

        use super::{about, descriptor, item, key, steps};
        use crate::left_outs::{Bug, LeftOuts};

        #[test]
        fn an_undeclared_reason_is_reported_once_and_counted() {
            let descriptor = descriptor();
            let mut left_outs = LeftOuts::new(&descriptor);

            let first = left_outs.add(item("alpha.caches", "alpha.left-out.unknown", 1));
            let second = left_outs.add(item("alpha.caches", "alpha.left-out.unknown", 2));
            let declared = left_outs.add(item("alpha.caches", "alpha.left-out.open", 4));

            assert_eq!(first, Some(Bug::UndeclaredReason(key("alpha.left-out.unknown"))));
            assert_eq!((second, declared), (None, None));
            let counts = left_outs.take();
            assert_eq!(counts.iter().map(|count| count.items).collect::<Vec<_>>(), [1, 2]);
        }

        #[test]
        fn a_foreign_category_is_reported_once_and_dropped() {
            let descriptor = descriptor();
            let mut left_outs = LeftOuts::new(&descriptor);
            let foreign = CategoryId::new(ModuleId::new("beta").unwrap(), "beta.caches").unwrap();
            let item = LeftOutItem { category: foreign, ..item("alpha.caches", "alpha.left-out.open", 1) };

            let first = left_outs.add(item.clone());
            let second = left_outs.add(item);

            assert_eq!((first, second), (Some(Bug::ForeignCategory(foreign)), None));
            assert_eq!(left_outs.take(), []);
        }

        #[test]
        fn a_reason_kept_for_good_shows_no_item() {
            let descriptor = descriptor();
            let mut left_outs = LeftOuts::new(&descriptor);

            left_outs.add(item("alpha.caches", "alpha.left-out.current", 1));
            let counts = left_outs.take();

            assert_eq!(
                counts.iter().map(|count| (count.kind, count.items, count.shown.len())).collect::<Vec<_>>(),
                [(LeftOutKind::Kept, 1, 0)]
            );
            assert_eq!(counts[0].step, None);
        }

        #[test]
        fn two_subjects_of_one_reason_are_two_counts() {
            let descriptor = descriptor();
            let mut left_outs = LeftOuts::new(&descriptor);

            left_outs.add(about(Some("Xcode"), 1));
            left_outs.add(about(None, 2));
            left_outs.add(about(Some("Simulator"), 4));
            let counts = left_outs.take();

            let size = |bytes| TextArg::Size(ByteSize::new(bytes));
            assert_eq!(
                steps(&counts),
                [(None, 1, Some(&size(2))), (Some("Simulator"), 1, Some(&size(4))), (Some("Xcode"), 1, Some(&size(1)))]
            );
        }

        #[test]
        fn taken_sums_start_again_from_nothing() {
            let descriptor = descriptor();
            let mut left_outs = LeftOuts::new(&descriptor);
            left_outs.add(item("alpha.caches", "alpha.left-out.open", 1));

            left_outs.take();

            assert_eq!(left_outs.take(), []);
        }
    }

    mod positive {
        use fresher_core::{ByteSize, LeftOutKind, TextArg};

        use super::{about, descriptor, item};
        use crate::left_outs::LeftOuts;

        #[test]
        fn one_sum_per_category_and_reason_sorted() {
            let descriptor = descriptor();
            let mut left_outs = LeftOuts::new(&descriptor);

            left_outs.add(item("alpha.logs", "alpha.left-out.open", 1));
            left_outs.add(item("alpha.caches", "alpha.left-out.open", 2));
            left_outs.add(item("alpha.caches", "alpha.left-out.open", 3));
            let counts = left_outs.take();

            let lines: Vec<_> = counts
                .iter()
                .map(|count| (count.category.as_str(), count.reason.key().as_str(), count.items, count.sizes.logical))
                .collect();
            assert_eq!(
                lines,
                [
                    ("alpha.caches", "alpha.left-out.open", 2, ByteSize::new(5)),
                    ("alpha.logs", "alpha.left-out.open", 1, ByteSize::new(1)),
                ]
            );
        }

        #[test]
        fn a_reason_that_needs_a_step_shows_its_items_largest_first() {
            let descriptor = descriptor();
            let mut left_outs = LeftOuts::new(&descriptor);

            left_outs.add(item("alpha.caches", "alpha.left-out.open", 2));
            left_outs.add(item("alpha.caches", "alpha.left-out.open", 3));
            let counts = left_outs.take();

            assert_eq!(counts[0].kind, LeftOutKind::NeedsStep);
            let shown: Vec<_> = counts[0].shown.iter().map(|entry| entry.path.to_str().unwrap()).collect();
            assert_eq!(shown, ["/home/3", "/home/2"]);
            assert_eq!(counts[0].shown[0].title.key().as_str(), "alpha.finding.title");
        }

        #[test]
        fn one_subject_adds_up() {
            let descriptor = descriptor();
            let mut left_outs = LeftOuts::new(&descriptor);

            left_outs.add(about(Some("Xcode"), 1));
            left_outs.add(about(Some("Xcode"), 2));
            let counts = left_outs.take();

            assert_eq!(counts.len(), 1);
            assert_eq!((counts[0].subject.as_deref(), counts[0].items), (Some("Xcode"), 2));
            let step = counts[0].step.as_ref().unwrap();
            assert_eq!(step.key().as_str(), "alpha.left-out.open.step");
            assert_eq!(step.args().get("subject"), Some(&TextArg::Text("Xcode".into())));
            assert_eq!(step.args().get("size"), Some(&TextArg::Size(ByteSize::new(3))));
        }
    }
}
