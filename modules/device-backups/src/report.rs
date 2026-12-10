//! What the module tells the engine about a backup it decided: a finding to the Trash, held or offered, or a left-out
//! line with the folder's path, size and title. The text keys are built once, with the module.

use std::path::Path;

use fresher_core::{
    CategoryDescriptor, FindingSink, Hold, LeftOutItem, Match, NewFinding, Removal, Subject, Text, TextArg, TextKey,
    TextKeyError,
};

use crate::decide::{Reason, Verdict};
use crate::description::Description;

/// The module's category and text keys.
#[derive(Debug)]
pub(crate) struct Report {
    category: CategoryDescriptor,
    title: TextKey,
    title_unknown: TextKey,
    reason: TextKey,
    cannot_tell: TextKey,
    special: TextKey,
    not_yours: TextKey,
    recent: TextKey,
}

impl Report {
    /// The keys of the module `id`, and its one `category`.
    pub(crate) fn new(id: &str, category: CategoryDescriptor) -> Result<Self, TextKeyError> {
        let key = |name: &str| TextKey::new(format!("{id}.{name}"));
        let left_out = |reason: Reason| key(&format!("left-out.{}", reason.key()));
        Ok(Self {
            category,
            title: key("title")?,
            title_unknown: key("title-unknown")?,
            reason: key("reason")?,
            cannot_tell: left_out(Reason::CannotTell)?,
            special: left_out(Reason::Special)?,
            not_yours: left_out(Reason::NotYours)?,
            recent: left_out(Reason::Recent)?,
        })
    }

    /// Reports the backup `matched` as `verdict` says, with the `description` its `Info.plist` gave: nothing when it
    /// is not claimed; a held backup as the same finding it would be offered as, held back by its newest change. A
    /// finding needs a description, which the time row asks for, so one without it is never claimed.
    pub(crate) fn tell(
        &self,
        matched: &Match,
        verdict: Verdict,
        description: Option<&Description>,
        out: &mut dyn FindingSink,
    ) {
        match (verdict, description) {
            (Verdict::NotClaimed, _) | (Verdict::Held { .. } | Verdict::Offered { .. }, None) => {}
            (Verdict::LeftOut(reason), description) => out.left_out(LeftOutItem {
                category: self.category.id(),
                reason: self.left_out(reason).clone(),
                sizes: matched.sizes,
                path: matched.path.clone(),
                title: self.title(&matched.path, description),
                subject: None,
            }),
            (Verdict::Held { newest }, Some(description)) => {
                out.push(self.finding(matched, description).held(Hold::Recent, newest));
            }
            (Verdict::Offered { newest }, Some(description)) => {
                out.push(self.finding(matched, description).unchanged_since(newest));
            }
        }
    }

    fn left_out(&self, reason: Reason) -> &TextKey {
        match reason {
            Reason::CannotTell => &self.cannot_tell,
            Reason::Special => &self.special,
            Reason::NotYours => &self.not_yours,
            Reason::Recent => &self.recent,
        }
    }

    /// The device's name when `Info.plist` gave one, else the folder's name.
    fn title(&self, folder: &Path, description: Option<&Description>) -> Text {
        match description {
            Some(description) => {
                Text::new(self.title.clone()).with("device", TextArg::Text(description.device.clone()))
            }
            None => Text::new(self.title_unknown.clone()).with("id", TextArg::Text(name(folder))),
        }
    }

    /// The finding that moves the backup folder to the Trash, identified by the folder's name (the device's id).
    /// Its reason names the device's model and the backup's date.
    fn finding(&self, matched: &Match, description: &Description) -> NewFinding {
        let path = matched.path.clone();
        let title = self.title(&path, Some(description));
        let reason = Text::new(self.reason.clone())
            .with("model", TextArg::Text(description.model.clone()))
            .with("date", TextArg::Date(description.made));
        let (subject, removal) = (Subject::Path(path.clone()), Removal::MoveToTrash(path));
        NewFinding::new(&self.category, name(&matched.path), subject, matched.sizes, title, reason, removal)
    }
}

/// The folder's name, as text.
fn name(folder: &Path) -> String {
    folder.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default()
}
