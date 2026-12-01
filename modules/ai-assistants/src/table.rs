//! The assistants the module looks for, as data: `assistants.toml`, parsed and checked when the module is built.

use fresher_core::{Claim, Interest, InterestError, KnownFolder, Pattern, TextKey};
use serde::Deserialize;

/// The table shipped with the module.
const SHIPPED: &str = include_str!("../assistants.toml");

/// The suffix of a running session's registry file.
const REGISTRY_SUFFIX: &str = ".json";

/// Why an assistants table was refused.
#[derive(Clone, Debug, thiserror::Error, PartialEq, Eq)]
pub enum TableError {
    #[error("the assistants table is not valid TOML: {0}")]
    Format(String),
    #[error("the assistants table lists no assistant")]
    Empty,
    #[error("`{id}` is not a row id in kebab case")]
    BadId { id: String },
    #[error("the row id `{id}` is listed twice")]
    DuplicateId { id: String },
    #[error("the row `{id}` names no process")]
    NoProcess { id: String },
    #[error("the row `{id}` names `{part}`, which is not one plain name")]
    BadPart { id: String, part: String },
}

/// What a match of an interest is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    /// An entry of a project folder.
    Project,
    /// A project folder itself: only a link is kept.
    ProjectFolder,
    /// An entry of the row's `keyed` folder at this index.
    Keyed(usize),
    /// A file of the registry of running sessions.
    Registry,
}

/// One row of the table: an assistant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Row {
    pub(crate) id: String,
    pub(crate) name: String,
    pub(crate) folder: KnownFolder,
    pub(crate) root: String,
    pub(crate) processes: Vec<String>,
    pub(crate) registry: String,
    pub(crate) projects: String,
    pub(crate) keyed: Vec<String>,
}

impl Row {
    /// The interests of the row, in the order `Table::place` reads them back.
    fn interests(&self) -> Result<Vec<Interest>, InterestError> {
        let under =
            |parts: &[&str], claim| Interest::new(Pattern::Under(self.folder, parts.join("/")), claim, Vec::new());
        let mut interests = vec![
            under(&[&self.root, &self.projects, "*", "*"], Claim::Whole)?,
            under(&[&self.root, &self.projects, "*"], Claim::Item)?,
        ];
        for keyed in &self.keyed {
            interests.push(under(&[&self.root, keyed, "*"], Claim::Whole)?);
        }
        interests
            .push(under(&[&self.root, &self.registry, "*"], Claim::Item)?.only_suffixes(vec![REGISTRY_SUFFIX.into()])?);
        Ok(interests)
    }
}

/// Every row of the table, checked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Table {
    rows: Vec<Row>,
}

impl Table {
    pub(crate) fn shipped() -> Result<Self, TableError> {
        Self::parse(SHIPPED)
    }

    /// A table read from `text`: at least one row; unique row ids in kebab case; each row with a process and with
    /// plain path parts.
    pub(crate) fn parse(text: &str) -> Result<Self, TableError> {
        let raw: RawTable = toml::from_str(text).map_err(|error| TableError::Format(error.to_string()))?;
        if raw.assistant.is_empty() {
            return Err(TableError::Empty);
        }
        let mut rows: Vec<Row> = Vec::with_capacity(raw.assistant.len());
        for row in raw.assistant {
            check_row(&row)?;
            if rows.iter().any(|other| other.id == row.id) {
                return Err(TableError::DuplicateId { id: row.id });
            }
            rows.push(Row {
                id: row.id,
                name: row.name,
                folder: row.folder,
                root: row.root,
                processes: row.processes,
                registry: row.registry,
                projects: row.projects,
                keyed: row.keyed,
            });
        }
        Ok(Self { rows })
    }

    pub(crate) fn rows(&self) -> &[Row] {
        &self.rows
    }

    /// The interests, per row in the table's order: its project entries, its project folders, each of its keyed
    /// places, its registry.
    pub(crate) fn interests(&self) -> Result<Vec<Interest>, InterestError> {
        let mut interests = Vec::new();
        for row in &self.rows {
            interests.extend(row.interests()?);
        }
        Ok(interests)
    }

    /// The row and the place the interest at `index` of [`Table::interests`] stands for.
    pub(crate) fn place(&self, index: usize) -> Option<(usize, Place)> {
        let mut first = 0;
        for (row, assistant) in self.rows.iter().enumerate() {
            let count = assistant.keyed.len() + 3;
            if index < first + count {
                let place = match index - first {
                    0 => Place::Project,
                    1 => Place::ProjectFolder,
                    offset if offset == count - 1 => Place::Registry,
                    offset => Place::Keyed(offset - 2),
                };
                return Some((row, place));
            }
            first += count;
        }
        None
    }
}

fn check_row(row: &RawRow) -> Result<(), TableError> {
    let id = &row.id;
    if id.contains('.') || TextKey::new(format!("ai-assistants.row.{id}")).is_err() {
        return Err(TableError::BadId { id: id.clone() });
    }
    if row.processes.is_empty() {
        return Err(TableError::NoProcess { id: id.clone() });
    }
    let parts = [&row.name, &row.root, &row.registry, &row.projects];
    let parts = parts.into_iter().chain(&row.processes).chain(&row.keyed);
    for part in parts {
        if !is_plain_name(part) {
            return Err(TableError::BadPart { id: id.clone(), part: part.clone() });
        }
    }
    Ok(())
}

/// One name: not empty, not `.` or `..`, without `/`.
fn is_plain_name(part: &str) -> bool {
    !part.is_empty() && part != "." && part != ".." && !part.contains(['/', '\0', '*'])
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
struct RawTable {
    #[serde(default)]
    assistant: Vec<RawRow>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
struct RawRow {
    id: String,
    name: String,
    folder: KnownFolder,
    root: String,
    processes: Vec<String>,
    registry: String,
    projects: String,
    keyed: Vec<String>,
}

#[cfg(test)]
mod tests;
