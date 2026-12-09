//! What a module found, and the same finding once the engine published it.

use serde::Serialize;
use ts_rs::TS;

use crate::{
    BundleId, CategoryDescriptor, CategoryId, DangerLevel, FindingId, FindingKey, ModuleId, Removability, Removal,
    Sizes, Subject, Text, Timestamp,
};

/// Why a finding the app could remove is held back: it is shown apart, in no total, and planned only when the user
/// picks it by id, at High.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, TS)]
#[serde(rename_all = "kebab-case")]
pub enum Hold {
    /// It changed lately: it may still be in use.
    Recent,
}

/// A finding as a module produces it. It has no removability: only the engine sets that, from what the walk read, so a
/// module cannot make an item removable.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NewFinding {
    key: FindingKey,
    category: CategoryId,
    subject: Subject,
    sizes: Sizes,
    danger: DangerLevel,
    title: Text,
    reason: Text,
    removal: Removal,
    /// The app the finding belongs to, when the module knows it.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, as = "Option<String>")]
    app: Option<BundleId>,
    /// The app's display name, for when the app is no longer installed and nothing else can name it.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional, as = "Option<String>")]
    app_name: Option<String>,
    /// Why the finding is held back; `None` for a finding offered like any other.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    hold: Option<Hold>,
    /// The newest modification or status change the scan saw of the item; the cleaner's check 12 reads it.
    #[serde(skip)]
    #[ts(skip)]
    unchanged_since: Option<Timestamp>,
}

impl NewFinding {
    /// A finding of `category`, at the category's danger level. `identity` names the item across scans within the
    /// category's module; `title` names the item, `reason` says why it matched.
    pub fn new(
        category: &CategoryDescriptor,
        identity: impl Into<String>,
        subject: Subject,
        sizes: Sizes,
        title: Text,
        reason: Text,
        removal: Removal,
    ) -> Self {
        Self {
            key: FindingKey::new(category.id().module(), identity),
            category: category.id(),
            subject,
            sizes,
            danger: category.danger(),
            title,
            reason,
            removal,
            app: None,
            app_name: None,
            hold: None,
            unchanged_since: None,
        }
    }

    /// The finding belongs to `app`: the storage map counts it in the app's line.
    #[must_use]
    pub fn for_app(self, app: BundleId) -> Self {
        Self { app: Some(app), ..self }
    }

    /// The finding belongs to `app`, known by `name`: the storage map shows `name` when no installed app has the id.
    #[must_use]
    pub fn for_app_named(self, app: BundleId, name: impl Into<String>) -> Self {
        Self { app: Some(app), app_name: Some(name.into()), ..self }
    }

    /// `newest` is the newest modification or status change the scan saw of the finding's parts and everything inside
    /// them: right before it acts, the cleaner skips the item when anything in it was modified later.
    #[must_use]
    pub fn unchanged_since(self, newest: Timestamp) -> Self {
        Self { unchanged_since: Some(newest), ..self }
    }

    /// The finding is held back for `hold`: shown apart, in no total and no whole-category plan, planned only when
    /// picked by id. Its danger is raised to High, so every place that asks before a High removal asks for it, and
    /// `newest` bounds it as [`NewFinding::unchanged_since`] does: a held item always carries the time it is held by,
    /// so the cleaner skips it when anything in it changed after the scan.
    #[must_use]
    pub fn held(self, hold: Hold, newest: Timestamp) -> Self {
        let mut finding = Self { hold: Some(hold), ..self.unchanged_since(newest) };
        finding.raise_danger(DangerLevel::High);
        finding
    }

    /// Raises the danger level to `level`; a lower level changes nothing, so a finding is never less dangerous than
    /// its category.
    pub fn raise_danger(&mut self, level: DangerLevel) {
        self.danger = self.danger.max(level);
    }

    pub const fn key(&self) -> &FindingKey {
        &self.key
    }

    pub const fn category(&self) -> CategoryId {
        self.category
    }

    pub const fn subject(&self) -> &Subject {
        &self.subject
    }

    pub const fn sizes(&self) -> Sizes {
        self.sizes
    }

    pub const fn danger(&self) -> DangerLevel {
        self.danger
    }

    pub const fn title(&self) -> &Text {
        &self.title
    }

    pub const fn reason(&self) -> &Text {
        &self.reason
    }

    pub const fn removal(&self) -> &Removal {
        &self.removal
    }

    /// The app the finding belongs to; `None` when the module did not say.
    pub const fn app(&self) -> Option<&BundleId> {
        self.app.as_ref()
    }

    /// The app's display name; `None` when the module gave none.
    pub fn app_name(&self) -> Option<&str> {
        self.app_name.as_deref()
    }

    /// Why the finding is held back; `None` when it is not.
    pub const fn hold(&self) -> Option<Hold> {
        self.hold
    }

    /// The time after which a modification of anything in the item skips it; `None` when the module asked no check.
    pub const fn changed_after(&self) -> Option<Timestamp> {
        self.unchanged_since
    }
}

/// A finding the engine published, with the id the UI names it by in this session and whether the app can remove
/// it. It serializes flat: the id, the module and the removability next to the fields of the module's finding.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, TS)]
pub struct Finding {
    id: FindingId,
    module: ModuleId,
    removability: Removability,
    #[serde(flatten)]
    inner: NewFinding,
}

impl Finding {
    pub const fn new(id: FindingId, finding: NewFinding, removability: Removability) -> Self {
        Self { id, module: finding.key.module(), removability, inner: finding }
    }

    pub const fn removability(&self) -> Removability {
        self.removability
    }

    pub const fn id(&self) -> FindingId {
        self.id
    }

    pub const fn module(&self) -> ModuleId {
        self.module
    }

    pub const fn finding(&self) -> &NewFinding {
        &self.inner
    }
}

#[cfg(test)]
pub(crate) mod sample {
    use crate::{
        CategoryDescriptor, CategoryId, DangerLevel, ModuleId, NewFinding, Removal, Sizes, Subject, Text, TextKey,
    };

    pub(crate) fn demo() -> ModuleId {
        ModuleId::new("demo").unwrap()
    }

    pub(crate) fn caches(danger: DangerLevel) -> CategoryDescriptor {
        CategoryDescriptor::new(CategoryId::new(demo(), "demo.caches").unwrap(), danger)
    }

    pub(crate) fn finding(category: &CategoryDescriptor) -> NewFinding {
        let text = |key: &str| Text::new(TextKey::new(key).unwrap());
        NewFinding::new(
            category,
            "Library/Caches/a",
            Subject::Path("/home/Library/Caches/a".into()),
            Sizes::ZERO,
            text("demo.finding.title"),
            text("demo.finding.reason"),
            Removal::MoveToTrash("/home/Library/Caches/a".into()),
        )
    }
}

#[cfg(test)]
mod tests {
    mod negative {
        use crate::DangerLevel;
        use crate::finding::sample;

        #[test]
        fn a_module_cannot_set_removability() {
            let finding = sample::finding(&sample::caches(DangerLevel::Safe));

            let json = serde_json::to_value(&finding).unwrap();

            assert!(json.get("removability").is_none(), "{json}");
        }

        #[test]
        fn a_finding_names_no_app_unless_told() {
            let finding = sample::finding(&sample::caches(DangerLevel::Safe));

            let json = serde_json::to_value(&finding).unwrap();

            assert_eq!(finding.app(), None);
            assert_eq!(finding.app_name(), None);
            assert!(json.get("appName").is_none(), "{json}");
            assert!(json.get("app").is_none(), "{json}");
        }

        #[test]
        fn a_finding_asks_no_check_of_changes_unless_told_and_never_serializes_it() {
            let finding = sample::finding(&sample::caches(DangerLevel::Safe));
            let bounded = finding.clone().unchanged_since(crate::Timestamp::from_secs(1_700_000_000));

            assert_eq!(finding.changed_after(), None);
            assert_eq!(serde_json::to_value(&bounded).unwrap(), serde_json::to_value(&finding).unwrap());
        }

        #[test]
        fn a_finding_without_a_hold_serializes_without_the_field() {
            let finding = sample::finding(&sample::caches(DangerLevel::Safe));

            let json = serde_json::to_value(&finding).unwrap();

            assert_eq!(finding.hold(), None);
            assert!(json.get("hold").is_none(), "{json}");
        }

        #[test]
        fn never_lowers_the_category_danger_level() {
            let mut finding = sample::finding(&sample::caches(DangerLevel::Medium));

            finding.raise_danger(DangerLevel::Safe);

            assert_eq!(finding.danger(), DangerLevel::Medium);
        }
    }

    mod positive {
        use crate::finding::sample;
        use crate::{BundleId, DangerLevel, Finding, FindingId, Removability, Removal, Sizes, Subject};

        #[test]
        fn starts_at_the_category_danger_level() {
            let category = sample::caches(DangerLevel::Low);
            let finding = sample::finding(&category);

            assert_eq!(finding.danger(), DangerLevel::Low);
            assert_eq!(finding.category(), category.id());
            assert_eq!(finding.key().module(), sample::demo());
            assert_eq!(finding.key().identity(), "Library/Caches/a");
            assert_eq!(finding.subject(), &Subject::Path("/home/Library/Caches/a".into()));
            assert_eq!(finding.sizes(), Sizes::ZERO);
            assert_eq!(finding.title().key().as_str(), "demo.finding.title");
            assert_eq!(finding.reason().key().as_str(), "demo.finding.reason");
            assert_eq!(finding.removal(), &Removal::MoveToTrash("/home/Library/Caches/a".into()));
        }

        #[test]
        fn a_finding_for_an_app_names_it() {
            let app = BundleId::new("com.example.App").unwrap();

            let finding = sample::finding(&sample::caches(DangerLevel::Safe)).for_app(app.clone());

            assert_eq!(finding.app(), Some(&app));
            assert_eq!(serde_json::to_value(&finding).unwrap()["app"], "com.example.App");
        }

        #[test]
        fn a_finding_for_an_app_by_name_keeps_both() {
            let app = BundleId::new("com.example.App").unwrap();

            let finding = sample::finding(&sample::caches(DangerLevel::Safe)).for_app_named(app.clone(), "Example");

            assert_eq!(finding.app(), Some(&app));
            assert_eq!(finding.app_name(), Some("Example"));
            let json = serde_json::to_value(&finding).unwrap();
            assert_eq!(json["app"], "com.example.App");
            assert_eq!(json["appName"], "Example");
        }

        #[test]
        fn the_plan_item_of_a_bounded_finding_carries_its_bound() {
            let since = crate::Timestamp::from_secs(1_700_000_000);
            let new = sample::finding(&sample::caches(DangerLevel::Safe)).unchanged_since(since);

            let item = crate::PlanItem::new(&Finding::new(FindingId::new(1), new, Removability::Removable));

            assert_eq!(item.changed_after(), Some(since));
        }

        #[test]
        fn held_raises_the_danger_to_high_and_carries_its_time() {
            let newest = crate::Timestamp::from_secs(1_700_000_000);

            let finding = sample::finding(&sample::caches(DangerLevel::Safe)).held(crate::Hold::Recent, newest);

            assert_eq!(finding.hold(), Some(crate::Hold::Recent));
            assert_eq!(finding.danger(), DangerLevel::High);
            assert_eq!(finding.changed_after(), Some(newest));
            assert_eq!(serde_json::to_value(&finding).unwrap()["hold"], "recent");
        }

        #[test]
        fn raises_the_danger_level_for_one_finding() {
            let mut finding = sample::finding(&sample::caches(DangerLevel::Low));

            finding.raise_danger(DangerLevel::High);

            assert_eq!(finding.danger(), DangerLevel::High);
        }

        #[test]
        fn a_published_finding_names_its_module() {
            let new = sample::finding(&sample::caches(DangerLevel::Safe));
            let finding = Finding::new(FindingId::new(4), new, Removability::Locked);

            assert_eq!(finding.id(), FindingId::new(4));
            assert_eq!(finding.removability(), Removability::Locked);
            assert_eq!(finding.module(), sample::demo());
            assert_eq!(finding.finding().danger(), DangerLevel::Safe);
            let json = serde_json::to_value(&finding).unwrap();
            assert_eq!(json["id"], 4);
            assert_eq!(json["module"], "demo");
            assert_eq!(json["danger"], "safe");
            assert_eq!(json["removability"], "locked");
        }
    }
}
