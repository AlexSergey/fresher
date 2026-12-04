//! The read-only view of the points read back: plain getters, no core ids, nothing to change.

use fresher_core::{ByteSize, CategoryIcon, ModuleGroup, PointOutcome, PointRest, PointSize, PointVolume, Timestamp};

use super::lines::{SizeForm, StoredApp, StoredCategory, StoredFolder, StoredModule, StoredPoint};

impl SizeForm {
    const fn size(self) -> PointSize {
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

    pub const fn size(&self) -> PointSize {
        self.size.size()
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
}

impl StoredFolder {
    /// The folder's own single name, never a path.
    pub fn name(&self) -> &str {
        &self.name
    }

    pub const fn size(&self) -> PointSize {
        self.size.size()
    }
}
