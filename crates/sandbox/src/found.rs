//! What History's findings of a sandbox with earlier scans must hold after the scan the user makes (`[[case.found]]`),
//! on History's tab Disk over time, Look at what keeps growing.

use serde::Deserialize;

use crate::CaseError;
use crate::GrewKind;
use crate::case::{check_category, is_bundle_name};

/// What a case expects History's findings to say of something.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoundExpectation {
    kind: GrewKind,
    name: String,
    pattern: FoundPattern,
    shown: bool,
}

/// Which pattern is expected to be found.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FoundPattern {
    /// It grew at every scan of the run.
    KeepsGrowing,
    /// It grew again after a cleanup.
    CameBack,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawFound {
    kind: GrewKind,
    name: String,
    pattern: FoundPattern,
    shown: bool,
}

impl FoundExpectation {
    /// What it is.
    pub const fn kind(&self) -> GrewKind {
        self.kind
    }

    /// The app's or the folder's name, or the category's id.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// The pattern it is found with, or not.
    pub const fn pattern(&self) -> FoundPattern {
        self.pattern
    }

    /// Whether History's findings tell it with that pattern.
    pub const fn shown(&self) -> bool {
        self.shown
    }
}

/// Removes `[[case.found]]` from the case's files and checks each: a category's name is a category id, a folder's one
/// plain name.
pub(crate) fn take_found(case: &str, files: &mut toml::Table) -> Result<Vec<FoundExpectation>, CaseError> {
    let Some(entries) = files.remove("found") else { return Ok(Vec::new()) };
    let entries: Vec<RawFound> =
        entries.try_into().map_err(|source| CaseError::Files { case: case.into(), source: Box::new(source) })?;
    entries
        .into_iter()
        .map(|RawFound { kind, name, pattern, shown }| {
            let fits = match kind {
                GrewKind::App => !name.is_empty(),
                GrewKind::Folder => is_bundle_name(&name),
                GrewKind::Category => check_category(&name).is_ok(),
            };
            if fits {
                Ok(FoundExpectation { kind, name, pattern, shown })
            } else {
                Err(CaseError::FoundName { case: case.into(), name })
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
                            [[case.found]]\nkind = \"folder\"\nname = \"a\"\npattern = \"keeps-growing\"\nshown = false\n";

        #[test]
        fn a_found_without_earlier_scans_is_refused() {
            let (_, case) = FILE.split_once("[[case]]").unwrap();

            let alone = CaseFile::parse(&format!("feature = \"history\"\n[[case]]{case}")).unwrap_err();

            assert!(matches!(&alone, CaseError::FoundWithoutEarlier { case } if case == "a folder"), "{alone}");
            assert!(CaseFile::parse(FILE).is_ok());
        }

        #[test]
        fn a_found_named_wrong_or_of_an_unknown_pattern_is_refused() {
            let path = CaseFile::parse(&FILE.replace("name = \"a\"", "name = \"a/b\"")).unwrap_err();
            let category = CaseFile::parse(&FILE.replace("kind = \"folder\"", "kind = \"category\"")).unwrap_err();
            let pattern = CaseFile::parse(&FILE.replace("\"keeps-growing\"", "\"shrank\"")).unwrap_err();
            let key = CaseFile::parse(&FILE.replace("shown = false", "shown = false\nby = 1")).unwrap_err();

            assert!(matches!(path, CaseError::FoundName { .. }), "{path}");
            assert!(matches!(category, CaseError::FoundName { .. }), "{category}");
            assert!(matches!(pattern, CaseError::Files { .. }), "{pattern}");
            assert!(matches!(key, CaseError::Files { .. }), "{key}");
        }
    }
}
