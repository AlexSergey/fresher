//! Scans built from a few numbers, for the tests of the timeline and of the comparison, over the points of growth's.

use super::{HistoryRules, ShownCategory};
use crate::growth::GrowthRules;
use crate::growth::test_points::{CACHES, MB, past, past_app, past_folder};
use crate::{
    ByteSize, CategoryIcon, CategoryId, DangerLevel, ModuleId, PastCategory, PastPoint, PointSize, PointVolume,
    SystemVersion,
};

/// The categories the registry knows, `demo.caches` among them.
pub(crate) const IDS: [&str; 14] = [
    CACHES, "demo.a", "demo.b", "demo.c", "demo.d", "demo.e", "demo.f", "demo.g", "demo.h", "demo.i", "demo.j",
    "demo.k", "demo.l", "demo.m",
];

pub(crate) const RULES: HistoryRules = HistoryRules::DEFAULT;
pub(crate) const GROWTH: GrowthRules = GrowthRules::DEFAULT;

/// Every category of [`IDS`], a cache of no danger.
pub(crate) fn shown(id: &str) -> Option<ShownCategory> {
    let id = *IDS.iter().find(|known| **known == id)?;
    let id = CategoryId::new(ModuleId::new("demo").unwrap(), id).unwrap();
    Some(ShownCategory { id, icon: CategoryIcon::Cache, danger: DangerLevel::Safe })
}

/// A disk of `capacity` MB of which `used` MB are used.
pub(crate) fn disk(used: u64, capacity: u64) -> PointVolume {
    PointVolume {
        used: ByteSize::new(used * MB),
        free: ByteSize::new((capacity - used) * MB),
        capacity: ByteSize::new(capacity * MB),
    }
}

/// The category `id` of revision 1, taking `whole`.
pub(crate) fn whole(id: &str, whole: PointSize) -> PastCategory {
    PastCategory { id: id.into(), revision: 1, size: whole, whole: Some(whole), without: None }
}

/// A point made `ago` seconds before `NOW` that lists `categories`.
pub(crate) fn listing(ago: u64, categories: Vec<PastCategory>) -> PastPoint {
    PastPoint { categories, ..past(ago) }
}

/// A point made `ago` seconds before `NOW` on a disk of 1 000 000 MB, `used` MB of it used.
pub(crate) fn on_disk(ago: u64, used: u64) -> PastPoint {
    PastPoint { volume: Some(disk(used, 1_000_000)), ..past(ago) }
}

pub(crate) fn version(major: u16, minor: u16) -> SystemVersion {
    SystemVersion { major, minor }
}

/// A point made `ago` seconds before `NOW` holding the top-level folder `name` of `size`.
pub(crate) fn folder_at(ago: u64, name: &str, size: PointSize) -> PastPoint {
    PastPoint { folders: vec![past_folder(name, size)], ..past(ago) }
}

/// A point made `ago` seconds before `NOW` holding growth's installed app, its data `data`.
pub(crate) fn app_at(ago: u64, data: PointSize) -> PastPoint {
    PastPoint { apps: vec![past_app(data)], ..past(ago) }
}
