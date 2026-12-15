//! What the comparison of a sandbox's oldest earlier scan and the scan the user makes must hold (`[[case.changed]]`),
//! on History's Compare two scans.

use serde::Deserialize;

use crate::CaseError;
use crate::GrewKind;
use crate::case::{check_category, is_bundle_name};

/// What a case expects the comparison of the oldest earlier scan and the sandbox's scan to say of something.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChangedExpectation {
    kind: GrewKind,
    name: String,
    direction: ChangedDirection,
    shown: bool,
}

/// Which way something is expected to have moved.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ChangedDirection {
    Grew,
    Shrank,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawChanged {
    kind: GrewKind,
    name: String,
    direction: ChangedDirection,
    shown: bool,
}

impl ChangedExpectation {
    /// What it is.
    pub const fn kind(&self) -> GrewKind {
        self.kind
    }

    /// The app's or the folder's name, or the category's id.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Which way it moved.
    pub const fn direction(&self) -> ChangedDirection {
        self.direction
    }

    /// Whether the comparison lists it.
    pub const fn shown(&self) -> bool {
        self.shown
    }
}

/// Removes `[[case.changed]]` from the case's files and checks each: a category's name is a category id, a folder's one
/// plain name.
pub(crate) fn take_changed(case: &str, files: &mut toml::Table) -> Result<Vec<ChangedExpectation>, CaseError> {
    let Some(entries) = files.remove("changed") else { return Ok(Vec::new()) };
    let entries: Vec<RawChanged> =
        entries.try_into().map_err(|source| CaseError::Files { case: case.into(), source: Box::new(source) })?;
    entries
        .into_iter()
        .map(|RawChanged { kind, name, direction, shown }| {
            let fits = match kind {
                GrewKind::App => !name.is_empty(),
                GrewKind::Folder => is_bundle_name(&name),
                GrewKind::Category => check_category(&name).is_ok(),
            };
            if fits {
                Ok(ChangedExpectation { kind, name, direction, shown })
            } else {
                Err(CaseError::ChangedName { case: case.into(), name })
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    mod negative {
        use crate::{CaseError, CaseFile};

        const FILE: &str = "feature = \"history\"\n[[earlier]]\nage = \"40d\"\n[[earlier]]\nage = \"3d\"\n\
                            [[case]]\nname = \"a folder\"\nkind = \"negative\"\n[[case.file]]\npath = \"home/a/b.bin\"\n\
                            [[case.changed]]\nkind = \"folder\"\nname = \"a\"\ndirection = \"grew\"\nshown = false\n";

        #[test]
        fn a_change_named_wrong_or_expected_without_an_earlier_scan_is_refused() {
            let path = CaseFile::parse(&FILE.replace("name = \"a\"", "name = \"a/b\"")).unwrap_err();
            let category = CaseFile::parse(&FILE.replace("kind = \"folder\"", "kind = \"category\"")).unwrap_err();
            let direction = CaseFile::parse(&FILE.replace("\"grew\"", "\"moved\"")).unwrap_err();
            let (_, case) = FILE.split_once("[[case]]").unwrap();
            let alone = CaseFile::parse(&format!("feature = \"history\"\n[[case]]{case}")).unwrap_err();

            assert!(matches!(path, CaseError::ChangedName { .. }), "{path}");
            assert!(matches!(category, CaseError::ChangedName { .. }), "{category}");
            assert!(matches!(direction, CaseError::Files { .. }), "{direction}");
            assert!(matches!(alone, CaseError::ChangedWithoutEarlier { .. }), "{alone}");
            assert!(CaseFile::parse(FILE).is_ok());
        }
    }
}
