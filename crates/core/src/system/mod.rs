//! What the app knows of the system, shared by every module: the installed and running apps, the projects the walk
//! found, and the small files a module's matches showed. The ports are implemented in `fresher-system`; the fakes are
//! in `fresher-testing`.

mod accounts;
mod apps;
mod facts;
mod finder;
mod ids;
mod installs;
mod projects;
mod property_list;
mod running;
mod small_file;
mod swap;
mod version;

pub use accounts::Accounts;
pub use apps::{InstalledApp, InstalledApps, InstalledList, LaunchAgent};
pub use facts::{SystemFacts, SystemPorts};
pub use finder::ProjectFinder;
pub use ids::{AppIdError, BundleId, TeamId, is_bundle_id_shaped};
pub use installs::{InstallRecords, Receipt, SystemVersion};
pub use projects::{Artifact, LastChange, Project, ProjectKind};
pub use property_list::{PROPERTY_LIST_LIMIT, PropertyList};
pub use running::{ProcessEntry, RunningApp, RunningApps, RunningSet, WorkingFolder};
pub use small_file::{ReaderFiles, SMALL_FILE_LIMIT, SmallFile, SmallFiles};
pub use swap::SwapUsage;
pub use version::{carrier, compare_versions};

#[cfg(test)]
pub(crate) use facts::nothing_known;

/// Why a fact of the system could not be gathered. Holds no path.
#[derive(Clone, Debug, thiserror::Error, PartialEq, Eq)]
#[error("the system could not be asked: {reason}")]
pub struct SystemError {
    pub reason: String,
}
