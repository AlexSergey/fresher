//! A scan point read back from the history. Its ids are texts: a category or an app of then may be unknown now.

use crate::{PointSize, SystemVersion, Timestamp};

/// What one earlier scan left, as far as a comparison needs it. A field an older version did not write is `None` or
/// empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PastPoint {
    /// The engine's clock at the scan's end.
    pub at: Timestamp,
    /// The version of macOS at the scan; `None` when it is not known.
    pub macos: Option<SystemVersion>,
    pub categories: Vec<PastCategory>,
    /// The categories that were looked for in full and held nothing.
    pub empty: Vec<PastEmpty>,
    pub apps: Vec<PastApp>,
    pub folders: Vec<PastFolder>,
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
