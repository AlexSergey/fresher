//! The cleanups a sandbox's journal already holds (`[[cleaned]]`): each written, before the app starts, as the real
//! journal records a cleanup to the Trash of one item that is no longer there, so History can tell what came back after
//! it. The item never reached the sandbox's Trash: it cannot be put back.

use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::time::SystemTime;

use fresher_core::{
    ActionKind, BeginRecord, ByteSize, CategoryDescriptor, CleanupJournal as _, DangerLevel, EndRecord, Ended,
    ItemRecord, JournalItem, Method, RecordedOutcome, Sizes, Text, TextKey, Timestamp,
};
use fresher_store::{DataFolder, FileCleanupJournal};
use fresher_testing::time_at_age;
use serde::Deserialize;

use crate::case::check_category;
use crate::earlier::moment;
use crate::{CaseError, Sandbox, SandboxError};

/// The journal's file in the data folder: one that is there is never written again.
const JOURNAL: &str = "cleanups.jsonl";
/// The item each cleanup removed, in the sandbox's home: a cache that is not there.
const ITEM: [&str; 3] = ["Library", "Caches", "com.example.Cleaned"];
/// The finding's identity of the item within its module.
const KEY: &str = "sandbox-cleaned";
/// Why the item was claimed: the made-up finding's reason, as the store's journal tests build it.
const REASON: &str = "demo.finding.reason";
/// The danger of the item: its category's in the registry, which [`Cleaned::check`] holds it to.
const DANGER: DangerLevel = DangerLevel::Low;

/// A cleanup the sandbox's journal already holds: one item of `category`, of `bytes`, moved to the Trash at `age`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cleaned {
    /// Before the sandbox's moment, in the words of a file's `age`.
    age: String,
    category: String,
    bytes: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RawCleaned {
    age: String,
    category: String,
    bytes: u64,
}

/// Reads a case file's `[[cleaned]]`, each checked, oldest first; two of the same age are refused.
pub(crate) fn cleanups(raw: Vec<RawCleaned>) -> Result<Vec<Cleaned>, CaseError> {
    let mut cleaned = raw.into_iter().map(Cleaned::from_raw).collect::<Result<Vec<_>, _>>()?;
    cleaned.sort_by_key(|cleanup| cleanup.at(moment()));
    if let Some(twice) = cleaned.windows(2).find(|pair| pair[0].at(moment()) == pair[1].at(moment())) {
        return Err(CaseError::CleanedAgeTwice { age: twice[1].age.clone() });
    }
    Ok(cleaned)
}

impl Cleaned {
    fn from_raw(raw: RawCleaned) -> Result<Self, CaseError> {
        let moment = moment();
        if time_at_age(&raw.age, moment).is_none_or(|at| at >= moment) {
            return Err(CaseError::CleanedAge { age: raw.age });
        }
        check_category(&raw.category)
            .map_err(|source| CaseError::CleanedCategory { category: raw.category.clone(), source })?;
        Ok(Self { age: raw.age, category: raw.category, bytes: raw.bytes })
    }

    /// Checks the category against the modules': it exists, at the danger its journal item takes.
    pub(crate) fn check(&self, categories: &[CategoryDescriptor]) -> Result<(), CaseError> {
        let known = categories.iter().find(|descriptor| descriptor.id().as_str() == self.category);
        if known.is_none_or(|descriptor| descriptor.danger() != DANGER) {
            return Err(CaseError::CleanedUnknownCategory { category: self.category.clone() });
        }
        Ok(())
    }

    /// When the cleanup began, for a sandbox made at `now`.
    pub fn at(&self, now: SystemTime) -> Timestamp {
        Timestamp::from_system_time(time_at_age(&self.age, now).unwrap_or(now))
    }

    /// The category it removed.
    pub fn category(&self) -> &str {
        &self.category
    }

    /// What it removed of the category.
    pub const fn bytes(&self) -> u64 {
        self.bytes
    }

    /// The journal's records of the cleanup: its begin, its item moved, its end, at its time.
    fn records(&self, sandbox: &Sandbox, now: SystemTime) -> Result<BeginRecord, SandboxError> {
        let reason = TextKey::new(REASON).map_err(|error| SandboxError::Journal { reason: error.to_string() })?;
        let home = sandbox.home();
        let size = ByteSize::new(self.bytes);
        let item = JournalItem {
            index: 0,
            path: Some(ITEM.iter().fold(home.clone(), |path, part| path.join(part))),
            identity: None,
            more: Vec::new(),
            action: ActionKind::Remove,
            category: self.category.clone(),
            key: KEY.to_owned(),
            reason: Text::new(reason),
            danger: DANGER,
            sizes: Sizes::complete(size, size),
        };
        Ok(BeginRecord {
            at: self.at(now),
            method: Method::Trash,
            roots: vec![home],
            space: Vec::new(),
            items: vec![item],
        })
    }
}

/// Writes `cleaned` (oldest first) into the journal of `sandbox`, unless it has one: a sandbox opened again keeps its
/// own. Each is a cleanup to the Trash of one item, moved and not trashed anywhere, that completed.
pub(crate) fn write_journal(cleaned: &[Cleaned], sandbox: &Sandbox, now: SystemTime) -> Result<(), SandboxError> {
    if cleaned.is_empty() {
        return Ok(());
    }
    let path: PathBuf = sandbox.data_folder().join(JOURNAL);
    match fs::symlink_metadata(&path) {
        Ok(_) => return Ok(()),
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(source) => return Err(SandboxError::Io { path, source }),
    }
    let refused = |reason: String| SandboxError::Journal { reason };
    let folder = DataFolder::open(sandbox.data_folder()).map_err(|error| refused(error.to_string()))?;
    let journal = FileCleanupJournal::open(&folder);
    for cleanup in cleaned {
        let begin = cleanup.records(sandbox, now)?;
        let at = begin.at;
        let id = journal.begin(&begin).map_err(|error| refused(error.to_string()))?;
        let moved =
            ItemRecord { cleanup: id, index: 0, outcome: RecordedOutcome::Moved, trashed: Vec::new(), went: None };
        journal.item(&moved).map_err(|error| refused(error.to_string()))?;
        let end = EndRecord { cleanup: id, at, ended: Ended::Completed, space: Vec::new() };
        journal.end(&end).map_err(|error| refused(error.to_string()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::MetadataExt as _;
    use std::path::{Path, PathBuf};
    use std::time::{Duration, SystemTime};

    use fresher_core::{CleanupJournal as _, Protection, RecordedCleanup, Timestamp};
    use fresher_store::{DataFolder, FileCleanupJournal};
    use fresher_testing::{FIXTURE_NOW, FakeVolumes};

    use crate::{CaseError, CaseFile, generate};

    /// Two earlier scans and two cleanups, listed out of order.
    const CLEANED: &str = r#"
feature = "history"

[[earlier]]
age = "40d"

[[earlier]]
age = "3d"

[[cleaned]]
age = "10d"
category = "trial.logs"
bytes = 5000000

[[cleaned]]
age = "20d"
category = "trial.caches"
bytes = 2000000000
"#;

    fn now() -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(FIXTURE_NOW)
    }

    fn refused(from: &str, to: &str) -> CaseError {
        assert!(CLEANED.contains(from), "{from}");
        CaseFile::parse(&CLEANED.replacen(from, to, 1)).unwrap_err()
    }

    /// Generates `text` into `into`: the sandbox's home.
    fn run(text: &str, into: &Path, now: SystemTime) -> PathBuf {
        let user = fs::metadata(std::env::temp_dir()).unwrap().uid();
        let file = CaseFile::parse(text).unwrap();
        let generated = generate(&[file], into, now, &Protection::default(), user, &FakeVolumes::default()).unwrap();
        generated.sandbox.home()
    }

    fn journal(sandbox: &Path) -> Vec<RecordedCleanup> {
        let folder = DataFolder::open(sandbox.join(".fresher-data")).unwrap();
        FileCleanupJournal::open(&folder).since(Timestamp::from_secs(0)).unwrap()
    }

    mod negative {
        use std::time::Duration;

        use fresher_core::{CategoryDescriptor, CategoryId, DangerLevel, ModuleId};

        use super::{CLEANED, journal, now, refused, run};
        use crate::{CaseError, CaseFile};

        fn category(id: &'static str, danger: DangerLevel) -> CategoryDescriptor {
            CategoryDescriptor::new(CategoryId::new(ModuleId::new("trial").unwrap(), id).unwrap(), danger)
        }

        #[test]
        fn a_cleanup_of_an_unknown_category_is_refused() {
            let malformed = refused("\"trial.caches\"", "\"trial\"");
            let file = CaseFile::parse(CLEANED).unwrap();
            let logs = category("trial.logs", DangerLevel::Low);

            assert!(matches!(&malformed, CaseError::CleanedCategory { category, .. } if category == "trial"));
            for known in [vec![logs.clone()], vec![logs.clone(), category("trial.caches", DangerLevel::Safe)]] {
                let error = file.check(&known, &[]).unwrap_err();

                assert!(
                    matches!(&error, CaseError::CleanedUnknownCategory { category } if category == "trial.caches"),
                    "{error}"
                );
                assert!(error.to_string().contains("trial.caches"), "{error}");
            }
            assert!(file.check(&[logs, category("trial.caches", DangerLevel::Low)], &[]).is_ok());
        }

        #[test]
        fn a_cleanup_at_no_age_before_the_moment_is_refused() {
            for age in ["soon", "0d", "-2d", ""] {
                let error = refused("\"20d\"", &format!("\"{age}\""));

                assert!(matches!(&error, CaseError::CleanedAge { age: found } if found == age), "{error}");
            }
        }

        #[test]
        fn two_cleanups_of_the_same_age_are_refused() {
            for twice in ["\"10d\"", "\"240h\""] {
                let error = refused("\"20d\"", twice);

                assert!(matches!(&error, CaseError::CleanedAgeTwice { .. }), "{twice}: {error}");
                assert!(error.to_string().contains("10d") || error.to_string().contains("240h"), "{error}");
            }
        }

        #[test]
        fn a_cleanup_without_earlier_scans_is_refused() {
            let (_, cleaned) = CLEANED.split_once("[[cleaned]]").unwrap();

            let error = CaseFile::parse(&format!("feature = \"history\"\n[[cleaned]]{cleaned}")).unwrap_err();

            assert!(matches!(error, CaseError::CleanedWithoutEarlier), "{error}");
        }

        #[test]
        fn a_cleanup_with_an_unknown_key_is_refused() {
            for (from, to) in [
                ("bytes = 5000000", "bytes = 5000000\npath = \"home/a\""),
                ("age = \"20d\"", "age = \"20d\"\ndanger = \"low\""),
            ] {
                let error = refused(from, to);

                assert!(matches!(error, CaseError::Parse { .. }), "{to}: {error}");
            }
        }

        #[test]
        fn a_journal_that_is_there_is_not_written_again() {
            let folder = tempfile::tempdir().unwrap();
            run(CLEANED, folder.path(), now());
            let before = journal(folder.path());

            run(CLEANED, folder.path(), now() + Duration::from_hours(24));

            assert_eq!(before.len(), 2);
            assert_eq!(journal(folder.path()), before);
        }

        #[test]
        fn a_file_without_a_cleanup_writes_no_journal() {
            let folder = tempfile::tempdir().unwrap();

            run(CLEANED.split_once("[[cleaned]]").unwrap().0, folder.path(), now());

            assert!(!folder.path().join(".fresher-data/cleanups.jsonl").exists());
        }
    }

    mod positive {
        use std::path::PathBuf;

        use fresher_core::{ActionKind, Ended, Method};
        use fresher_testing::FIXTURE_NOW;

        use super::{CLEANED, journal, now, run};

        const DAY: u64 = 86_400;

        #[test]
        fn the_cleanups_are_written_to_the_journal_oldest_first() {
            let folder = tempfile::tempdir().unwrap();

            run(CLEANED, folder.path(), now());

            let cleanups = journal(folder.path());
            let read: Vec<(u64, &str, u64, bool)> = cleanups
                .iter()
                .map(|cleanup| {
                    let item = &cleanup.begin.items[0];
                    let age = (FIXTURE_NOW - cleanup.begin.at.secs()) / DAY;
                    (age, item.category.as_str(), item.sizes.allocated.bytes(), cleanup.cleaned(item.index))
                })
                .collect();
            assert_eq!(read, [(20, "trial.caches", 2_000_000_000, true), (10, "trial.logs", 5_000_000, true)]);
        }

        #[test]
        fn a_cleanup_is_one_item_to_the_trash_inside_the_sandbox_that_cannot_be_put_back() {
            let folder = tempfile::tempdir().unwrap();

            let home = run(CLEANED, folder.path(), now());

            let cleanups = journal(folder.path());
            assert_eq!(cleanups.len(), 2);
            for cleanup in cleanups {
                let (begin, end) = (&cleanup.begin, cleanup.end.as_ref().unwrap());
                assert_eq!((begin.method, &begin.roots, begin.space.len()), (Method::Trash, &vec![home.clone()], 0));
                assert_eq!((end.at, end.ended, end.space.len()), (begin.at, Ended::Completed, 0));
                let item = &begin.items[0];
                let path: PathBuf = home.join("Library/Caches/com.example.Cleaned");
                assert_eq!(
                    (item.path.as_ref(), item.action, item.key.as_str()),
                    (Some(&path), ActionKind::Remove, "sandbox-cleaned")
                );
                assert!(!path.exists());
                assert!(cleanup.items.iter().all(|record| record.trashed.is_empty() && record.went.is_none()));
                assert_eq!(cleanup.summary().in_trash, 0);
            }
        }
    }
}
