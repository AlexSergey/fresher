//! Check 8: the item can be removed now. Its facts are read again from its handle and its parent's, through the
//! core's one rule of an entry's facts (`fresher_core::entry_facts`), the one the bundle facts read: the owner against
//! the user, write access from the mode bits (the owner's bit for the user's own entry, the group's bit when the user
//! is a member of the entry's group, else the others'), the entry's file flags and the parent's locks.

use std::fs::Metadata;
use std::os::unix::fs::MetadataExt as _;

use fresher_core::{EntryFacts, EntryKind, Removability, SkipReason, StatAccess, entry_facts};

use crate::guard::identity;
use crate::paths::{Handle, LastLink, Placed, open_failure, open_no_link};

/// Check 8: `NotRemovable` unless the facts read now make the item `Removable` for `user` in `groups` (empty: no
/// group counts). The parent is opened through no link, like the item.
pub(super) fn check(handle: &Handle, placed: &Placed, user: u32, groups: &[u32]) -> Result<(), SkipReason> {
    let Some(parent) = placed.physical.parent() else {
        return Err(SkipReason::CheckFailed);
    };
    let parent = open_no_link(parent, LastLink::Refuse).map_err(|error| open_failure(&error))?;
    let parent = parent.metadata().map_err(|_| SkipReason::CheckFailed)?;
    let item = handle.metadata();
    match Removability::of(facts_of(access(item), identity::kind(item), access(&parent), user, groups)) {
        Removability::Removable => Ok(()),
        removability => Err(SkipReason::NotRemovable { removability }),
    }
}

fn facts_of(item: StatAccess, kind: EntryKind, parent: StatAccess, user: u32, groups: &[u32]) -> EntryFacts {
    entry_facts(item, kind, parent, user, groups)
}

/// The access of an entry as its metadata reads it.
fn access(metadata: &Metadata) -> StatAccess {
    StatAccess { uid: metadata.uid(), gid: metadata.gid(), mode: metadata.mode(), flags: flags(metadata) }
}

#[cfg(target_os = "macos")]
fn flags(metadata: &Metadata) -> u32 {
    std::os::macos::fs::MetadataExt::st_flags(metadata)
}

/// No flags off macOS.
#[cfg(not(target_os = "macos"))]
const fn flags(_metadata: &Metadata) -> u32 {
    0
}

#[cfg(test)]
mod tests {
    use fresher_core::{SkipReason, StatAccess};
    use fresher_testing::FixtureTree;

    use crate::paths::{Handle, Roots};
    use crate::test_support::user_of;

    fn tree() -> FixtureTree {
        FixtureTree::from_toml_str("[[file]]\npath = \"cache/a.bin\"\n\n[[dir]]\npath = \"cache/inner\"\n").unwrap()
    }

    fn check(tree: &FixtureTree, relative: &str, user: u32) -> Result<(), SkipReason> {
        let roots = Roots::new(&[tree.root().to_path_buf()], &[tree.root().to_path_buf()]);
        let placed = roots.place(&tree.root().join(relative)).unwrap();
        super::check(&Handle::open(&placed).unwrap(), &placed, user, &[])
    }

    /// The user of the rule's tests and the user's groups, `staff` and `admin`.
    const ME: u32 = 501;
    const STAFF: u32 = 20;
    const ADMIN: u32 = 80;

    /// A folder of the user's, `0755`, with no flag.
    const ITEM: StatAccess = StatAccess { uid: ME, gid: STAFF, mode: 0o40755, flags: 0 };

    /// A folder of root's in the group `admin`, `0775`, with `flags`.
    const fn admin_folder(flags: u32) -> StatAccess {
        StatAccess { uid: 0, gid: ADMIN, mode: 0o40775, flags }
    }

    mod negative {
        use fresher_core::{EntryFacts, EntryKind, Removability, SkipReason, StatAccess};

        use super::{ITEM, ME, STAFF, admin_folder, check, tree};
        use crate::guard::facts::facts_of;
        use crate::test_support::{Flags, Mode, user_of};

        /// The facts of the user's folder that its parent does not let out.
        const HELD: EntryFacts = EntryFacts { parent_writable: false, ..EntryFacts::REMOVABLE };

        #[test]
        fn a_parent_locked_by_the_user_refuses_the_item() {
            // The user's own folder, writable, with `uchg` (0x2).
            let parent = StatAccess { uid: ME, gid: STAFF, mode: 0o40755, flags: 0x0000_0002 };

            assert_eq!(facts_of(ITEM, EntryKind::Folder, parent, ME, &[STAFF]), HELD);
        }

        #[test]
        fn a_parent_of_another_owner_without_the_user_s_group_refuses() {
            assert_eq!(facts_of(ITEM, EntryKind::Folder, admin_folder(0), ME, &[STAFF]), HELD);
        }

        #[test]
        fn no_group_read_refuses_a_group_writable_parent() {
            assert_eq!(facts_of(ITEM, EntryKind::Folder, admin_folder(0), ME, &[]), HELD);
        }

        #[test]
        fn an_item_of_another_owner_is_not_removable() {
            let tree = tree();
            let other = user_of(tree.root()).wrapping_add(1);

            let answer = check(&tree, "cache/a.bin", other);

            assert_eq!(answer, Err(SkipReason::NotRemovable { removability: Removability::NeedsAdministrator }));
        }

        #[test]
        fn an_item_in_a_read_only_folder_is_not_removable() {
            let tree = tree();
            let _mode = Mode::set(&tree.root().join("cache"), 0o555);

            let answer = check(&tree, "cache/a.bin", user_of(tree.root()));

            assert_eq!(answer, Err(SkipReason::NotRemovable { removability: Removability::NeedsAdministrator }));
        }

        #[test]
        fn a_read_only_folder_is_not_removable() {
            let tree = tree();
            let _mode = Mode::set(&tree.root().join("cache/inner"), 0o555);

            let answer = check(&tree, "cache/inner", user_of(tree.root()));

            assert_eq!(answer, Err(SkipReason::NotRemovable { removability: Removability::NeedsAdministrator }));
        }

        #[test]
        fn a_locked_item_is_not_removable() {
            let tree = tree();
            let _flags = Flags::lock(&tree.root().join("cache/a.bin"));

            let answer = check(&tree, "cache/a.bin", user_of(tree.root()));

            assert_eq!(answer, Err(SkipReason::NotRemovable { removability: Removability::Locked }));
        }
    }

    mod positive {
        use fresher_core::{EntryFacts, EntryKind};

        use super::{ADMIN, ITEM, ME, STAFF, admin_folder, check, tree, user_of};
        use crate::guard::facts::facts_of;

        #[test]
        fn a_group_writable_parent_of_the_user_s_group_lets_the_item_out() {
            // root:admin 0775 with `sunlnk` (0x10_0000), as macOS makes `/Applications`.
            let parent = admin_folder(0x0010_0000);

            assert_eq!(facts_of(ITEM, EntryKind::Folder, parent, ME, &[STAFF, ADMIN]), EntryFacts::REMOVABLE);
        }

        #[test]
        fn the_user_s_own_folder_still_passes() {
            let tree = tree();

            assert_eq!(check(&tree, "cache/inner", user_of(tree.root())), Ok(()));
        }

        #[test]
        fn the_users_own_items_in_writable_folders_are_removable() {
            let tree = tree();

            assert_eq!(check(&tree, "cache/a.bin", user_of(tree.root())), Ok(()));
        }
    }
}
