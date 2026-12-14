//! The `ai-assistants` module: the old sessions of terminal coding assistants.
//!
//! It offers, one finding per session and titled by its project, a session's transcript with the folder and the
//! file snapshots the assistant kept for it, once nothing has written to them for the setting's days. It never
//! offers a session an assistant works on now, and when it cannot tell, it offers none. It reads names, sizes and
//! times, never the content of a transcript, and it runs no command.

#![forbid(unsafe_code)]

mod categories;
mod decide;
mod gathered;
mod live;
mod project;
mod registry;
mod report;
mod session_id;
mod table;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use fresher_core::{
    CategoryDescriptor, CategoryIcon, CategoryId, DaySetting, DescriptorError, FindingSink, IdError, Interest,
    InterestError, KnownFolder, Locales, Match, Module, ModuleContext, ModuleDescriptor, ModuleError, ModuleGroup,
    ModuleId, SettingError, SmallFile, TextKeyError, Timestamp,
};

use crate::categories::CATEGORIES;
use crate::decide::decide;
use crate::gathered::{Candidate, Gathered, RegistryFile, Taken};
use crate::live::{Live, LiveInputs, live};
use crate::project::{in_use, in_use_by_name, project_of};
use crate::report::Report;
pub use crate::table::TableError;
use crate::table::{Place, Table};

/// `ai-assistants.older-than-days`. The check can only become stricter: never fewer than a week.
const OLDER_THAN: DaySetting = DaySetting::new("older-than-days", 7, 3650, 14);

/// Why the `ai-assistants` module could not be built (a bug in its own constants or table).
#[derive(Clone, Debug, thiserror::Error, PartialEq, Eq)]
pub enum AiAssistantsError {
    #[error(transparent)]
    Id(#[from] IdError),
    #[error(transparent)]
    TextKey(#[from] TextKeyError),
    #[error(transparent)]
    Descriptor(#[from] DescriptorError),
    #[error(transparent)]
    Interest(#[from] InterestError),
    #[error(transparent)]
    Setting(#[from] SettingError),
    #[error(transparent)]
    Table(#[from] TableError),
}

/// The `ai-assistants` module.
#[derive(Debug)]
pub struct AiAssistantsModule {
    descriptor: ModuleDescriptor,
    table: Table,
    /// The interests of `table`, in the order `Table::place` reads them back.
    interests: Vec<Interest>,
    /// The matches of the scan, waiting for its `finish`.
    gathered: Gathered,
    report: Report,
}

impl AiAssistantsModule {
    /// The module with its category, its setting, its left-out reasons, its table and its interests.
    ///
    /// # Errors
    ///
    /// An [`AiAssistantsError`] when one of its own constants or tables is invalid: a bug, which its tests catch.
    pub fn new() -> Result<Self, AiAssistantsError> {
        let id = ModuleId::new("ai-assistants")?;
        let [(category, danger)] = CATEGORIES;
        let category = CategoryDescriptor::new(CategoryId::new(id, category)?, danger)
            .with_icon(CategoryIcon::Log)
            .counted_by_status();
        let report = Report::new(category.clone())?;
        let locales = Locales { en: include_str!("../locales/en.json") };
        let settings = vec![OLDER_THAN.descriptor(id)?];
        let descriptor = ModuleDescriptor::new(id, ModuleGroup::Development, vec![category], settings, locales)?
            .with_problems(report.problems())?
            .with_kinds(report.kinds())?;
        // A bad table fails here, when the module is built.
        let table = Table::shipped()?;
        let interests = table.interests()?;
        Ok(Self { descriptor, table, interests, gathered: Gathered::default(), report })
    }

    /// What assistant `row` works on now, from the facts of the scan, read once.
    fn live(&self, row: usize, taken: &Taken, cx: &ModuleContext<'_>) -> Live {
        let Some(assistant) = self.table.rows().get(row) else { return Live::CannotTell };
        let Some(registry) =
            (0..self.interests.len()).find(|&index| self.table.place(index) == Some((row, Place::Registry)))
        else {
            return Live::CannotTell;
        };
        let files = taken.registry.iter().filter(|file| file.row == row).map(|file| registry_file(file, cx));
        let inputs = LiveInputs {
            processes: cx.system().processes().map_err(|_| ()),
            registry_seen: cx.place_seen(registry),
            registry: files.collect(),
            odd_registry: taken.odd_registry.contains(&row),
            assistant_names: &assistant.processes,
        };
        live(inputs, |pid| cx.system().working_folder(pid))
    }
}

impl Module for AiAssistantsModule {
    fn descriptor(&self) -> &ModuleDescriptor {
        &self.descriptor
    }

    fn interests(&self) -> &[Interest] {
        &self.interests
    }

    /// Keeps a match of a place for the scan's `finish`; a match of no interest is not claimed.
    fn on_match(&self, matched: &Match, cx: &ModuleContext<'_>, _: &mut dyn FindingSink) -> Result<(), ModuleError> {
        if let Some((row, place)) = self.table.place(matched.interest) {
            let candidate = Candidate {
                row,
                place,
                path: matched.path.clone(),
                kind: matched.kind,
                sizes: matched.sizes,
                facts: matched.facts,
                modified: matched.modified,
                changed: matched.changed,
                inside: matched.inside,
            };
            self.gathered.add(cx.cancel(), candidate);
        }
        Ok(())
    }

    /// Decides every session gathered, in the order of their transcripts' paths, and reports it. What each assistant
    /// works on now is read once, before its first session is decided.
    fn finish(&self, cx: &ModuleContext<'_>, out: &mut dyn FindingSink) -> Result<(), ModuleError> {
        let taken = self.gathered.take(cx.cancel());
        if taken.sessions.is_empty() {
            return Ok(());
        }
        let rows = self.table.rows();
        let lives: Vec<Option<Live>> = (0..rows.len())
            .map(|row| taken.sessions.iter().any(|session| session.row == row).then(|| self.live(row, &taken, cx)))
            .collect();
        let roots: Vec<PathBuf> =
            cx.system().projects().unwrap_or_default().iter().map(|project| project.root.clone()).collect();
        // Every interest is under the home, so a gathered session means the home is known.
        let home = cx.system().locate(KnownFolder::Home).unwrap_or_default();
        let now = Timestamp::from_system_time(cx.clock().now());
        let days = OLDER_THAN.days(cx.settings());
        let none = BTreeSet::new();
        // An assistant working through a linked project folder writes to the folder it points to, which the walk
        // gathers under the target's name: when one works through any link of a row, every session of it is in use.
        let linked: Vec<bool> = lives
            .iter()
            .enumerate()
            .map(|(row, live)| {
                let folders = live.as_ref().and_then(Live::folders).unwrap_or(&none);
                taken.links.iter().any(|(link_row, name)| *link_row == row && in_use_by_name(name, folders))
            })
            .collect();
        for session in &taken.sessions {
            if cx.cancel().is_cancelled() {
                return Err(ModuleError::Cancelled);
            }
            let (Some(row), Some(Some(live))) = (rows.get(session.row), lives.get(session.row)) else { continue };
            let folders = live.folders().unwrap_or(&none);
            let walked = |path: &Path| cx.system().walked_folder(path);
            let project = project_of(&session.project_folder, folders, &roots, &home, walked);
            let in_use =
                linked.get(session.row).copied().unwrap_or(true) || in_use(&project, &session.project_folder, folders);
            let verdict = decide(session, live, in_use, now, days);
            self.report.tell(row, session, &project, verdict, now, out);
        }
        Ok(())
    }
}

/// The running session's file `file`, read whole, with the process id its name holds; unreadable when its path has
/// no folder or name to read it by.
fn registry_file(file: &RegistryFile, cx: &ModuleContext<'_>) -> (u32, SmallFile) {
    let read = file.path.parent().zip(file.path.file_name().and_then(|name| name.to_str()));
    let small = read.map_or(SmallFile::Unreadable, |(folder, name)| cx.system().small_file(folder, name));
    (file.pid, small)
}

#[cfg(test)]
mod tests;
