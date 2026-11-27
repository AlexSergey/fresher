//! The bundle's access as `lstat` read it, for the core's rule of an entry's facts.

use std::fs::Metadata;
use std::os::macos::fs::MetadataExt as _;

use fresher_core::StatAccess;

/// The access of an entry as `lstat` read it.
pub(crate) fn stat_access(metadata: &Metadata) -> StatAccess {
    StatAccess { uid: metadata.st_uid(), gid: metadata.st_gid(), mode: metadata.st_mode(), flags: metadata.st_flags() }
}

#[cfg(test)]
mod tests {
    mod positive {
        use std::fs;
        use std::os::unix::fs::PermissionsExt as _;

        use crate::bundle_facts::entry::stat_access;

        #[test]
        fn the_access_is_read_from_the_entry_itself() {
            let root = tempfile::tempdir().unwrap();
            fs::set_permissions(root.path(), fs::Permissions::from_mode(0o700)).unwrap();
            let metadata = fs::symlink_metadata(root.path()).unwrap();

            let access = stat_access(&metadata);

            assert_eq!(access.uid, fresher_macos::current_user());
            assert_eq!(access.mode & 0o7777, 0o700);
            assert_eq!(access.flags, 0);
        }
    }
}
