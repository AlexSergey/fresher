//! The `device-backups` module: the iPhone and iPad backups Finder keeps in
//! `~/Library/Application Support/MobileSync/Backup`, one finding per backup folder.
//!
//! It reads only `Info.plist` of a backup (through the core, which hands over just the device's name, model and
//! backup date) and never reads anything else inside it: not `Manifest.plist`, whose presence is all it asks, not
//! `Status.plist`, not `Manifest.db`, not a backed-up file. A backup it cannot describe is not claimed. It never
//! claims `MobileSync` or `Backup` themselves, and logs no path, name or value. The name, model and date reach only a
//! finding's title and reason, which the cleanup journal keeps for a removed backup.

#![forbid(unsafe_code)]

mod decide;
mod description;
mod gathered;
mod report;

use std::path::Path;

use fresher_core::{
    Capability, CategoryDescriptor, CategoryIcon, CategoryId, Claim, DangerLevel, DaySetting, DescriptorError,
    FindingSink, IdError, Interest, InterestError, KnownFolder, LeftOutKind, Locales, Match, Module, ModuleContext,
    ModuleDescriptor, ModuleError, ModuleGroup, ModuleId, Need, Pattern, PropertyList, SettingError, SystemFacts,
    TextKey, TextKeyError, Timestamp,
};

use crate::decide::{Backup, Scan};
use crate::description::{Description, INFO_KEYS};
use crate::gathered::Gathered;
use crate::report::Report;

/// The module's one category.
const LOCAL_BACKUPS: &str = "device-backups.local-backups";

/// `device-backups.older-than-days`. Never fewer than 30 days: a backup is not offered the day after it was made.
const OLDER_THAN: DaySetting = DaySetting::new("older-than-days", 30, 3650, 30);

/// What is under `Application Support`: one folder per device's backup.
const BACKUPS: &str = "MobileSync/Backup/*";

/// The backup's description, the one file of a backup the module opens.
const INFO: &str = "Info.plist";

/// The backup's signature: its presence is all the module asks; it is never opened.
const MANIFEST: &str = "Manifest.plist";

/// The files of a backup the walk reports, so the module knows a backup is described without opening them.
const HELD: [&str; 2] = [INFO, MANIFEST];

/// The left-out reasons, each with its kind.
const REASONS: [(&str, LeftOutKind); 4] = [
    ("cannot-tell", LeftOutKind::NeedsStep),
    ("special", LeftOutKind::Kept),
    ("not-yours", LeftOutKind::NeedsAdministrator),
    ("recent", LeftOutKind::Recent),
];

/// Why the `device-backups` module could not be built (a bug in its own constants).
#[derive(Clone, Debug, thiserror::Error, PartialEq, Eq)]
pub enum DeviceBackupsError {
    #[error(transparent)]
    Id(#[from] IdError),
    #[error(transparent)]
    TextKey(#[from] TextKeyError),
    #[error(transparent)]
    Descriptor(#[from] DescriptorError),
    #[error(transparent)]
    Interest(#[from] InterestError),
    #[error(transparent)]
    Setting(#[from] SettingError),
}

/// The `device-backups` module.
#[derive(Debug)]
pub struct DeviceBackupsModule {
    descriptor: ModuleDescriptor,
    interests: Vec<Interest>,
    report: Report,
    /// The backup folders of the scan, waiting for its `finish`.
    gathered: Gathered,
}

impl DeviceBackupsModule {
    /// The module with its descriptor, its setting, its left-out reasons and its interest.
    ///
    /// # Errors
    ///
    /// A [`DeviceBackupsError`] when one of its own constants is invalid: a bug, which its tests catch.
    pub fn new() -> Result<Self, DeviceBackupsError> {
        let id = ModuleId::new("device-backups")?;
        let category = CategoryDescriptor::new(CategoryId::new(id, LOCAL_BACKUPS)?, DangerLevel::High)
            .with_icon(CategoryIcon::Device)
            .with_needs(vec![Need::sees_more(Capability::AllFiles)]);
        let locales = Locales { en: include_str!("../locales/en.json") };
        let settings = vec![OLDER_THAN.descriptor(id)?];
        let reasons = REASONS
            .into_iter()
            .map(|(reason, kind)| TextKey::new(format!("{id}.left-out.{reason}")).map(|key| (key, kind)))
            .collect::<Result<Vec<_>, _>>()?;
        let report = Report::new(id.as_str(), category.clone())?;
        let descriptor = ModuleDescriptor::new(id, ModuleGroup::Files, vec![category], settings, locales)?
            .with_problems(reasons.iter().map(|(key, _)| key.clone()).collect())?
            .with_kinds(reasons)?;
        let interest =
            Interest::new(Pattern::Under(KnownFolder::AppSupport, BACKUPS.into()), Claim::Whole, Vec::new())?
                .holding(HELD.map(str::to_owned).to_vec())?;
        Ok(Self { descriptor, interests: vec![interest], report, gathered: Gathered::default() })
    }
}

/// What the walk reported of the backup folder `matched`.
fn backup(matched: &Match) -> Backup {
    let holds = |name: &str| matched.holds.iter().any(|held| held == name);
    Backup { kind: matched.kind, holds_info: holds(INFO), holds_manifest: holds(MANIFEST), inside: matched.inside }
}

/// The description `Info.plist` of `folder` gives; `None` when it cannot be read or lacks a name, a model or a date.
/// A failure is logged by its reason only, never with a path, a name or a value.
fn describe(system: &SystemFacts, folder: &Path) -> Option<Description> {
    let failure = match system.property_list(folder, INFO, &INFO_KEYS) {
        PropertyList::Values(values) => match Description::from_values(&values) {
            Some(description) => return Some(description),
            None => "it lacks a name, a model or a backup date",
        },
        PropertyList::Missing => "it is missing",
        PropertyList::NotAFile => "it is not a regular file",
        PropertyList::TooLong => "it is too long",
        PropertyList::Malformed => "it is not a property list",
        PropertyList::Unreadable => "it cannot be read",
    };
    tracing::warn!(reason = failure, "a backup's description could not be read; the backup is left out");
    None
}

impl Module for DeviceBackupsModule {
    fn descriptor(&self) -> &ModuleDescriptor {
        &self.descriptor
    }

    fn interests(&self) -> &[Interest] {
        &self.interests
    }

    /// Keeps the backup folder for the scan's `finish`; nothing is read here.
    fn on_match(&self, matched: &Match, cx: &ModuleContext<'_>, _: &mut dyn FindingSink) -> Result<(), ModuleError> {
        self.gathered.add(cx.cancel(), matched.clone());
        Ok(())
    }

    /// Decides the backups of the scan in path order, each once: the rows that need no read first, then
    /// `Info.plist`, read only for a folder that passed them, then the time row.
    fn finish(&self, cx: &ModuleContext<'_>, out: &mut dyn FindingSink) -> Result<(), ModuleError> {
        let matches = self.gathered.take(cx.cancel());
        if matches.is_empty() {
            return Ok(());
        }
        let scan = Scan { now: Timestamp::from_system_time(cx.clock().now()), days: OLDER_THAN.days(cx.settings()) };
        for matched in &matches {
            if cx.cancel().is_cancelled() {
                return Err(ModuleError::Cancelled);
            }
            let inside = match decide::shape(&backup(matched)) {
                Ok(inside) => inside,
                Err(verdict) => {
                    self.report.tell(matched, verdict, None, out);
                    continue;
                }
            };
            let description = describe(cx.system(), &matched.path);
            let verdict = decide::time(&inside, description.as_ref(), &scan);
            self.report.tell(matched, verdict, description.as_ref(), out);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
