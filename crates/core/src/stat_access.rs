//! One rule for an entry's facts, from its `lstat` and its folder's: the bundle facts and the cleaner's checks read
//! the same answer, so a row and a rehearsal never disagree.

use crate::{EntryFacts, EntryKind};

/// `UF_IMMUTABLE` of `<sys/stat.h>`: the user's immutable flag.
const UF_IMMUTABLE: u32 = 0x0000_0002;
/// `UF_APPEND`: the user's append-only flag.
const UF_APPEND: u32 = 0x0000_0004;
/// `SF_IMMUTABLE`: the system's immutable flag.
const SF_IMMUTABLE: u32 = 0x0002_0000;
/// `SF_APPEND`: the system's append-only flag.
const SF_APPEND: u32 = 0x0004_0000;
/// `SF_RESTRICTED`: guarded by the system's integrity protection.
const SF_RESTRICTED: u32 = 0x0008_0000;
/// `SF_NOUNLINK`: the entry itself may not be removed or renamed.
const SF_NOUNLINK: u32 = 0x0010_0000;

/// The flags of a folder that let none of its entries out. `SF_NOUNLINK` is not among them: it forbids removing or
/// renaming the folder itself, not its entries.
const PARENT_LOCKS: u32 = UF_IMMUTABLE | UF_APPEND | SF_IMMUTABLE | SF_APPEND | SF_RESTRICTED;
/// The flags of an entry locked by the user (an append-only entry cannot be removed either: fail closed).
const USER_LOCKS: u32 = UF_IMMUTABLE | UF_APPEND;
/// The flags of an entry locked by the system.
const SYSTEM_LOCKS: u32 = SF_IMMUTABLE | SF_APPEND | SF_NOUNLINK;

/// The write bits of a mode for its owner, its group and the others.
const OWNER_WRITE: u32 = 0o200;
const GROUP_WRITE: u32 = 0o020;
const OTHERS_WRITE: u32 = 0o002;

/// An entry's owner, group, permission bits and BSD file flags, as `lstat` reads them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StatAccess {
    pub uid: u32,
    pub gid: u32,
    /// The mode's permission bits (`0o7777`); the file type bits above them are ignored.
    pub mode: u32,
    /// `st_flags`.
    pub flags: u32,
}

impl StatAccess {
    /// Whether `user`, in `groups`, may write to it by its mode bits: the owner's bit when the user owns it, else the
    /// group's when `groups` holds its group, else the others'. An access list never counts (fail closed).
    fn writable_by(self, user: u32, groups: &[u32]) -> bool {
        let bit = if self.uid == user {
            OWNER_WRITE
        } else if groups.contains(&self.gid) {
            GROUP_WRITE
        } else {
            OTHERS_WRITE
        };
        self.mode & bit != 0
    }
}

/// The facts of an entry of `kind` with the access `entry`, in a folder with the access `parent`, for `user` in
/// `groups`. Nothing is opened to find out.
///
/// - **Write by the mode bits**: the owner's bit (`0o200`) when `uid == user`; else the group's bit (`0o020`) when
///   `groups` holds `gid`; else the others' bit (`0o002`). An access list never counts (fail closed).
/// - **The parent lets an entry out** (`parent_writable`) when it is writable by the mode bits and none of these flags
///   is set on it: `UF_IMMUTABLE` (`0x2`), `UF_APPEND` (`0x4`), `SF_IMMUTABLE` (`0x2_0000`), `SF_APPEND`
///   (`0x4_0000`), `SF_RESTRICTED` (`0x8_0000`). An immutable folder's entries cannot change; an append-only folder's
///   entries cannot be removed; a restricted one is the system's. **`SF_NOUNLINK` (`0x10_0000`) on the parent is not
///   among them**: it forbids removing or renaming the parent itself, not its entries. macOS has no user no-unlink
///   flag.
/// - **The entry itself**: `user_immutable` = `UF_IMMUTABLE | UF_APPEND`; `system_immutable` = `SF_IMMUTABLE |
///   SF_APPEND | SF_NOUNLINK` (an entry with `sunlnk` cannot be moved: it stays Protected); `restricted` =
///   `SF_RESTRICTED`; `owned_by_user = uid == user` (so a sticky parent, which lets only an entry's owner or the
///   folder's remove it, never lets more out than this); `folder_writable` = writable by the mode bits for a folder,
///   `true` for any other kind (a folder moved to another folder has its `..` entry changed).
pub fn entry_facts(entry: StatAccess, kind: EntryKind, parent: StatAccess, user: u32, groups: &[u32]) -> EntryFacts {
    EntryFacts {
        owned_by_user: entry.uid == user,
        parent_writable: parent.flags & PARENT_LOCKS == 0 && parent.writable_by(user, groups),
        folder_writable: !matches!(kind, EntryKind::Folder) || entry.writable_by(user, groups),
        user_immutable: entry.flags & USER_LOCKS != 0,
        system_immutable: entry.flags & SYSTEM_LOCKS != 0,
        restricted: entry.flags & SF_RESTRICTED != 0,
    }
}

#[cfg(test)]
mod tests {
    use crate::StatAccess;

    const ME: u32 = 501;
    const STAFF: u32 = 20;
    const ADMIN: u32 = 80;

    /// An entry of the user's, in the group `staff`, with `mode` and no flag.
    const fn mine(mode: u32) -> StatAccess {
        StatAccess { uid: ME, gid: STAFF, mode, flags: 0 }
    }

    /// An entry of root's, in the group `admin`, with `mode` and no flag.
    const fn roots(mode: u32) -> StatAccess {
        StatAccess { uid: 0, gid: ADMIN, mode, flags: 0 }
    }

    mod negative {
        use super::{ADMIN, ME, STAFF, mine, roots};
        use crate::stat_access::{
            PARENT_LOCKS, SF_APPEND, SF_IMMUTABLE, SF_NOUNLINK, SF_RESTRICTED, UF_APPEND, UF_IMMUTABLE,
        };
        use crate::{EntryFacts, EntryKind, Removability, StatAccess, entry_facts};

        #[test]
        fn a_parent_with_each_lock_lets_no_entry_out() {
            let locks = [UF_IMMUTABLE, UF_APPEND, SF_IMMUTABLE, SF_APPEND, SF_RESTRICTED];
            assert_eq!(locks.iter().fold(0, |all, lock| all | lock), PARENT_LOCKS);
            for flags in locks {
                let parent = StatAccess { flags, ..mine(0o777) };

                let facts = entry_facts(mine(0o755), EntryKind::Folder, parent, ME, &[STAFF]);

                assert_eq!(facts, EntryFacts { parent_writable: false, ..EntryFacts::REMOVABLE }, "{flags:#x}");
            }
        }

        #[test]
        fn an_entry_of_another_owner_is_not_owned() {
            let facts = entry_facts(roots(0o775), EntryKind::Folder, mine(0o755), ME, &[STAFF, ADMIN]);

            assert!(!facts.owned_by_user);
            assert_eq!(Removability::of(facts), Removability::NeedsAdministrator);
        }

        #[test]
        fn each_flag_of_the_entry_is_read() {
            let cases = [
                (UF_IMMUTABLE, (true, false, false)),
                (UF_APPEND, (true, false, false)),
                (SF_IMMUTABLE, (false, true, false)),
                (SF_APPEND, (false, true, false)),
                (SF_NOUNLINK, (false, true, false)),
                (SF_RESTRICTED, (false, false, true)),
                (0x0000_0001, (false, false, false)),
            ];
            for (flags, (user, system, restricted)) in cases {
                let entry = StatAccess { flags, ..mine(0o755) };

                let facts = entry_facts(entry, EntryKind::Folder, mine(0o755), ME, &[STAFF]);

                assert_eq!(
                    (facts.user_immutable, facts.system_immutable, facts.restricted),
                    (user, system, restricted),
                    "{flags:#x}"
                );
            }
        }

        #[test]
        fn an_entry_with_the_no_unlink_flag_is_protected() {
            let entry = StatAccess { flags: SF_NOUNLINK, ..mine(0o755) };

            let facts = entry_facts(entry, EntryKind::Folder, mine(0o755), ME, &[STAFF]);

            assert_eq!(facts, EntryFacts { system_immutable: true, ..EntryFacts::REMOVABLE });
            assert_eq!(Removability::of(facts), Removability::ProtectedBySystem);
        }

        #[test]
        fn a_group_the_user_is_not_in_does_not_count() {
            let facts = entry_facts(mine(0o755), EntryKind::Folder, roots(0o775), ME, &[STAFF]);

            assert!(!facts.parent_writable);
            assert_eq!(Removability::of(facts), Removability::NeedsAdministrator);
        }

        #[test]
        fn the_owner_s_bit_counts_for_the_owner_even_in_the_group() {
            let parent = StatAccess { uid: ME, gid: ADMIN, mode: 0o575, flags: 0 };

            assert!(!entry_facts(mine(0o755), EntryKind::Folder, parent, ME, &[STAFF, ADMIN]).parent_writable);
        }

        #[test]
        fn a_folder_without_its_own_write_bit_is_not_writable() {
            let facts = entry_facts(mine(0o555), EntryKind::Folder, mine(0o755), ME, &[STAFF]);

            assert_eq!(facts, EntryFacts { folder_writable: false, ..EntryFacts::REMOVABLE });
            assert_eq!(Removability::of(facts), Removability::NeedsAdministrator);
        }

        #[test]
        fn no_group_means_only_the_others_bit() {
            assert!(!entry_facts(mine(0o755), EntryKind::Folder, roots(0o775), ME, &[]).parent_writable);
        }

        #[test]
        fn a_member_s_group_bit_is_read_not_the_others() {
            assert!(!entry_facts(mine(0o755), EntryKind::Folder, roots(0o757), ME, &[STAFF, ADMIN]).parent_writable);
        }
    }

    mod positive {
        use super::{ADMIN, ME, STAFF, mine, roots};
        use crate::stat_access::SF_NOUNLINK;
        use crate::{EntryFacts, EntryKind, Removability, StatAccess, entry_facts};

        #[test]
        fn a_parent_with_the_no_unlink_flag_lets_an_entry_out() {
            let parent = StatAccess { flags: SF_NOUNLINK, ..mine(0o755) };

            let facts = entry_facts(mine(0o755), EntryKind::Folder, parent, ME, &[STAFF]);

            assert_eq!(facts, EntryFacts::REMOVABLE);
        }

        #[test]
        fn the_user_s_bundle_in_the_apps_folder_as_macos_makes_it_is_removable() {
            // The apps folder as macOS makes it: root:admin 0775 with the no-unlink flag (`sunlnk`).
            let parent = StatAccess { uid: 0, gid: ADMIN, mode: 0o40775, flags: 0x0010_0000 };

            let facts = entry_facts(mine(0o755), EntryKind::Folder, parent, ME, &[STAFF, ADMIN]);

            assert_eq!(facts, EntryFacts::REMOVABLE);
            assert_eq!(Removability::of(facts), Removability::Removable);
        }

        #[test]
        fn a_file_needs_no_write_bit_of_its_own() {
            for kind in [EntryKind::File, EntryKind::Symlink, EntryKind::Other] {
                assert_eq!(
                    entry_facts(mine(0o444), kind, mine(0o755), ME, &[STAFF]),
                    EntryFacts::REMOVABLE,
                    "{kind:?}"
                );
            }
        }

        #[test]
        fn the_group_s_bit_counts_for_a_member() {
            let facts = entry_facts(mine(0o755), EntryKind::Folder, roots(0o775), ME, &[STAFF, ADMIN]);

            assert_eq!(facts, EntryFacts::REMOVABLE);
        }

        #[test]
        fn with_no_group_the_others_bit_lets_an_entry_out() {
            assert!(entry_facts(mine(0o755), EntryKind::Folder, roots(0o757), ME, &[]).parent_writable);
        }

        #[test]
        fn a_parent_flag_that_is_no_lock_leaves_it_writable() {
            let parent = StatAccess { flags: 0x0000_8000, ..mine(0o755) };

            assert!(entry_facts(mine(0o755), EntryKind::Folder, parent, ME, &[STAFF]).parent_writable);
        }
    }
}
