//! The user's groups: read once per rehearsal and once per execution, whatever the number of items, and handed to
//! the guard as read.

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use fresher_core::{CancelToken, EntryKind, Removability, StatAccess, UserGroups, entry_facts};

use crate::test_support::Rig;

/// The user of these tests and the group `admin`, which the user is in.
const ME: u32 = 501;
const ADMIN: u32 = 80;

const TREE: &str = r#"
    [[file]]
    path = "home/a.bin"
    [[file]]
    path = "home/b.bin"
    [[file]]
    path = "home/c.bin"
    "#;

/// The user's groups `ADMIN`, counting every read.
#[derive(Debug, Default)]
struct Counting(AtomicU32);

impl Counting {
    fn reads(&self) -> u32 {
        self.0.load(Ordering::SeqCst)
    }
}

impl UserGroups for Counting {
    fn groups(&self, _cancel: &CancelToken) -> Vec<u32> {
        self.0.fetch_add(1, Ordering::SeqCst);
        vec![ADMIN]
    }
}

/// A folder of root's in the group `admin`, `0775`: the user may write to it through the group only.
const ADMIN_FOLDER: StatAccess = StatAccess { uid: 0, gid: ADMIN, mode: 0o40_775, flags: 0 };
/// A file of the user's.
const ITEM: StatAccess = StatAccess { uid: ME, gid: 20, mode: 0o100_644, flags: 0 };

/// The removability of the user's file in `ADMIN_FOLDER` for the user in `groups`: what the guard judges with the
/// groups it is handed.
fn removability(groups: &[u32]) -> Removability {
    Removability::of(entry_facts(ITEM, EntryKind::File, ADMIN_FOLDER, ME, groups))
}

/// The rig over `TREE` reading its groups from a counter, and the counter.
fn rig() -> (Rig, Arc<Counting>) {
    let groups = Arc::new(Counting::default());
    (Rig::new(TREE).with_groups(Arc::clone(&groups) as Arc<dyn UserGroups>), groups)
}

mod negative {
    use fresher_core::Removability;

    use super::removability;

    #[test]
    fn without_the_groups_a_group_writable_folder_holds_its_entries() {
        assert_eq!(removability(&[]), Removability::NeedsAdministrator);
    }
}

mod positive {
    use fresher_core::{CancelToken, Cleaner as _, Depth, Method, Removability};

    use super::{ADMIN, removability, rig};
    use crate::guard::Purpose;
    use crate::test_support::plan_item;

    #[test]
    fn a_rehearsal_reads_the_groups_once() {
        let (rig, groups) = rig();
        let items: Vec<_> = (1..)
            .zip(["home/a.bin", "home/b.bin", "home/c.bin"])
            .map(|(id, path)| plan_item(id, fresher_core::Action::Remove(rig.at(path)), 4096))
            .collect();

        rig.cleaner.rehearse(&[rig.setup.tree.root().to_path_buf()], &items, &rig.cx(), Depth::Quick);

        assert_eq!(groups.reads(), 1, "three items, one read");
    }

    #[test]
    fn an_execution_reads_the_groups_once() {
        let (rig, groups) = rig();
        let actions = ["home/a.bin", "home/b.bin", "home/c.bin"].map(|path| fresher_core::Action::Remove(rig.at(path)));
        let items = rig.items(actions.into());
        let rehearsed = groups.reads();

        let (done, _) = rig.execute(&items, Method::Trash, &CancelToken::new());

        assert_eq!(done.len(), 3);
        assert_eq!(groups.reads() - rehearsed, 1, "three items, one read");
    }

    #[test]
    fn the_guard_holds_the_groups_read() {
        let (rig, _) = rig();
        let cleaning = rig.cleaner.cleaning();
        let roots = cleaning.roots(&[rig.setup.tree.root().to_path_buf()], &[]);
        let in_use = super::super::super::InUse::take(cleaning.ports, &roots.within()).unwrap();
        let cancel = CancelToken::new();
        let groups = cleaning.ports.groups.groups(&cancel);
        let cx = rig.cx();

        let guard = cleaning.guard(&cx, &roots, &in_use, &groups, Purpose::Act, &crate::guard::walk::HeldWalk, &cancel);

        assert_eq!(guard.groups, [ADMIN]);
        assert_eq!(removability(guard.groups), Removability::Removable);
    }
}
