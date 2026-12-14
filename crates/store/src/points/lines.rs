//! The points as the file holds them: a header line, then one JSON object per point.
//!
//! These forms are the file's own, separate from the core's point, so a change of a core type never changes the file.
//! A form is made from the core's point; it is read back as a form, because the core's ids are the registry's own.

use fresher_core::{CategoryIcon, FormatVersion, ModuleGroup, PointOutcome, PointSize, PointsError, ScanPoint};
use serde::{Deserialize, Serialize};

/// The `format` of the header line.
const FORMAT: &str = "scan-points";
/// The version of the points this build writes.
pub(super) const VERSION: FormatVersion = FormatVersion::new(1);

/// The first line of every points file.
#[derive(Debug, Serialize, Deserialize)]
struct Header {
    format: String,
    version: FormatVersion,
}

/// What a file is, by its first line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Found {
    /// No file, or an empty one: the header was never written.
    Missing,
    /// A points file of the version this build writes.
    Current,
    /// A points file of a newer version: never written, never renamed.
    Newer,
    /// Something else: moved aside before the points are written again.
    Broken,
    /// The file exists and cannot be opened or read.
    Unreadable,
}

/// What a first line says the file is. No older version exists: a version below this build's is broken.
pub(super) fn header_of(line: &[u8]) -> Found {
    match serde_json::from_slice::<Header>(line) {
        Ok(header) if header.format == FORMAT && header.version == VERSION => Found::Current,
        Ok(header) if header.format == FORMAT && header.version > VERSION => Found::Newer,
        _ => Found::Broken,
    }
}

/// The header line of this build, with its newline.
pub(super) fn header_line() -> Result<Vec<u8>, PointsError> {
    to_line(&Header { format: FORMAT.to_owned(), version: VERSION })
}

/// `value` as one line of the file: compact JSON (a newline inside a string is escaped) and a newline.
pub(super) fn to_line(value: &impl Serialize) -> Result<Vec<u8>, PointsError> {
    let mut line = serde_json::to_vec(value).map_err(|_| PointsError::Failed { reason: "encode failed" })?;
    line.push(b'\n');
    Ok(line)
}

/// One point as the file holds it, read back: its getters are in `view.rs`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredPoint {
    pub(super) at: u64,
    pub(super) app: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) macos: Option<String>,
    pub(super) outcome: OutcomeForm,
    pub(super) volume: Option<VolumeForm>,
    pub(super) categories: Vec<StoredCategory>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(super) empty: Vec<StoredEmpty>,
    pub(super) modules: Vec<StoredModule>,
    pub(super) apps: Vec<StoredApp>,
    pub(super) folders: Vec<StoredFolder>,
    pub(super) rest: RestForm,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct VolumeForm {
    pub(super) used: u64,
    pub(super) free: u64,
    pub(super) capacity: u64,
}

/// A category's total as the file holds it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredCategory {
    pub(super) id: String,
    pub(super) revision: u32,
    pub(super) name: String,
    pub(super) kind: IconForm,
    pub(super) module: String,
    pub(super) size: SizeForm,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) whole: Option<SizeForm>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) without: Option<u32>,
}

/// A category that was looked for in full and held nothing, as the file holds it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredEmpty {
    pub(super) id: String,
    pub(super) revision: u32,
}

/// A module's total as the file holds it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredModule {
    pub(super) id: String,
    pub(super) name: String,
    pub(super) group: GroupForm,
    pub(super) size: SizeForm,
}

/// An app's total as the file holds it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredApp {
    pub(super) id: String,
    pub(super) name: String,
    pub(super) installed: bool,
    pub(super) size: SizeForm,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) data: Option<SizeForm>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) without: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) names: Option<u32>,
}

/// A top-level folder of the home as the file holds it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoredFolder {
    pub(super) name: String,
    pub(super) size: SizeForm,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) without: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct SizeForm {
    pub(super) bytes: u64,
    pub(super) partial: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct RestForm {
    pub(super) apps: u64,
    pub(super) folders: u64,
}

/// A field-less enum of the core mirrored by one of the file, with both conversions; the matches are exhaustive, so a
/// new variant in the core does not compile until the file has its form.
macro_rules! mirror {
    ($form:ident, $core:ident { $($variant:ident),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub(super) enum $form {
            $($variant),+
        }

        impl From<$core> for $form {
            fn from(value: $core) -> Self {
                match value {
                    $($core::$variant => Self::$variant),+
                }
            }
        }

        impl From<$form> for $core {
            fn from(value: $form) -> Self {
                match value {
                    $($form::$variant => Self::$variant),+
                }
            }
        }
    };
}

mirror!(OutcomeForm, PointOutcome { Completed, Partial });
mirror!(GroupForm, ModuleGroup { System, Apps, Files, Development, Debug });
mirror!(
    IconForm,
    CategoryIcon {
        Cache,
        Build,
        Download,
        Project,
        Toolchain,
        Log,
        Temporary,
        App,
        Model,
        Editor,
        Browser,
        Device,
        Archive,
        Generic
    }
);

impl SizeForm {
    const fn new(size: PointSize) -> Self {
        Self { bytes: size.bytes.bytes(), partial: size.partial }
    }
}

impl StoredPoint {
    pub(super) fn new(point: &ScanPoint) -> Self {
        Self {
            at: point.at.secs(),
            app: point.app_version.clone(),
            macos: point.macos.map(|version| version.to_string()),
            outcome: point.outcome.into(),
            volume: point.volume.map(|volume| VolumeForm {
                used: volume.used.bytes(),
                free: volume.free.bytes(),
                capacity: volume.capacity.bytes(),
            }),
            categories: point
                .categories
                .iter()
                .map(|category| StoredCategory {
                    id: category.id.as_str().to_owned(),
                    revision: category.revision,
                    name: category.name.clone(),
                    kind: category.kind.into(),
                    module: category.module.as_str().to_owned(),
                    size: SizeForm::new(category.size),
                    whole: Some(SizeForm::new(category.whole)),
                    without: category.without,
                })
                .collect(),
            empty: point
                .empty
                .iter()
                .map(|empty| StoredEmpty { id: empty.id.as_str().to_owned(), revision: empty.revision })
                .collect(),
            modules: point
                .modules
                .iter()
                .map(|module| StoredModule {
                    id: module.id.as_str().to_owned(),
                    name: module.name.clone(),
                    group: module.group.into(),
                    size: SizeForm::new(module.size),
                })
                .collect(),
            apps: point
                .apps
                .iter()
                .map(|app| StoredApp {
                    id: app.id.as_str().to_owned(),
                    name: app.name.clone(),
                    installed: app.installed,
                    size: SizeForm::new(app.size),
                    data: Some(SizeForm::new(app.data)),
                    without: app.without,
                    names: app.names,
                })
                .collect(),
            folders: point
                .folders
                .iter()
                .map(|folder| StoredFolder {
                    name: folder.name.clone(),
                    size: SizeForm::new(folder.size),
                    without: folder.without,
                })
                .collect(),
            rest: RestForm { apps: point.rest.apps.bytes(), folders: point.rest.folders.bytes() },
        }
    }
}
