//! Points built from a few numbers, for the tests of the comparison and of the change.

use crate::{
    BundleId, ByteSize, CategoryIcon, CategoryId, ModuleId, PastApp, PastCategory, PastEmpty, PastFolder, PastPoint,
    PointApp, PointCategory, PointFolder, PointOutcome, PointRest, PointSize, ScanPoint, Timestamp,
};

pub(crate) const MB: u64 = 1_000_000;
pub(crate) const HOUR: u64 = 3_600;
pub(crate) const DAY: u64 = 24 * HOUR;
/// When the scan compared was made.
pub(crate) const NOW: u64 = 1_800_000_000;
pub(crate) const CACHES: &str = "demo.caches";
pub(crate) const APP: &str = "com.example.Recorder";

pub(crate) fn mb(size: u64) -> PointSize {
    PointSize { bytes: ByteSize::new(size * MB), partial: false }
}

pub(crate) fn partial(size: u64) -> PointSize {
    PointSize { partial: true, ..mb(size) }
}

pub(crate) fn now() -> ScanPoint {
    ScanPoint {
        at: Timestamp::from_secs(NOW),
        app_version: "0.5.0".into(),
        macos: None,
        outcome: PointOutcome::Completed,
        volume: None,
        categories: Vec::new(),
        empty: Vec::new(),
        modules: Vec::new(),
        apps: Vec::new(),
        folders: Vec::new(),
        rest: PointRest::default(),
    }
}

/// A point made `ago` seconds before [`NOW`], with nothing in it.
pub(crate) fn past(ago: u64) -> PastPoint {
    PastPoint {
        at: Timestamp::from_secs(NOW - ago),
        macos: None,
        outcome: PointOutcome::Completed,
        volume: None,
        categories: Vec::new(),
        empty: Vec::new(),
        apps: Vec::new(),
        folders: Vec::new(),
    }
}

pub(crate) fn then() -> PastPoint {
    past(DAY)
}

/// The point of then, the category `demo.caches` of revision 1 proven empty.
pub(crate) fn emptied_then() -> PastPoint {
    PastPoint { empty: vec![PastEmpty { id: CACHES.into(), revision: 1 }], ..then() }
}

/// The category `demo.caches` of revision 1 now.
pub(crate) fn category(size: PointSize, whole: PointSize) -> PointCategory {
    let module = ModuleId::new("demo").unwrap();
    PointCategory {
        id: CategoryId::new(module, CACHES).unwrap(),
        revision: 1,
        name: "Caches".into(),
        kind: CategoryIcon::Cache,
        module,
        size,
        whole,
        without: None,
    }
}

/// The category `demo.caches` of revision 1 then.
pub(crate) fn past_category(size: PointSize, whole: PointSize) -> PastCategory {
    PastCategory { id: CACHES.into(), revision: 1, size, whole: Some(whole), without: None }
}

/// The installed app now, its data `data`, its folders' names the number 5.
pub(crate) fn app(data: PointSize) -> PointApp {
    PointApp {
        id: BundleId::new(APP).unwrap(),
        name: "Recorder".into(),
        installed: true,
        size: mb(1),
        data,
        without: None,
        names: Some(5),
    }
}

/// The installed app then.
pub(crate) fn past_app(data: PointSize) -> PastApp {
    PastApp {
        id: APP.into(),
        name: "Recorder".into(),
        installed: true,
        size: mb(1),
        data: Some(data),
        without: None,
        names: Some(5),
    }
}

pub(crate) fn folder(name: &str, size: PointSize) -> PointFolder {
    PointFolder { name: name.into(), size, without: None }
}

pub(crate) fn past_folder(name: &str, size: PointSize) -> PastFolder {
    PastFolder { name: name.into(), size, without: None }
}
