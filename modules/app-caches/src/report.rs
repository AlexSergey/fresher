//! What the module tells the engine about a folder it decided: a finding that empties the folder into the Trash, or a
//! left-out line in its category with its sizes. The text keys are built once, with the module.

use std::path::Path;

use fresher_core::{
    CategoryDescriptor, FindingSink, LeftOutItem, LeftOutKind, NewFinding, Removal, Subject, Text, TextArg, TextKey,
    TextKeyError,
};

use crate::apps::AppRow;
use crate::decide::{Reason, Verdict};
use crate::gathered::Candidate;
use crate::owner::Owner;
use crate::places::Row;

/// The keys of the left-out reasons, one per `Reason`.
#[derive(Debug)]
struct LeftOutKeys {
    special: TextKey,
    not_yours: TextKey,
    no_system: TextKey,
    app_open: TextKey,
}

impl LeftOutKeys {
    fn new() -> Result<Self, TextKeyError> {
        let key = |reason: Reason| TextKey::new(reason.key());
        Ok(Self {
            special: key(Reason::Special)?,
            not_yours: key(Reason::NotYours)?,
            no_system: key(Reason::NoSystem)?,
            app_open: key(Reason::AppOpen)?,
        })
    }

    const fn of(&self, reason: Reason) -> &TextKey {
        match reason {
            Reason::Special => &self.special,
            Reason::NotYours => &self.not_yours,
            Reason::NoSystem => &self.no_system,
            Reason::AppOpen => &self.app_open,
        }
    }
}

/// The module's categories and the keys of every text a finding or a left-out carries.
#[derive(Debug)]
pub(crate) struct Report {
    categories: Vec<CategoryDescriptor>,
    title_own: TextKey,
    title_part: TextKey,
    title_profile: TextKey,
    reason: TextKey,
    left_out: LeftOutKeys,
}

impl Report {
    /// The texts of the module whose categories are `categories`.
    pub(crate) fn new(categories: Vec<CategoryDescriptor>) -> Result<Self, TextKeyError> {
        Ok(Self {
            categories,
            title_own: TextKey::new("app-caches.title.own")?,
            title_part: TextKey::new("app-caches.title.part")?,
            title_profile: TextKey::new("app-caches.title.profile")?,
            reason: TextKey::new("app-caches.reason")?,
            left_out: LeftOutKeys::new()?,
        })
    }

    /// The keys of the left-out reasons, in the order the module declares them.
    pub(crate) fn problems(&self) -> Vec<TextKey> {
        Reason::ALL.into_iter().map(|reason| self.left_out.of(reason).clone()).collect()
    }

    /// The kind of every left-out reason.
    pub(crate) fn kinds(&self) -> Vec<(TextKey, LeftOutKind)> {
        Reason::ALL.into_iter().map(|reason| (self.left_out.of(reason).clone(), reason.kind())).collect()
    }

    /// Reports `verdict` on `candidate`, a folder of `row`'s place: a finding, a left-out in the row's category, or
    /// nothing.
    pub(crate) fn tell_place(&self, row: &Row, candidate: &Candidate, verdict: Verdict<'_>, out: &mut dyn FindingSink) {
        let Some(category) = self.category(row.category) else { return };
        if verdict == Verdict::NotJudged {
            return out.not_judged(category.id(), &candidate.path);
        }
        let Some((owner, left_out)) = owner_of(verdict) else { return };
        let Some(folder) = candidate.path.file_name().and_then(|name| name.to_str()) else { return };
        let app = TextArg::Text(owner.app.name.clone());
        let title = if owner.own {
            Text::new(self.title_own.clone()).with("app", app)
        } else {
            Text::new(self.title_part.clone()).with("app", app).with("folder", TextArg::Text(folder.to_owned()))
        };
        if let Some((reason, subject)) = left_out {
            return self.tell_left_out(category, reason, subject, candidate, title, out);
        }
        let identity = format!("{}/{folder}", row.id);
        let finding = self.finding(category, identity, candidate, title, &owner.app.name);
        out.push(finding.for_app(owner.app.bundle_id.clone()));
    }

    /// Reports `verdict` on `candidate`, a cache folder of `row` of the apps table: a finding titled by the app, the
    /// profile (for a row with one) and the cache's name, a left-out in the row's category, or nothing.
    pub(crate) fn tell_app(
        &self,
        row: &AppRow,
        candidate: &Candidate,
        verdict: Verdict<'_>,
        out: &mut dyn FindingSink,
    ) {
        let Some(category) = self.category(row.category) else { return };
        if verdict == Verdict::NotJudged {
            return out.not_judged(category.id(), &candidate.path);
        }
        let Some((owner, left_out)) = owner_of(verdict) else { return };
        let utf8 = |path: &Path| path.file_name().and_then(|name| name.to_str()).map(str::to_owned);
        let Some(cache) = utf8(&candidate.path) else { return };
        let app = TextArg::Text(owner.app.name.clone());
        let (identity, title) = match row.profile {
            None => {
                let title =
                    Text::new(self.title_part.clone()).with("app", app).with("folder", TextArg::Text(cache.clone()));
                (format!("{}/{cache}", row.id), title)
            }
            Some(index) => {
                // The profile is the name at the `*`'s place, counted back from the cache folder.
                let Some(back) = row.path.split('/').count().checked_sub(index) else { return };
                let Some(profile) = candidate.path.ancestors().nth(back).and_then(utf8) else { return };
                let title = Text::new(self.title_profile.clone())
                    .with("app", app)
                    .with("profile", TextArg::Text(profile.clone()))
                    .with("folder", TextArg::Text(cache.clone()));
                (format!("{}/{profile}/{cache}", row.id), title)
            }
        };
        if let Some((reason, subject)) = left_out {
            return self.tell_left_out(category, reason, subject, candidate, title, out);
        }
        let finding = self.finding(category, identity, candidate, title, &owner.app.name);
        out.push(finding.for_app(row.bundle_id.clone()));
    }

    /// The category of the id `category`, one of the module's.
    fn category(&self, category: &str) -> Option<&CategoryDescriptor> {
        self.categories.iter().find(|known| known.id().as_str() == category)
    }

    /// A left-out in `category` for `reason`: the candidate titled `title`, as its finding would be.
    fn tell_left_out(
        &self,
        category: &CategoryDescriptor,
        reason: Reason,
        subject: Option<String>,
        candidate: &Candidate,
        title: Text,
        out: &mut dyn FindingSink,
    ) {
        out.left_out(LeftOutItem {
            category: category.id(),
            reason: self.left_out.of(reason).clone(),
            sizes: candidate.sizes,
            path: candidate.path.clone(),
            title,
            subject,
        });
    }

    /// A finding in `category` that empties the candidate's folder, with its sizes, `title` and the reason naming
    /// `app`.
    fn finding(
        &self,
        category: &CategoryDescriptor,
        identity: String,
        candidate: &Candidate,
        title: Text,
        app: &str,
    ) -> NewFinding {
        let reason = Text::new(self.reason.clone())
            .with("app", TextArg::Text(app.to_owned()))
            .with("size", TextArg::Size(candidate.sizes.logical));
        let subject = Subject::Path(candidate.path.clone());
        let removal = Removal::EmptyFolder(candidate.path.clone());
        NewFinding::new(category, identity, subject, candidate.sizes, title, reason, removal)
    }
}

/// Why a candidate is kept, and the open app's name when the reason is about one.
type KeptFor = (Reason, Option<String>);

/// The owner of a claimed candidate and, when it is kept, the reason; `None` when the candidate is not claimed.
fn owner_of(verdict: Verdict<'_>) -> Option<(Owner<'_>, Option<KeptFor>)> {
    match verdict {
        Verdict::NotClaimed | Verdict::NotJudged => None,
        Verdict::LeftOut(reason, owner, subject) => Some((owner, Some((reason, subject)))),
        Verdict::Offered(owner) => Some((owner, None)),
    }
}
