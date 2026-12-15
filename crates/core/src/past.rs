//! A scan point read back from the history. Its ids are texts: a category or an app of then may be unknown now.

use crate::{PointOutcome, PointSize, PointVolume, ScanPoint, SystemVersion, Timestamp};

/// What one earlier scan left, as far as a comparison needs it. A field an older version did not write is `None` or
/// empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PastPoint {
    /// The engine's clock at the scan's end.
    pub at: Timestamp,
    /// The version of macOS at the scan; `None` when it is not known.
    pub macos: Option<SystemVersion>,
    /// How the scan ended.
    pub outcome: PointOutcome,
    /// The home's volume; `None` when the scan could not read it.
    pub volume: Option<PointVolume>,
    pub categories: Vec<PastCategory>,
    /// The categories that were looked for in full and held nothing.
    pub empty: Vec<PastEmpty>,
    pub apps: Vec<PastApp>,
    pub folders: Vec<PastFolder>,
}

impl PastPoint {
    /// Whether the point was written by 0.3 or 0.4: it lists a category or an app, and none of its categories has a
    /// `whole` and none of its apps a `data`. Such a point serves the used space and the folders only.
    pub fn is_older_form(&self) -> bool {
        let listed = !self.categories.is_empty() || !self.apps.is_empty();
        listed
            && self.categories.iter().all(|category| category.whole.is_none())
            && self.apps.iter().all(|app| app.data.is_none())
    }
}

/// A point just built, seen as a past one: ids become texts, every field a comparison reads is kept.
impl From<&ScanPoint> for PastPoint {
    fn from(point: &ScanPoint) -> Self {
        Self {
            at: point.at,
            macos: point.macos,
            outcome: point.outcome,
            volume: point.volume,
            categories: point
                .categories
                .iter()
                .map(|category| PastCategory {
                    id: category.id.as_str().into(),
                    revision: category.revision,
                    size: category.size,
                    whole: Some(category.whole),
                    without: category.without,
                })
                .collect(),
            empty: point
                .empty
                .iter()
                .map(|empty| PastEmpty { id: empty.id.as_str().into(), revision: empty.revision })
                .collect(),
            apps: point
                .apps
                .iter()
                .map(|app| PastApp {
                    id: app.id.as_str().into(),
                    name: app.name.clone(),
                    installed: app.installed,
                    size: app.size,
                    data: Some(app.data),
                    without: app.without,
                    names: app.names,
                })
                .collect(),
            folders: point
                .folders
                .iter()
                .map(|folder| PastFolder { name: folder.name.clone(), size: folder.size, without: folder.without })
                .collect(),
        }
    }
}

/// A category of a past point.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PastCategory {
    pub id: String,
    pub revision: u32,
    /// What Clean up offered.
    pub size: PointSize,
    /// Everything the scan saw of it; `None` in a point of an older version.
    pub whole: Option<PointSize>,
    /// The number of what was ignored in it or passed over for lack of access; `None` when nothing was.
    pub without: Option<u32>,
}

/// A category that was looked for in full and held nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PastEmpty {
    pub id: String,
    pub revision: u32,
}

/// An app of a past point.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PastApp {
    /// Its bundle id, as the app wrote it.
    pub id: String,
    /// Its display name at that scan.
    pub name: String,
    pub installed: bool,
    pub size: PointSize,
    /// Its data folders, whole; `None` in a point of an older version.
    pub data: Option<PointSize>,
    /// The number of what was ignored inside its data folders; `None` when nothing was.
    pub without: Option<u32>,
    /// The number of the names of its data folders; `None` when it had none, or in a point of an older version.
    pub names: Option<u32>,
}

/// A top-level folder of the home in a past point.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PastFolder {
    /// The folder's own single name, never a path.
    pub name: String,
    pub size: PointSize,
    /// The number of what was ignored inside it; `None` when nothing was.
    pub without: Option<u32>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        BundleId, ByteSize, CategoryIcon, CategoryId, ModuleId, PointApp, PointCategory, PointEmpty, PointFolder,
        PointRest,
    };

    fn size(bytes: u64) -> PointSize {
        PointSize { bytes: ByteSize::new(bytes), partial: false }
    }

    fn empty_point() -> PastPoint {
        PastPoint {
            at: Timestamp::from_secs(1),
            macos: None,
            outcome: PointOutcome::Completed,
            volume: None,
            categories: Vec::new(),
            empty: Vec::new(),
            apps: Vec::new(),
            folders: Vec::new(),
        }
    }

    fn category(whole: Option<PointSize>) -> PastCategory {
        PastCategory { id: "demo.caches".into(), revision: 1, size: size(1), whole, without: None }
    }

    fn app(data: Option<PointSize>) -> PastApp {
        PastApp {
            id: "com.example.Editor".into(),
            name: "Editor".into(),
            installed: true,
            size: size(1),
            data,
            without: None,
            names: None,
        }
    }

    mod negative {
        use super::*;

        #[test]
        fn an_empty_point_is_not_of_the_older_form() {
            assert!(!empty_point().is_older_form());
        }

        #[test]
        fn a_point_with_a_whole_is_not_of_the_older_form() {
            let point = PastPoint { categories: vec![category(Some(size(2)))], ..empty_point() };

            assert!(!point.is_older_form());
        }

        #[test]
        fn a_point_with_an_apps_data_is_not_of_the_older_form() {
            let point = PastPoint { apps: vec![app(Some(size(2)))], ..empty_point() };

            assert!(!point.is_older_form());
        }
    }

    mod positive {
        use super::*;

        #[test]
        fn a_point_without_whole_or_data_is_of_the_older_form() {
            let point = PastPoint { categories: vec![category(None)], apps: vec![app(None)], ..empty_point() };

            assert!(point.is_older_form());
        }

        #[test]
        fn a_scan_point_seen_as_past_keeps_every_field_a_comparison_reads() {
            let module = ModuleId::new("demo").unwrap();
            let volume = PointVolume { used: ByteSize::new(3), free: ByteSize::new(7), capacity: ByteSize::new(10) };
            let version = SystemVersion { major: 27, minor: 2 };
            let point = ScanPoint {
                at: Timestamp::from_secs(9),
                app_version: "0.5.0".into(),
                macos: Some(version),
                outcome: PointOutcome::Partial,
                volume: Some(volume),
                categories: vec![PointCategory {
                    id: CategoryId::new(module, "demo.caches").unwrap(),
                    revision: 2,
                    name: "Caches".into(),
                    kind: CategoryIcon::Cache,
                    module,
                    size: size(4),
                    whole: size(6),
                    without: Some(1),
                }],
                empty: vec![PointEmpty { id: CategoryId::new(module, "demo.logs").unwrap(), revision: 3 }],
                modules: Vec::new(),
                apps: vec![PointApp {
                    id: BundleId::new("com.example.Editor").unwrap(),
                    name: "Editor".into(),
                    installed: false,
                    size: size(5),
                    data: size(2),
                    without: Some(7),
                    names: Some(9),
                }],
                folders: vec![PointFolder { name: "Library".into(), size: size(8), without: Some(4) }],
                rest: PointRest::default(),
            };

            assert_eq!(
                PastPoint::from(&point),
                PastPoint {
                    at: Timestamp::from_secs(9),
                    macos: Some(version),
                    outcome: PointOutcome::Partial,
                    volume: Some(volume),
                    categories: vec![PastCategory {
                        id: "demo.caches".into(),
                        revision: 2,
                        size: size(4),
                        whole: Some(size(6)),
                        without: Some(1),
                    }],
                    empty: vec![PastEmpty { id: "demo.logs".into(), revision: 3 }],
                    apps: vec![PastApp {
                        id: "com.example.Editor".into(),
                        name: "Editor".into(),
                        installed: false,
                        size: size(5),
                        data: Some(size(2)),
                        without: Some(7),
                        names: Some(9),
                    }],
                    folders: vec![PastFolder { name: "Library".into(), size: size(8), without: Some(4) }],
                }
            );
        }
    }
}
