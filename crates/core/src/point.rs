//! A scan point: the totals of one finished scan, kept so a later version can tell what grew. It holds no path.

use crate::{
    BundleId, ByteSize, CategoryIcon, CategoryId, ModuleGroup, ModuleId, PastPoint, SystemVersion, Timestamp,
    fingerprint,
};

/// How many of the largest apps a point keeps.
pub const TOP_APPS: usize = 30;
/// How many of the largest top-level folders of the home a point keeps.
pub const TOP_FOLDERS: usize = 20;
/// The ending of the folder macOS keeps an app's windows in.
const SAVED_STATE: &str = ".savedState";

/// The totals of one finished scan over the whole scope.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScanPoint {
    /// The engine's clock at the scan's end.
    pub at: Timestamp,
    /// The app's version, such as `0.3.0`.
    pub app_version: String,
    /// The version of macOS at the scan; `None` when it could not be read.
    pub macos: Option<SystemVersion>,
    pub outcome: PointOutcome,
    /// The home's volume; `None` when it could not be read.
    pub volume: Option<PointVolume>,
    /// Every category with something offered, or seen at all, in the registry's order.
    pub categories: Vec<PointCategory>,
    /// Every category that was looked for in full and holds nothing, in the registry's order. A category in neither
    /// list is unknown: not looked for, not in full, or ignored. None after a partial scan, which may have missed a
    /// folder.
    pub empty: Vec<PointEmpty>,
    /// Every module the scan ran, zero totals too.
    pub modules: Vec<PointModule>,
    /// The largest `TOP_APPS` apps, largest first.
    pub apps: Vec<PointApp>,
    /// The largest `TOP_FOLDERS` top-level folders of the home, largest first.
    pub folders: Vec<PointFolder>,
    /// The bytes of the apps and folders past the top counts.
    pub rest: PointRest,
}

/// How the scan ended; a stopped scan leaves no point.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PointOutcome {
    Completed,
    Partial,
}

/// The used, free and total bytes of the home's volume.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PointVolume {
    pub used: ByteSize,
    pub free: ByteSize,
    pub capacity: ByteSize,
}

/// A category's total, labelled with the name the scan showed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PointCategory {
    pub id: CategoryId,
    /// The category's catalogue version; compared only between points of the same revision.
    pub revision: u32,
    pub name: String,
    pub kind: CategoryIcon,
    pub module: ModuleId,
    /// What Clean up offers.
    pub size: PointSize,
    /// Everything the scan saw of the category: offered, held back, left out, not removable.
    pub whole: PointSize,
    /// A number made from the ignored paths that took findings out of it, and from the places passed over for lack of
    /// access that may hold some; `None` when there is neither.
    pub without: Option<u32>,
}

/// A category that was looked for in full and holds nothing: only a completed scan proves it, since a partial one may
/// have missed a folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PointEmpty {
    pub id: CategoryId,
    pub revision: u32,
}

/// A module's total, labelled with the name the scan showed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PointModule {
    pub id: ModuleId,
    pub name: String,
    pub group: ModuleGroup,
    pub size: PointSize,
}

/// An app's total, labelled with its display name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PointApp {
    pub id: BundleId,
    pub name: String,
    pub installed: bool,
    pub size: PointSize,
    /// The app's data folders in the home, whole, less what is ignored inside them.
    pub data: PointSize,
    /// A number made from what is ignored inside its data folders; `None` when nothing is.
    pub without: Option<u32>,
    /// A number made from the names of its data folders (`data_names`): with another one, the folders are not the
    /// same. `None` when it has none.
    pub names: Option<u32>,
}

/// The number a point keeps of the `names` of an app's data folders. Its saved window states are left out: one comes and
/// goes with each run of the app. `None` when no other is left.
pub fn data_names(names: impl IntoIterator<Item = String>) -> Option<u32> {
    fingerprint(&names.into_iter().filter(|name| !name.ends_with(SAVED_STATE)).collect())
}

/// A top-level folder of the home; the name is its own single name, never a path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PointFolder {
    pub name: String,
    pub size: PointSize,
    /// A number made from what is ignored inside it; `None` when nothing is.
    pub without: Option<u32>,
}

/// Allocated bytes, and whether they are not completely known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PointSize {
    pub bytes: ByteSize,
    pub partial: bool,
}

/// The bytes of the apps and folders that are past the top counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PointRest {
    pub apps: ByteSize,
    pub folders: ByteSize,
}

/// Keeps the scan points and reads them back. A write never changes the scan's outcome.
pub trait ScanPoints: Send + Sync {
    /// Adds one point to the history.
    fn append(&self, point: &ScanPoint) -> Result<(), PointsError>;

    /// The points kept, oldest first; none when there is no history yet. Read only at the end of a scan the user
    /// started, or for a screen the user opened.
    fn past(&self) -> Result<Vec<PastPoint>, PointsError>;
}

/// Why a point could not be written or the points read; none of the texts holds a path.
#[derive(Clone, Debug, thiserror::Error, PartialEq, Eq)]
pub enum PointsError {
    #[error("the point is too large to keep")]
    TooLarge,
    #[error("the points file was written by a newer version")]
    NewerVersion,
    #[error("the points file cannot be read")]
    Unreadable,
    #[error("the disk is full")]
    NoSpace,
    /// `reason` is a fixed phrase the caller chooses, such as "write failed"; never an error's text, which can hold a
    /// path.
    #[error("the points file failed: {reason}")]
    Failed { reason: &'static str },
}

#[cfg(test)]
mod tests {
    mod negative {
        use crate::{PointsError, data_names};

        #[test]
        fn a_saved_window_state_alone_gives_no_number_of_the_names() {
            assert_eq!(data_names(["com.example.Editor.savedState".to_owned()]), None);
        }

        #[test]
        fn an_error_text_holds_no_path() {
            let errors = [
                PointsError::TooLarge,
                PointsError::NewerVersion,
                PointsError::Unreadable,
                PointsError::NoSpace,
                PointsError::Failed { reason: "write failed" },
            ];

            for error in errors {
                assert!(!error.to_string().contains('/'), "{error}");
            }
        }
    }

    mod positive {
        use crate::{PointsError, TOP_APPS, TOP_FOLDERS, data_names};

        #[test]
        fn the_names_give_one_number_in_any_order_and_another_for_another_name() {
            let number = |names: &[&str]| data_names(names.iter().map(|&name| name.to_owned()));

            assert!(number(&["Editor"]).is_some());
            assert_eq!(number(&["Editor", "com.example.Editor"]), number(&["com.example.Editor", "Editor"]));
            assert_ne!(number(&["Editor"]), number(&["Editor", "com.example.Editor"]));
        }

        #[test]
        fn the_top_counts_are_thirty_apps_and_twenty_folders() {
            assert_eq!((TOP_APPS, TOP_FOLDERS), (30, 20));
        }

        #[test]
        fn a_failure_tells_its_reason() {
            let error = PointsError::Failed { reason: "rename failed" };

            assert_eq!(error.to_string(), "the points file failed: rename failed");
        }
    }
}
