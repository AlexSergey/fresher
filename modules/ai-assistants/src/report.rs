//! What the module tells the engine about a session it decided: a finding whose parts go to the Trash together, the
//! transcript first, or a left-out line with the sizes of every part. The text keys are built once, with the module.

use fresher_core::{
    CategoryDescriptor, Completeness, FindingSink, Hold, LeftOutItem, LeftOutKind, NewFinding, Parts, Removal, Sizes,
    Subject, Text, TextArg, TextKey, TextKeyError, Timestamp,
};

use crate::decide::{Reason, Verdict, newest, parts};
use crate::gathered::Session;
use crate::project::Project;
use crate::table::Row;

/// The module's category and the keys of every text a finding or a left-out carries.
#[derive(Debug)]
pub(crate) struct Report {
    category: CategoryDescriptor,
    title: TextKey,
    reason_found: TextKey,
    reason_not_found: TextKey,
    /// One key per `Reason::ALL`, in its order.
    left_out: Vec<(Reason, TextKey)>,
}

impl Report {
    /// The texts of the module whose one category is `category`.
    pub(crate) fn new(category: CategoryDescriptor) -> Result<Self, TextKeyError> {
        let left_out = Reason::ALL
            .into_iter()
            .map(|reason| Ok((reason, TextKey::new(reason.key())?)))
            .collect::<Result<_, TextKeyError>>()?;
        Ok(Self {
            category,
            title: TextKey::new("ai-assistants.title")?,
            reason_found: TextKey::new("ai-assistants.reason.found")?,
            reason_not_found: TextKey::new("ai-assistants.reason.not-found")?,
            left_out,
        })
    }

    /// The keys of the left-out reasons, in the order the module declares them.
    pub(crate) fn problems(&self) -> Vec<TextKey> {
        self.left_out.iter().map(|(_, key)| key.clone()).collect()
    }

    /// The kind of every left-out reason.
    pub(crate) fn kinds(&self) -> Vec<(TextKey, LeftOutKind)> {
        self.left_out.iter().map(|(reason, key)| (key.clone(), reason.kind())).collect()
    }

    /// Reports `verdict` on `session` of `row`, whose project is `project`: a finding, a held finding, a left-out, or
    /// nothing (not claimed, or busy). A session without a known time is dated `now` (it is only ever left out as
    /// recent). A held session whose sizes do not add up or whose parts cannot go together stays left out as recent.
    pub(crate) fn tell(
        &self,
        row: &Row,
        session: &Session,
        project: &Project,
        verdict: Verdict,
        now: Timestamp,
        out: &mut dyn FindingSink,
    ) {
        let newest = newest(session);
        let title = Text::new(self.title.clone())
            .with("project", TextArg::Text(project.title()))
            .with("assistant", TextArg::Text(row.name.clone()))
            .with("date", TextArg::Date(newest.unwrap_or(now)));
        match verdict {
            Verdict::NotClaimed | Verdict::Busy => {}
            Verdict::LeftOut(reason) => self.leave_out(session, reason, title, out),
            Verdict::Held { newest } => {
                let Some((_, key)) = self.left_out.iter().find(|(of, _)| *of == Reason::Recent) else { return };
                match self.finding(row, session, title.clone(), Text::new(key.clone())) {
                    Some(finding) => out.push(finding.held(Hold::Recent, newest)),
                    None => self.leave_out(session, Reason::Recent, title, out),
                }
            }
            Verdict::Offered => {
                // An offered session has a known time and sizes that add up; anything else is not offered.
                let Some(newest) = newest else { return };
                let reason = match project {
                    Project::Found { path } => {
                        Text::new(self.reason_found.clone()).with("path", TextArg::Path(path.clone()))
                    }
                    Project::NotFound { name } => Text::new(self.reason_not_found.clone())
                        .with("assistant", TextArg::Text(row.name.clone()))
                        .with("name", TextArg::Text(name.clone())),
                }
                .with("date", TextArg::Date(newest));
                if let Some(finding) = self.finding(row, session, title, reason) {
                    out.push(finding.unchanged_since(newest));
                }
            }
        }
    }

    /// The session as a left-out line for `reason`, with the sizes of every part.
    fn leave_out(&self, session: &Session, reason: Reason, title: Text, out: &mut dyn FindingSink) {
        let Some((_, key)) = self.left_out.iter().find(|(of, _)| *of == reason) else { return };
        out.left_out(LeftOutItem {
            category: self.category.id(),
            reason: key.clone(),
            sizes: sum(session),
            path: session.transcript.path.clone(),
            title,
            subject: None,
        });
    }

    /// The session's finding: its parts to the Trash together, the transcript first; `None` when its sizes do not
    /// add up or its parts cannot go together. A held session is built the same way, so the cleaner checks it as any
    /// other.
    fn finding(&self, row: &Row, session: &Session, title: Text, reason: Text) -> Option<NewFinding> {
        let sizes = checked_sum(session)?;
        let removal = removal(session)?;
        let identity = format!("{}/{}/{}", row.id, session.project_folder, session.id.as_str());
        let subject = Subject::Path(session.transcript.path.clone());
        Some(NewFinding::new(&self.category, identity, subject, sizes, title, reason, removal))
    }
}

/// The transcript alone to the Trash, or every part together, the transcript first; `None` when the parts cannot go
/// together.
fn removal(session: &Session) -> Option<Removal> {
    let paths: Vec<_> = parts(session).map(|part| part.path.clone()).collect();
    if paths.len() == 1 {
        return Some(Removal::MoveToTrash(session.transcript.path.clone()));
    }
    Parts::new(paths).ok().map(Removal::MoveTogether)
}

fn checked_sum(session: &Session) -> Option<Sizes> {
    parts(session).try_fold(Sizes::ZERO, |total, part| total.checked_add(part.sizes))
}

/// The sizes of every part added, unknown when a sum does not fit: what a left-out shows.
fn sum(session: &Session) -> Sizes {
    checked_sum(session).unwrap_or(Sizes { completeness: Completeness::Unknown, ..Sizes::ZERO })
}

#[cfg(test)]
mod tests;
