//! What the module tells the engine about a folder it decided: a finding to the Trash, or a left-out line in its
//! category with its sizes. The categories and text keys are built once, with the module.

use std::path::Path;

use fresher_core::{
    CategoryDescriptor, FindingSink, Hold, IdError, LeftOutItem, LeftOutKind, NewFinding, Removal, Sizes, Subject,
    Text, TextArg, TextKey, TextKeyError,
};

use crate::CACHE_UNUSED_DAYS;
use crate::categories::Category;
use crate::decide::{Reason, Staleness, Verdict};

/// The module's categories, one per `Category`.
#[derive(Debug)]
pub(crate) struct Categories {
    dependencies: CategoryDescriptor,
    build_output: CategoryDescriptor,
    python_environments: CategoryDescriptor,
    rust_build_cache: CategoryDescriptor,
    tool_caches: CategoryDescriptor,
    terraform_caches: CategoryDescriptor,
}

impl Categories {
    /// Each category as `make` builds it.
    pub(crate) fn new(mut make: impl FnMut(Category) -> Result<CategoryDescriptor, IdError>) -> Result<Self, IdError> {
        Ok(Self {
            dependencies: make(Category::Dependencies)?,
            build_output: make(Category::BuildOutput)?,
            python_environments: make(Category::PythonEnvironments)?,
            rust_build_cache: make(Category::RustBuildCache)?,
            tool_caches: make(Category::ToolCaches)?,
            terraform_caches: make(Category::TerraformCaches)?,
        })
    }

    fn get(&self, category: Category) -> &CategoryDescriptor {
        match category {
            Category::Dependencies => &self.dependencies,
            Category::BuildOutput => &self.build_output,
            Category::PythonEnvironments => &self.python_environments,
            Category::RustBuildCache => &self.rust_build_cache,
            Category::ToolCaches => &self.tool_caches,
            Category::TerraformCaches => &self.terraform_caches,
        }
    }
}

/// The keys of the left-out reasons, one per `Reason`.
#[derive(Debug)]
struct LeftOutKeys {
    unread: TextKey,
    recent: TextKey,
    cache_recent: TextKey,
}

impl LeftOutKeys {
    fn new() -> Result<Self, TextKeyError> {
        let key = |reason: Reason| TextKey::new(reason.key());
        Ok(Self { unread: key(Reason::Unread)?, recent: key(Reason::Recent)?, cache_recent: key(Reason::CacheRecent)? })
    }

    fn get(&self, reason: Reason) -> &TextKey {
        match reason {
            Reason::Unread => &self.unread,
            Reason::Recent => &self.recent,
            Reason::CacheRecent => &self.cache_recent,
        }
    }
}

/// The keys of the offer reasons, one per `Category`.
#[derive(Debug)]
struct ReasonKeys {
    dependencies: TextKey,
    build_output: TextKey,
    python_environments: TextKey,
    rust_build_cache: TextKey,
    tool_caches: TextKey,
    terraform_caches: TextKey,
}

impl ReasonKeys {
    fn new() -> Result<Self, TextKeyError> {
        let key = |category: Category| TextKey::new(format!("stale-projects.reason.{}", category.name()));
        Ok(Self {
            dependencies: key(Category::Dependencies)?,
            build_output: key(Category::BuildOutput)?,
            python_environments: key(Category::PythonEnvironments)?,
            rust_build_cache: key(Category::RustBuildCache)?,
            tool_caches: key(Category::ToolCaches)?,
            terraform_caches: key(Category::TerraformCaches)?,
        })
    }

    fn get(&self, category: Category) -> &TextKey {
        match category {
            Category::Dependencies => &self.dependencies,
            Category::BuildOutput => &self.build_output,
            Category::PythonEnvironments => &self.python_environments,
            Category::RustBuildCache => &self.rust_build_cache,
            Category::ToolCaches => &self.tool_caches,
            Category::TerraformCaches => &self.terraform_caches,
        }
    }
}

/// Where a decided folder is, for its identity and its title.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Where<'a> {
    pub(crate) home: &'a Path,
    /// The root of the group's outermost project, which names every folder of the group.
    pub(crate) outermost: &'a Path,
}

/// A decided folder: an artifact of a group, or a cache.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Item<'a> {
    pub(crate) category: Category,
    pub(crate) path: &'a Path,
    pub(crate) sizes: Sizes,
    /// The command its reason names; `None` for a folder a tool tagged as its cache.
    pub(crate) command: Option<&'a str>,
    /// For an artifact, its group's staleness, whose time an offer names; `None` for a cache.
    pub(crate) group: Option<Staleness>,
}

/// The module's categories and text keys.
#[derive(Debug)]
pub(crate) struct Report {
    categories: Categories,
    title: TextKey,
    reasons: ReasonKeys,
    /// The reason of a folder a tool tagged as its cache.
    tagged: TextKey,
    left_out: LeftOutKeys,
}

impl Report {
    /// The keys, and the module's `categories`.
    pub(crate) fn new(categories: Categories) -> Result<Self, TextKeyError> {
        Ok(Self {
            categories,
            title: TextKey::new("stale-projects.title")?,
            reasons: ReasonKeys::new()?,
            tagged: TextKey::new("stale-projects.reason.tagged")?,
            left_out: LeftOutKeys::new()?,
        })
    }

    /// The categories in the order of `Category::ALL`, for the module's descriptor.
    pub(crate) fn categories(&self) -> Vec<CategoryDescriptor> {
        Category::ALL.into_iter().map(|category| self.categories.get(category).clone()).collect()
    }

    /// The keys of the left-out reasons in the order of `Reason::ALL`, as the module declares them.
    pub(crate) fn problems(&self) -> Vec<TextKey> {
        Reason::ALL.into_iter().map(|reason| self.left_out.get(reason).clone()).collect()
    }

    /// The kind of every left-out reason.
    pub(crate) fn kinds(&self) -> Vec<(TextKey, LeftOutKind)> {
        Reason::ALL.into_iter().map(|reason| (self.left_out.get(reason).clone(), reason.kind())).collect()
    }

    /// Tells that what is said of `category` is not everything: a part is told under another category, or nothing was
    /// looked at.
    pub(crate) fn known_in_part(&self, category: Category, out: &mut dyn FindingSink) {
        out.known_in_part(self.categories.get(category).id());
    }

    /// Reports `item` as `verdict` says: nothing when it is not claimed, nor when an artifact is offered for a group
    /// that is not stale (which the decision never gives); a held item as the finding it would be offered as, its
    /// reason the left-out text it was held for, held by the newest change.
    pub(crate) fn tell(&self, item: &Item<'_>, place: Where<'_>, verdict: Verdict, out: &mut dyn FindingSink) {
        let descriptor = self.categories.get(item.category);
        match verdict {
            Verdict::NotClaimed => {}
            Verdict::NotJudged => out.not_judged(descriptor.id(), item.path),
            Verdict::LeftOut(reason) => out.left_out(LeftOutItem {
                category: descriptor.id(),
                reason: self.left_out.get(reason).clone(),
                sizes: item.sizes,
                path: item.path.to_path_buf(),
                title: self.title(item, place),
                subject: None,
            }),
            Verdict::Held { reason, newest } => {
                let reason = Text::new(self.left_out.get(reason).clone());
                out.push(self.finding(descriptor, item, place, reason).held(Hold::Recent, newest));
            }
            Verdict::Offered => {
                let Some(reason) = self.reason(item) else { return };
                out.push(self.finding(descriptor, item, place, reason));
            }
        }
    }

    /// The reason of an offer: the group's last activity and the command for an artifact, the days and the command
    /// for a cache, the last activity alone for a tagged folder; `None` for an artifact of a group that is not
    /// stale.
    fn reason(&self, item: &Item<'_>) -> Option<Text> {
        let key = if item.command.is_some() { self.reasons.get(item.category) } else { &self.tagged };
        let text = Text::new(key.clone());
        let text = match item.group {
            None => text.with("days", TextArg::Count(u64::from(CACHE_UNUSED_DAYS))),
            Some(Staleness::Stale { since }) => text.with("date", TextArg::Date(since)),
            // Unreachable: an artifact is offered only for a stale group; nothing is offered without a reason.
            Some(Staleness::Active { .. } | Staleness::Unread) => return None,
        };
        Some(match item.command {
            Some(command) => text.with("command", TextArg::Text(command.to_owned())),
            None => text,
        })
    }

    /// The finding that moves `item` to the Trash, identified as `<category name>/<path relative to the home>`.
    fn finding(&self, descriptor: &CategoryDescriptor, item: &Item<'_>, place: Where<'_>, reason: Text) -> NewFinding {
        let relative = item.path.strip_prefix(place.home).unwrap_or(item.path);
        let identity = format!("{}/{}", item.category.name(), relative.to_string_lossy());
        let title = self.title(item, place);
        let (subject, removal) =
            (Subject::Path(item.path.to_path_buf()), Removal::MoveToTrash(item.path.to_path_buf()));
        NewFinding::new(descriptor, identity, subject, item.sizes, title, reason, removal)
    }

    /// The title of `item`, offered or left out: its outermost project's name and its folder in that project.
    fn title(&self, item: &Item<'_>, place: Where<'_>) -> Text {
        let project = place.outermost.file_name().map_or(place.outermost.as_os_str(), |name| name);
        let folder = item.path.strip_prefix(place.outermost).unwrap_or(item.path);
        Text::new(self.title.clone())
            .with("project", TextArg::Text(project.to_string_lossy().into_owned()))
            .with("folder", TextArg::Text(folder.to_string_lossy().into_owned()))
    }
}
