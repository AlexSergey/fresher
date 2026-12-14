//! The read-only view of the points read back: plain getters, no core ids, nothing to change.

use fresher_core::{
    ByteSize, CategoryIcon, ModuleGroup, PointOutcome, PointRest, PointSize, PointVolume, SystemVersion, Timestamp,
};

use super::lines::{SizeForm, StoredApp, StoredCategory, StoredEmpty, StoredFolder, StoredModule, StoredPoint};

impl SizeForm {
    pub(super) const fn size(self) -> PointSize {
        PointSize { bytes: ByteSize::new(self.bytes), partial: self.partial }
    }
}

impl StoredPoint {
    /// The engine's clock at the scan's end.
    pub const fn at(&self) -> Timestamp {
        Timestamp::from_secs(self.at)
    }

    /// The app's version, such as `0.3.0`.
    pub fn app_version(&self) -> &str {
        &self.app
    }

    /// The version of macOS at the scan; `None` when the line holds none or a text that is no version.
    pub fn macos(&self) -> Option<SystemVersion> {
        self.macos.as_deref().and_then(SystemVersion::parse)
    }

    pub fn outcome(&self) -> PointOutcome {
        self.outcome.into()
    }

    /// The home's volume; `None` when it could not be read.
    pub const fn volume(&self) -> Option<PointVolume> {
        match self.volume {
            Some(volume) => Some(PointVolume {
                used: ByteSize::new(volume.used),
                free: ByteSize::new(volume.free),
                capacity: ByteSize::new(volume.capacity),
            }),
            None => None,
        }
    }

    pub fn categories(&self) -> &[StoredCategory] {
        &self.categories
    }

    /// The categories that were looked for in full and held nothing; none in a line of an older version.
    pub fn empty(&self) -> &[StoredEmpty] {
        &self.empty
    }

    pub fn modules(&self) -> &[StoredModule] {
        &self.modules
    }

    pub fn apps(&self) -> &[StoredApp] {
        &self.apps
    }

    pub fn folders(&self) -> &[StoredFolder] {
        &self.folders
    }

    /// The bytes of the apps and folders past the top counts.
    pub const fn rest(&self) -> PointRest {
        PointRest { apps: ByteSize::new(self.rest.apps), folders: ByteSize::new(self.rest.folders) }
    }
}

impl StoredCategory {
    /// The category's id, such as `demo.caches`.
    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn revision(&self) -> u32 {
        self.revision
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn kind(&self) -> CategoryIcon {
        self.kind.into()
    }

    /// The module's id, such as `demo`.
    pub fn module(&self) -> &str {
        &self.module
    }

    /// What Clean up offered.
    pub const fn size(&self) -> PointSize {
        self.size.size()
    }

    /// Everything the scan saw of the category; `None` in a line of an older version.
    pub fn whole(&self) -> Option<PointSize> {
        self.whole.map(SizeForm::size)
    }

    /// The number of what was ignored in the category or passed over for lack of access; `None` when nothing was.
    pub const fn without(&self) -> Option<u32> {
        self.without
    }
}

impl StoredEmpty {
    /// The category's id, such as `demo.caches`.
    pub fn id(&self) -> &str {
        &self.id
    }

    pub const fn revision(&self) -> u32 {
        self.revision
    }
}

impl StoredModule {
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn group(&self) -> ModuleGroup {
        self.group.into()
    }

    pub const fn size(&self) -> PointSize {
        self.size.size()
    }
}

impl StoredApp {
    /// The app's bundle id, as the app writes it.
    pub fn id(&self) -> &str {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub const fn installed(&self) -> bool {
        self.installed
    }

    pub const fn size(&self) -> PointSize {
        self.size.size()
    }

    /// The app's data folders, whole; `None` in a line of an older version.
    pub fn data(&self) -> Option<PointSize> {
        self.data.map(SizeForm::size)
    }

    /// The number of what was ignored inside its data folders; `None` when nothing was.
    pub const fn without(&self) -> Option<u32> {
        self.without
    }

    /// The number of the names of its data folders; `None` when it had none, or in a line of an older version.
    pub const fn names(&self) -> Option<u32> {
        self.names
    }
}

impl StoredFolder {
    /// The folder's own single name, never a path.
    pub fn name(&self) -> &str {
        &self.name
    }

    pub const fn size(&self) -> PointSize {
        self.size.size()
    }

    /// The number of what was ignored inside it; `None` when nothing was.
    pub const fn without(&self) -> Option<u32> {
        self.without
    }
}
