//! An earlier scan of a sandbox: the `[earlier]` header of a case file, written as one scan point before the app
//! starts, and what the first overview after the scan must say grew since it (`[[case.grew]]`).

use std::fs;
use std::io::ErrorKind;
use std::time::SystemTime;

use fresher_core::{
    BundleId, ByteSize, CategoryDescriptor, CategoryIcon, PointApp, PointCategory, PointFolder, PointOutcome,
    PointRest, PointSize, ScanPoint, ScanPoints as _, SystemVersion, Timestamp, data_names,
};
use fresher_store::{DataFolder, FileScanPoints};
use fresher_testing::time_at_age;
use serde::Deserialize;

use crate::case::{category_id, check_category, is_bundle_name, leak};
use crate::{CaseError, Sandbox, SandboxError};

/// The history's file in the data folder: one that is there is never written again.
const POINTS: &str = "points.jsonl";
/// The version of the app that made the earlier scan.
const APP_VERSION: &str = "0.4.0";

/// The scan a case file's sandbox already has in its history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Earlier {
    /// Before the sandbox's moment, in the words of a file's `age`.
    age: String,
    macos: Option<SystemVersion>,
    apps: Vec<PointApp>,
    folders: Vec<PointFolder>,
    categories: Vec<EarlierCategory>,
}

/// A category of the earlier scan, its id checked and not kept yet.
#[derive(Clone, Debug, PartialEq, Eq)]
struct EarlierCategory {
    id: String,
    revision: u32,
    size: PointSize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RawEarlier {
    age: String,
    macos: Option<String>,
    #[serde(default, rename = "app")]
    apps: Vec<RawApp>,
    #[serde(default, rename = "folder")]
    folders: Vec<RawFolder>,
    #[serde(default, rename = "category")]
    categories: Vec<RawCategory>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawApp {
    id: String,
    name: String,
    /// The names of its data folders then: the app compares only while they are the same.
    folders: Vec<String>,
    bytes: u64,
    #[serde(default)]
    partial: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawFolder {
    name: String,
    bytes: u64,
    #[serde(default)]
    partial: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCategory {
    id: String,
    bytes: u64,
    #[serde(default)]
    partial: bool,
    #[serde(default = "first_revision")]
    revision: u32,
}

const fn first_revision() -> u32 {
    1
}

const fn size(bytes: u64, partial: bool) -> PointSize {
    PointSize { bytes: ByteSize::new(bytes), partial }
}

impl Earlier {
    /// Checks the header: an age before the sandbox's moment, a version, ids the core takes, plain single names.
    pub(crate) fn from_raw(raw: RawEarlier) -> Result<Self, CaseError> {
        let moment = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1 << 40);
        if time_at_age(&raw.age, moment).is_none_or(|at| at >= moment) {
            return Err(CaseError::EarlierAge { age: raw.age });
        }
        let macos =
            raw.macos.map(|value| SystemVersion::parse(&value).ok_or(CaseError::EarlierMacos { value })).transpose()?;
        let apps = raw.apps.into_iter().map(app).collect::<Result<_, _>>()?;
        let folders = raw
            .folders
            .into_iter()
            .map(|folder| {
                let name = plain_name(folder.name)?;
                Ok(PointFolder { name, size: size(folder.bytes, folder.partial), without: None })
            })
            .collect::<Result<_, CaseError>>()?;
        let categories = raw
            .categories
            .into_iter()
            .map(|category| {
                check_category(&category.id)
                    .map_err(|source| CaseError::EarlierCategory { category: category.id.clone(), source })?;
                let size = size(category.bytes, category.partial);
                Ok(EarlierCategory { id: category.id, revision: category.revision, size })
            })
            .collect::<Result<_, CaseError>>()?;
        Ok(Self { age: raw.age, macos, apps, folders, categories })
    }

    /// Checks the categories against the modules': each exists and has the revision the header gives it.
    pub(crate) fn check(&self, categories: &[CategoryDescriptor]) -> Result<(), CaseError> {
        for EarlierCategory { id, revision, .. } in &self.categories {
            let known = categories.iter().find(|descriptor| descriptor.id().as_str() == id);
            if known.is_none_or(|descriptor| descriptor.revision() != *revision) {
                return Err(CaseError::EarlierUnknownCategory { category: id.clone(), revision: *revision });
            }
        }
        Ok(())
    }

    /// When the earlier scan was made, for a sandbox made at `now`.
    pub(crate) fn at(&self, now: SystemTime) -> Timestamp {
        Timestamp::from_system_time(time_at_age(&self.age, now).unwrap_or(now))
    }

    /// macOS's version at the earlier scan, when the header states one.
    pub(crate) const fn macos(&self) -> Option<SystemVersion> {
        self.macos
    }

    /// The earlier scan as a point: completed, nothing ignored, no volume and no module.
    fn point(&self, now: SystemTime) -> Result<ScanPoint, CaseError> {
        let categories = self
            .categories
            .iter()
            .map(|EarlierCategory { id: text, revision, size }| {
                let id = category_id(leak(text.clone()))
                    .map_err(|source| CaseError::EarlierCategory { category: text.clone(), source })?;
                Ok(PointCategory {
                    id,
                    revision: *revision,
                    name: text.clone(),
                    kind: CategoryIcon::Generic,
                    module: id.module(),
                    size: *size,
                    whole: *size,
                    without: None,
                })
            })
            .collect::<Result<_, CaseError>>()?;
        Ok(ScanPoint {
            at: self.at(now),
            app_version: APP_VERSION.to_owned(),
            macos: self.macos,
            outcome: PointOutcome::Completed,
            volume: None,
            categories,
            empty: Vec::new(),
            modules: Vec::new(),
            apps: self.apps.clone(),
            folders: self.folders.clone(),
            rest: PointRest::default(),
        })
    }

    /// Writes the point as the history of `sandbox`, unless it has one: a sandbox opened again keeps its own.
    pub(crate) fn write(&self, sandbox: &Sandbox, now: SystemTime) -> Result<(), SandboxError> {
        let path = sandbox.data_folder().join(POINTS);
        match fs::symlink_metadata(&path) {
            Ok(_) => return Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(source) => return Err(SandboxError::Io { path, source }),
        }
        let point = self.point(now).map_err(|source| SandboxError::Case { source })?;
        let refused = |reason: String| SandboxError::History { reason };
        let folder = DataFolder::open(sandbox.data_folder()).map_err(|error| refused(error.to_string()))?;
        FileScanPoints::new(&folder).append(&point).map_err(|error| refused(error.to_string()))
    }
}

fn app(raw: RawApp) -> Result<PointApp, CaseError> {
    let id = BundleId::new(raw.id.as_str()).map_err(|_| CaseError::EarlierApp { id: raw.id })?;
    let folders = raw.folders.into_iter().map(plain_name).collect::<Result<Vec<_>, _>>()?;
    let data = size(raw.bytes, raw.partial);
    Ok(PointApp { id, name: raw.name, installed: true, size: data, data, without: None, names: data_names(folders) })
}

/// `name` when it is one plain name; a path is refused.
fn plain_name(name: String) -> Result<String, CaseError> {
    if is_bundle_name(&name) { Ok(name) } else { Err(CaseError::EarlierFolder { name }) }
}

/// What a case expects the first overview after the scan to say of something's growth.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GrewExpectation {
    kind: GrewKind,
    name: String,
    shown: bool,
}

/// What is expected to have grown, or not to be told.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GrewKind {
    /// An app, by its display name.
    App,
    /// A top-level folder of the home, by its name.
    Folder,
    /// A category, by its id.
    Category,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawGrew {
    kind: GrewKind,
    name: String,
    shown: bool,
}

impl GrewExpectation {
    /// What it is.
    pub const fn kind(&self) -> GrewKind {
        self.kind
    }

    /// The app's or the folder's name, or the category's id.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Whether its growth is told.
    pub const fn shown(&self) -> bool {
        self.shown
    }
}

/// Removes `[[case.grew]]` from the case's files and checks each: a category's name is a category id, a folder's one
/// plain name.
pub(crate) fn take_grew(case: &str, files: &mut toml::Table) -> Result<Vec<GrewExpectation>, CaseError> {
    let Some(entries) = files.remove("grew") else { return Ok(Vec::new()) };
    let entries: Vec<RawGrew> =
        entries.try_into().map_err(|source| CaseError::Files { case: case.into(), source: Box::new(source) })?;
    entries
        .into_iter()
        .map(|RawGrew { kind, name, shown }| {
            let fits = match kind {
                GrewKind::App => !name.is_empty(),
                GrewKind::Folder => is_bundle_name(&name),
                GrewKind::Category => check_category(&name).is_ok(),
            };
            if fits {
                Ok(GrewExpectation { kind, name, shown })
            } else {
                Err(CaseError::GrewName { case: case.into(), name })
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::MetadataExt as _;
    use std::path::Path;
    use std::time::{Duration, SystemTime};

    use fresher_core::{PastPoint, Protection, ScanPoints as _};
    use fresher_store::{DataFolder, FileScanPoints};
    use fresher_testing::FIXTURE_NOW;

    use crate::{CaseError, CaseFile, generate};

    const EARLIER: &str = r#"
feature = "growth"

[earlier]
age = "8d"
macos = "27.1"

[[earlier.app]]
id = "com.example.Recorder"
name = "Recorder"
folders = ["com.example.Recorder"]
bytes = 1000000

[[earlier.folder]]
name = "Recordings"
bytes = 2000000
partial = true

[[earlier.category]]
id = "trial.caches"
bytes = 3000000

[[case]]
name = "a folder that grew"
kind = "negative"
[[case.file]]
path = "home/Recordings/session.bin"
[[case.grew]]
kind = "folder"
name = "Recordings"
shown = false
"#;

    fn refused(from: &str, to: &str) -> CaseError {
        assert!(EARLIER.contains(from), "{from}");
        CaseFile::parse(&EARLIER.replacen(from, to, 1)).unwrap_err()
    }

    fn now() -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(FIXTURE_NOW)
    }

    fn run(text: &str, into: &Path, now: SystemTime) {
        let user = fs::metadata(std::env::temp_dir()).unwrap().uid();
        generate(&[CaseFile::parse(text).unwrap()], into, now, &Protection::default(), user).unwrap();
    }

    fn past(sandbox: &Path) -> Vec<PastPoint> {
        FileScanPoints::new(&DataFolder::open(sandbox.join(".fresher-data")).unwrap()).past().unwrap()
    }

    mod negative {
        use std::time::Duration;

        use fresher_core::{CategoryDescriptor, CategoryId, DangerLevel, ModuleId};

        use super::{EARLIER, now, past, refused, run};
        use crate::{CaseError, CaseFile};

        #[test]
        fn an_earlier_scan_with_an_unknown_key_is_refused() {
            for (from, to) in [
                ("age = \"8d\"", "age = \"8d\"\nvolume = 1"),
                ("name = \"Recorder\"", "name = \"Recorder\"\nsize = 1"),
                ("partial = true", "partly = true"),
                ("bytes = 3000000", "bytes = 3000000\nwhole = 1"),
                ("shown = false", "shown = false\nby = 1"),
            ] {
                let error = refused(from, to);

                assert!(matches!(error, CaseError::Parse { .. } | CaseError::Files { .. }), "{to}: {error}");
            }
        }

        #[test]
        fn an_earlier_folder_that_is_a_path_is_refused() {
            for name in ["Recordings/old", "/Recordings", "..", ""] {
                let error = refused("name = \"Recordings\"\nbytes", &format!("name = \"{name}\"\nbytes"));

                assert!(matches!(&error, CaseError::EarlierFolder { name: found } if found == name), "{error}");
            }
            let error = refused("folders = [\"com", "folders = [\"Library/Caches/com");
            assert!(matches!(error, CaseError::EarlierFolder { .. }), "{error}");
        }

        #[test]
        fn an_age_that_is_none_or_not_in_the_past_is_refused() {
            for age in ["soon", "0d", "-2d", ""] {
                let error = refused("\"8d\"", &format!("\"{age}\""));

                assert!(matches!(&error, CaseError::EarlierAge { age: found } if found == age), "{error}");
            }
        }

        #[test]
        fn an_id_or_a_version_the_core_refuses_is_refused() {
            let app = refused("id = \"com.example.Recorder\"", "id = \"../x\"");
            let category = refused("id = \"trial.caches\"", "id = \"trial\"");
            let macos = refused("\"27.1\"", "\"new\"");

            assert!(matches!(app, CaseError::EarlierApp { .. }), "{app}");
            assert!(matches!(category, CaseError::EarlierCategory { .. }), "{category}");
            assert!(matches!(macos, CaseError::EarlierMacos { .. }), "{macos}");
        }

        #[test]
        fn a_growth_named_wrong_or_expected_without_an_earlier_scan_is_refused() {
            let path = refused("name = \"Recordings\"\nshown", "name = \"a/b\"\nshown");
            let category = refused("kind = \"folder\"", "kind = \"category\"");
            let (feature, _) = EARLIER.split_once("[earlier]").unwrap();
            let (_, case) = EARLIER.split_once("[[case]]").unwrap();
            let alone = CaseFile::parse(&format!("{feature}[[case]]{case}")).unwrap_err();

            assert!(matches!(path, CaseError::GrewName { .. }), "{path}");
            assert!(matches!(category, CaseError::GrewName { .. }), "{category}");
            assert!(matches!(alone, CaseError::GrewWithoutEarlier { .. }), "{alone}");
        }

        #[test]
        fn a_category_the_modules_lack_or_of_another_revision_does_not_fit() {
            let file = CaseFile::parse(EARLIER).unwrap();
            let id = CategoryId::new(ModuleId::new("trial").unwrap(), "trial.caches").unwrap();
            let category = CategoryDescriptor::new(id, DangerLevel::Low);

            assert!(file.check(std::slice::from_ref(&category), &[]).is_ok());
            for known in [vec![], vec![category.with_revision(2)]] {
                let error = file.check(&known, &[]).unwrap_err();

                assert!(matches!(error, CaseError::EarlierUnknownCategory { .. }), "{error}");
            }
        }

        #[test]
        fn a_history_that_is_there_is_not_written_again() {
            let folder = tempfile::tempdir().unwrap();
            run(EARLIER, folder.path(), now());
            let before = past(folder.path());

            run(EARLIER, folder.path(), now() + Duration::from_hours(24));

            assert_eq!(before.len(), 1);
            assert_eq!(past(folder.path()), before);
        }

        #[test]
        fn a_file_without_an_earlier_scan_writes_no_history() {
            let folder = tempfile::tempdir().unwrap();

            run("feature = \"growth\"\n", folder.path(), now());

            assert!(!folder.path().join(".fresher-data/points.jsonl").exists());
        }
    }

    mod positive {
        use fresher_core::{ByteSize, PointSize, data_names};
        use fresher_testing::FIXTURE_NOW;

        use super::{EARLIER, now, past, run};

        #[test]
        fn the_earlier_scan_is_dated_before_the_sandboxs_moment() {
            let folder = tempfile::tempdir().unwrap();

            run(EARLIER, folder.path(), now());

            let points = past(folder.path());
            assert_eq!(points.len(), 1);
            assert_eq!(points[0].at.secs(), FIXTURE_NOW - 8 * 86_400);
            assert_eq!(points[0].macos.map(|version| version.to_string()).as_deref(), Some("27.1"));
        }

        #[test]
        fn the_earlier_scan_holds_what_the_header_states() {
            let folder = tempfile::tempdir().unwrap();

            run(EARLIER, folder.path(), now());

            let point = past(folder.path()).remove(0);
            let size = |bytes, partial| PointSize { bytes: ByteSize::new(bytes), partial };
            let app = &point.apps[0];
            assert_eq!((app.id.as_str(), app.installed), ("com.example.Recorder", true));
            assert_eq!((app.data, app.without), (Some(size(1_000_000, false)), None));
            assert_eq!(app.names, data_names(["com.example.Recorder".to_owned()]));
            assert_eq!((point.folders[0].name.as_str(), point.folders[0].size), ("Recordings", size(2_000_000, true)));
            let category = &point.categories[0];
            assert_eq!((category.id.as_str(), category.revision), ("trial.caches", 1));
            assert_eq!((category.size, category.whole), (size(3_000_000, false), Some(size(3_000_000, false))));
        }
    }
}
