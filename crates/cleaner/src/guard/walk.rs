//! Checks 11 and 12's walk: what a folder holds now and its newest modification, measured beneath its held handle —
//! each folder opened below the one above it through no link and checked against its listing, no link followed (a
//! link counts as itself), a hard link counted once, and never past its root's volume.

use std::collections::HashSet;
use std::fmt;
use std::fs::{File, Metadata};
use std::os::unix::fs::MetadataExt as _;

use fresher_core::{CancelToken, EntryKind, SkipReason, Timestamp};

use crate::beneath::{Listed, descend, entries};

/// Why a walk stopped before it measured everything.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum WalkStop {
    /// The item cannot be confirmed: another volume inside, or something that could not be read.
    Skip(SkipReason),
    /// The cleanup was cancelled between two folders.
    Cancelled,
}

impl From<SkipReason> for WalkStop {
    fn from(reason: SkipReason) -> Self {
        Self::Skip(reason)
    }
}

/// What a walk read of an item and everything inside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Measured {
    /// The bytes they allocate on the disk now.
    pub(crate) allocated: u64,
    /// How many they are, the item itself included.
    pub(crate) entries: u64,
    /// The newest modification of any of them; `None` when none had one.
    pub(crate) newest_modified: Option<Timestamp>,
    /// One of them had no modification time the walk could read.
    pub(crate) unknown_modified: bool,
}

impl Measured {
    /// What an item allocating `allocated` bytes, last modified at `modified`, measures before its walk.
    fn of(allocated: u64, modified: Option<Timestamp>) -> Self {
        Self { allocated, entries: 1, newest_modified: modified, unknown_modified: modified.is_none() }
    }

    fn add(&mut self, allocated: u64) {
        self.allocated = self.allocated.saturating_add(allocated);
    }

    fn saw(&mut self, modified: Option<Timestamp>) {
        self.newest_modified = self.newest_modified.max(modified);
        self.unknown_modified |= modified.is_none();
    }
}

/// Measures what an item allocates on the disk now and when anything in it was last modified.
pub(crate) trait SizeWalk: fmt::Debug + Send + Sync {
    /// What the item held open as `item`, whose metadata is `metadata`, and everything inside it allocate, and their
    /// newest modification; an entry not on `device` stops the walk.
    fn measure(
        &self,
        item: &File,
        metadata: &Metadata,
        device: u64,
        cancel: &CancelToken,
    ) -> Result<Measured, WalkStop>;
}

/// The walk of the app: depth first beneath the item's handle, one open folder per level, with the bulk read.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct HeldWalk;

impl SizeWalk for HeldWalk {
    fn measure(
        &self,
        item: &File,
        metadata: &Metadata,
        device: u64,
        cancel: &CancelToken,
    ) -> Result<Measured, WalkStop> {
        let mut seen = HashSet::new();
        let mut total = Measured::of(blocks(metadata), modified(metadata));
        if !metadata.is_dir() {
            return Ok(total);
        }
        let root = item.try_clone().map_err(|_| SkipReason::CheckFailed)?;
        let pending = read(&root, device, cancel, &mut total, &mut seen)?;
        let mut levels = vec![(root, pending)];
        while let Some((folder, pending)) = levels.last_mut() {
            let Some(next) = pending.next() else {
                levels.pop();
                continue;
            };
            let identity = next.identity.ok_or(SkipReason::CheckFailed)?;
            let child = descend(folder, &next.name, identity, device)?;
            let held = child.metadata().map_err(|_| SkipReason::CheckFailed)?;
            total.add(blocks(&held));
            total.saw(modified(&held));
            let pending = read(&child, device, cancel, &mut total, &mut seen)?;
            levels.push((child, pending));
        }
        Ok(total)
    }
}

/// Reads the held folder `folder`, adds what its files and links allocate and every entry's modification to `total`,
/// and gives its folders, still to be read.
fn read(
    folder: &File,
    device: u64,
    cancel: &CancelToken,
    total: &mut Measured,
    seen: &mut HashSet<(u64, u64)>,
) -> Result<std::vec::IntoIter<Listed>, WalkStop> {
    if cancel.is_cancelled() {
        return Err(WalkStop::Cancelled);
    }
    let mut folders = Vec::new();
    for entry in entries(folder)? {
        let identity = entry.identity.ok_or(SkipReason::CheckFailed)?;
        if identity.device() != device {
            return Err(SkipReason::OtherVolume.into());
        }
        total.entries = total.entries.saturating_add(1);
        total.saw(entry.modified);
        if identity.kind() == EntryKind::Folder {
            folders.push(entry);
        } else if entry.links <= 1 || seen.insert((identity.device(), identity.file())) {
            total.add(entry.allocated);
        }
    }
    Ok(folders.into_iter())
}

/// The bytes the item itself allocates, read from its handle.
fn blocks(metadata: &Metadata) -> u64 {
    metadata.blocks().saturating_mul(512)
}

/// The item's last modification in whole seconds, read from its handle; `None` before the epoch.
pub(crate) fn modified(metadata: &Metadata) -> Option<Timestamp> {
    u64::try_from(metadata.mtime()).ok().map(Timestamp::from_secs)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::MetadataExt as _;
    use std::path::Path;

    use fresher_core::CancelToken;
    use fresher_testing::FixtureTree;

    use super::{HeldWalk, Measured, SizeWalk as _, WalkStop};
    use crate::paths::{LastLink, open_no_link};

    fn tree() -> FixtureTree {
        FixtureTree::from_toml_str("[[dir]]\npath = \"cache/inner\"\n\n[[dir]]\npath = \"outside\"\n").unwrap()
    }

    fn measure(item: &Path, cancel: &CancelToken) -> Result<Measured, WalkStop> {
        let handle = open_no_link(&fs::canonicalize(item).unwrap(), LastLink::AsItself).unwrap();
        let metadata = handle.metadata().unwrap();
        HeldWalk.measure(&handle, &metadata, metadata.dev(), cancel)
    }

    fn blocks(path: &Path) -> u64 {
        fs::symlink_metadata(path).unwrap().blocks() * 512
    }

    mod negative {
        use std::fs;

        use fresher_core::{CancelToken, SkipReason};

        use super::{measure, tree};
        use crate::guard::walk::WalkStop;
        use crate::test_support::{DiskImage, Mode};

        #[test]
        fn a_volume_mounted_inside_is_another_volume() {
            let tree = tree();
            let Some(image) = DiskImage::mount_at(&tree.root().join("cache/inner/mounted")) else { return };
            fs::write(image.mount_point().join("on-the-image"), vec![1; 4096]).unwrap();

            let answer = measure(&tree.root().join("cache"), &CancelToken::new());

            assert_eq!(answer, Err(WalkStop::Skip(SkipReason::OtherVolume)));
            assert!(image.mount_point().join("on-the-image").exists());
        }

        #[test]
        fn an_unreadable_folder_inside_fails_the_check() {
            let tree = tree();
            let _mode = Mode::set(&tree.root().join("cache/inner"), 0o000);

            let answer = measure(&tree.root().join("cache"), &CancelToken::new());

            assert_eq!(answer, Err(WalkStop::Skip(SkipReason::CheckFailed)));
        }

        #[test]
        fn a_cancelled_walk_stops() {
            let tree = tree();
            let cancel = CancelToken::new();
            cancel.cancel();

            assert_eq!(measure(&tree.root().join("cache"), &cancel), Err(WalkStop::Cancelled));
        }
    }

    mod positive {
        use std::fs::{self, File};
        use std::os::unix::fs::symlink;
        use std::time::{Duration, SystemTime};

        use fresher_core::{CancelToken, Timestamp};

        use super::{blocks, measure, tree};

        #[test]
        fn a_hard_link_inside_counts_once() {
            let tree = tree();
            let cache = tree.root().join("cache");
            fs::write(cache.join("data.bin"), vec![7; 64 * 1024]).unwrap();
            fs::hard_link(cache.join("data.bin"), cache.join("inner/same.bin")).unwrap();

            let measured = measure(&cache, &CancelToken::new()).unwrap();

            let once = blocks(&cache) + blocks(&cache.join("inner")) + blocks(&cache.join("data.bin"));
            assert_eq!(measured.allocated, once);
            assert!(measured.allocated >= 64 * 1024);
            assert_eq!(measured.entries, 4, "the folder, the one inside and both names of the file");
        }

        #[test]
        fn a_link_inside_is_counted_as_itself_not_its_target() {
            let tree = tree();
            let cache = tree.root().join("cache");
            fs::write(tree.root().join("outside/big.bin"), vec![7; 1024 * 1024]).unwrap();
            symlink(tree.root().join("outside"), cache.join("inner/to-outside")).unwrap();
            symlink(tree.root().join("outside/big.bin"), cache.join("to-big")).unwrap();

            let measured = measure(&cache, &CancelToken::new()).unwrap().allocated;

            assert!(measured < 1024 * 1024, "{measured}");
            assert_eq!(
                measured,
                blocks(&cache)
                    + blocks(&cache.join("inner"))
                    + blocks(&cache.join("to-big"))
                    + blocks(&cache.join("inner/to-outside"))
            );
        }

        #[test]
        fn a_file_is_measured_without_a_walk() {
            let tree = tree();
            let file = tree.root().join("cache/data.bin");
            fs::write(&file, vec![7; 8192]).unwrap();

            assert_eq!(measure(&file, &CancelToken::new()).unwrap().allocated, blocks(&file));
        }

        #[test]
        fn the_newest_modification_inside_is_read() {
            let tree = tree();
            let cache = tree.root().join("cache");
            let at = |secs| SystemTime::UNIX_EPOCH + Duration::from_secs(secs);
            fs::write(cache.join("inner/new.bin"), b"new").unwrap();
            File::options().write(true).open(cache.join("inner/new.bin")).unwrap().set_modified(at(2_000)).unwrap();
            for folder in [cache.join("inner"), cache.clone()] {
                File::open(folder).unwrap().set_modified(at(1_000)).unwrap();
            }

            let measured = measure(&cache, &CancelToken::new()).unwrap();

            assert_eq!(measured.newest_modified, Some(Timestamp::from_secs(2_000)));
        }
    }
}
