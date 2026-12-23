//! The guard: the checks every item passes right before it is acted on, and in every rehearsal, in the design's
//! order; the first that fails skips the item with its reason. It reads the disk only through paths and handles that
//! follow no link.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

mod access;
mod facts;
pub(crate) mod identity;
mod in_use;
pub(crate) mod walk;

use fresher_core::{
    AccessStatus, Action, CancelToken, Depth, EntryKind, GuardedPlace, ItemIdentity, OpenSet, PlanItem, Protection,
    RunningSet, SkipReason, Timestamp, ToolCommand,
};

use crate::guard::walk::{Measured, SizeWalk, WalkStop};
use crate::paths::{Handle, Placed, Roots, check_protection};
use crate::reach::Reach;

/// Check 11: a folder is `Grown` when it allocates more than this share (in percent) over the item's
/// growth base, the size it was confirmed with unless the scan measured more (`PlanItem::growth_base`)…
pub(crate) const GROWTH_SHARE: u64 = 25;
/// …and also more than this many bytes over it (64 MiB).
pub(crate) const GROWTH_FLOOR: u64 = 64 * 1024 * 1024;

/// What a check is for: a rehearsal acts on nothing and may read an identity the plan does not hold yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Purpose {
    Rehearse,
    Act,
}

/// Everything the guard checks an item against, as it stands when the cleaner is called.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GuardContext<'a> {
    pub(crate) reach: &'a Reach,
    /// The uid the app runs as.
    pub(crate) user: u32,
    /// The user's groups, read once for the call (empty: no group counts).
    pub(crate) groups: &'a [u32],
    /// The system's protected places, given to the cleaner when it was made.
    pub(crate) system: &'a Protection,
    /// The call's protected places, with the user's ignored paths.
    pub(crate) protection: &'a Protection,
    pub(crate) roots: &'a Roots,
    pub(crate) access: &'a AccessStatus,
    pub(crate) guarded: &'a [GuardedPlace],
    /// The snapshot of open files the pipeline keeps fresh.
    pub(crate) open: &'a OpenSet,
    /// The running apps, taken with the open files.
    pub(crate) running: &'a RunningSet,
    pub(crate) purpose: Purpose,
    /// The walk of checks 11 and 12.
    pub(crate) walk: &'a dyn SizeWalk,
    /// Read by the walk between folders.
    pub(crate) cancel: &'a CancelToken,
}

/// Why an item did not pass the guard.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Unverified {
    /// A check failed: the item is skipped with this reason.
    Skipped(SkipReason),
    /// A check failed on one part of an item of several paths: the whole item is skipped with this reason.
    Part { path: PathBuf, reason: SkipReason },
    /// The cleanup was cancelled during the walk: the item is not reached.
    Cancelled,
}

impl From<SkipReason> for Unverified {
    fn from(reason: SkipReason) -> Self {
        Self::Skipped(reason)
    }
}

/// An item that passed the guard: open through no link, on its root's volume, still what the plan holds, removable,
/// allowed and not in use. Only the guard makes one; every removal consumes one, so a check serves one act.
#[derive(Debug)]
pub struct Verified {
    handle: Handle,
    placed: Placed,
    identity: ItemIdentity,
}

impl Verified {
    pub(crate) const fn placed(&self) -> &Placed {
        &self.placed
    }

    pub(crate) const fn identity(&self) -> ItemIdentity {
        self.identity
    }

    /// The item held open through no link since it was checked.
    pub(crate) const fn handle(&self) -> &Handle {
        &self.handle
    }

    /// What a removal acts on: the handle (kept open until the act), the place and the identity.
    pub(crate) fn into_parts(self) -> (Handle, Placed, ItemIdentity) {
        (self.handle, self.placed, self.identity)
    }
}

/// What a path must be besides what the plan holds: a folder to empty must still be a folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Any,
    Folder,
}

/// The checks of a path item, in the design's order: reach, roots, protection, ignored, the open through no link,
/// the volume, the identity, removability, capability, use, and with `Depth::Full` growth and a change after the scan.
pub(crate) fn verify(item: &PlanItem, cx: &GuardContext<'_>, depth: Depth) -> Result<Verified, Unverified> {
    let (path, shape) = match item.action() {
        Action::Remove(path) => (path, Shape::Any),
        Action::Empty(path) => (path, Shape::Folder),
        // An item of several paths is never checked by its subject alone: `verify_together` checks every part.
        Action::RemoveTogether(_) | Action::Tool(_) => return Err(SkipReason::CheckFailed.into()),
    };
    let (verified, measured) = verify_path(path, item.identity(), shape, cx, depth)?;
    if measured.is_some_and(|now| grown(item.growth_base().bytes(), now.allocated)) {
        return Err(SkipReason::Grown.into());
    }
    if depth == Depth::Full && changed(item.changed_after(), &verified, measured) {
        return Err(SkipReason::Changed.into());
    }
    Ok(verified)
}

/// The checks of an item of several paths: every part through checks 1 to 10, in order, each against its own
/// identity, and with `Depth::Full` measured; then check 11 once, on the sum of the parts against the item's
/// growth base (its size, its parts' together, unless the scan measured more), and check 12 on every part against the
/// item's one bound. The first refusal refuses the whole item, naming the part it refused; on success every part is
/// held open, in part order, the subject first.
pub(crate) fn verify_together(
    item: &PlanItem,
    cx: &GuardContext<'_>,
    depth: Depth,
) -> Result<Vec<Verified>, Unverified> {
    let Action::RemoveTogether(parts) = item.action() else {
        return Err(SkipReason::CheckFailed.into());
    };
    let identities = item.part_identities();
    // A rehearsal of a new plan holds none yet; anything else holds one per part.
    if !identities.is_empty() && identities.len() != parts.all().len() {
        return Err(SkipReason::CheckFailed.into());
    }
    let mut verified = Vec::with_capacity(parts.all().len());
    let mut walked = Vec::with_capacity(parts.all().len());
    for (index, path) in parts.all().iter().enumerate() {
        let (part, now) =
            verify_path(path, identities.get(index).copied(), Shape::Any, cx, depth).map_err(|error| match error {
                Unverified::Skipped(reason) => Unverified::Part { path: path.clone(), reason },
                refused @ (Unverified::Part { .. } | Unverified::Cancelled) => refused,
            })?;
        walked.push(now);
        verified.push(part);
    }
    let measured = walked.iter().flatten().fold(0_u64, |sum, now| sum.saturating_add(now.allocated));
    if depth == Depth::Full && grown(item.growth_base().bytes(), measured) {
        return Err(SkipReason::Grown.into());
    }
    if depth == Depth::Full {
        for ((part, now), path) in verified.iter().zip(walked).zip(parts.all()) {
            if changed(item.changed_after(), part, now) {
                return Err(Unverified::Part { path: path.clone(), reason: SkipReason::Changed });
            }
        }
    }
    Ok(verified)
}

/// Checks 1 to 10 of one path against the identity the plan holds for it (`None` in a rehearsal of a new plan),
/// and with `Depth::Full` what it allocates now and its newest modification, walked for a folder (`None` when not
/// walked: a quick check or a link). Checks 11 and 12 are the caller's, against the item's growth base and the
/// finding's bound.
fn verify_path(
    path: &Path,
    planned: Option<ItemIdentity>,
    shape: Shape,
    cx: &GuardContext<'_>,
    depth: Depth,
) -> Result<(Verified, Option<Measured>), Unverified> {
    let placed = cx.roots.place(path);
    let in_reach = match &placed {
        Ok(placed) => cx.reach.admits(&placed.root, &placed.relative, cx.user, cx.system),
        Err(_) => cx.reach.admits_unplaced(),
    };
    if !in_reach {
        return Err(SkipReason::NotInSandbox.into());
    }
    let placed = placed?;
    check_protection(&placed, &[cx.system, cx.protection])?;
    let handle = Handle::open(&placed)?;
    let identity = identity::check(planned, identity::of(handle.metadata()), cx.purpose)?;
    if shape == Shape::Folder && !handle.metadata().is_dir() {
        return Err(SkipReason::KindChanged.into());
    }
    facts::check(&handle, &placed, cx.user, cx.groups)?;
    access::check(&placed, cx.guarded, cx.access)?;
    in_use::check(&placed, cx.open, cx.running)?;
    let measured = if depth == Depth::Full && identity.kind() != EntryKind::Symlink {
        let now =
            cx.walk.measure(handle.file(), handle.metadata(), placed.device, cx.cancel).map_err(|stop| match stop {
                WalkStop::Skip(reason) => Unverified::Skipped(reason),
                WalkStop::Cancelled => Unverified::Cancelled,
            })?;
        Some(now)
    } else {
        None
    };
    Ok((Verified { handle, placed, identity }, measured))
}

/// Check 11's margins: more than `GROWTH_SHARE` percent and more than `GROWTH_FLOOR` bytes over the item's growth base.
fn grown(base: u64, now: u64) -> bool {
    let over = now.saturating_sub(base);
    over > GROWTH_FLOOR && u128::from(over) * 100 > u128::from(base) * u128::from(GROWTH_SHARE)
}

/// Check 12: the newest modification of the item, read from its held handle, and of everything walked inside it, is
/// later than the finding's `bound`, or one of them has no time to tell. An item without a bound is never changed; a
/// status change alone never counts.
fn changed(bound: Option<Timestamp>, item: &Verified, measured: Option<Measured>) -> bool {
    let Some(bound) = bound else { return false };
    let Some(own) = walk::modified(item.handle.metadata()) else { return true };
    if measured.is_some_and(|now| now.unknown_modified) {
        return true;
    }
    // Whole seconds, as the scan read them: a write in the same second as the newest time seen is not caught.
    own.max(measured.and_then(|now| now.newest_modified).unwrap_or(own)) > bound
}

/// Checks 5 to 7 of an entry of a verified folder that is being emptied: opened beneath the folder through no link,
/// on the root's volume, and still what the folder's listing said (`listed`). The folder itself passed every check,
/// so the entry is inside the roots, not protected, not ignored, allowed and not in use.
pub(crate) fn verify_entry(folder: &Verified, name: &OsString, listed: ItemIdentity) -> Result<Verified, SkipReason> {
    let placed = folder.placed.child(name);
    let handle = Handle::open(&placed)?;
    let identity = identity::check(Some(listed), identity::of(handle.metadata()), Purpose::Act)?;
    Ok(Verified { handle, placed, identity })
}

/// The checks of a tool's item, which has no path: reach (never in the sandbox), its arguments (never forced), and
/// its capability; then the tool's own refusal decides.
pub(crate) fn verify_tool(command: &ToolCommand, cx: &GuardContext<'_>) -> Result<(), SkipReason> {
    if !cx.reach.admits_tools() {
        return Err(SkipReason::NotInSandbox);
    }
    if command.forces() {
        return Err(SkipReason::ForcedTool);
    }
    access::check_tool(command.tool(), cx.access)
}

#[cfg(test)]
mod tests {
    use fresher_core::{Action, Cleaner as _, Depth, PlanItem, SkipReason};

    use crate::guard::{Purpose, Unverified, Verified, identity, verify};
    use crate::test_support::{Setup, plan_item};

    fn tree() -> Setup {
        Setup::new(
            r#"
            [[file]]
            path = "home/cache/a.bin"
            [[file]]
            path = "home/Desktop/b.txt"
            [[dir]]
            path = "home/folder/inner"
            "#,
        )
    }

    fn check(setup: &Setup, item: &PlanItem, purpose: Purpose) -> Result<Verified, SkipReason> {
        verify(item, &setup.cx(purpose), Depth::Quick).map_err(|error| match error {
            Unverified::Skipped(reason) => reason,
            Unverified::Part { .. } => unreachable!("a single item has no parts"),
            Unverified::Cancelled => unreachable!("a quick check never walks"),
        })
    }

    /// The folder `home/folder` as a plan item allocating `allocated` bytes, checked at full depth with a walk that
    /// answers `walked`.
    fn walked(
        allocated: u64,
        walked: Result<u64, crate::guard::walk::WalkStop>,
    ) -> (Result<Verified, Unverified>, u32) {
        let mut setup = tree();
        let walk = std::sync::Arc::new(crate::test_support::FixedWalk::answering(walked));
        setup.walk = Box::new(std::sync::Arc::clone(&walk));
        let item = plan_item(1, Action::Remove(setup.at("home/folder")), allocated);
        let answer = verify(&item, &setup.cx(Purpose::Rehearse), Depth::Full);
        (answer, walk.calls())
    }

    const MIB: u64 = 1024 * 1024;

    /// Two files of the tree as one item allocating `allocated` bytes, holding `identities` of their identities (in
    /// turn, the first again after the last), checked at `depth` with a walk that answers `walked` for each part; and
    /// how often it walked.
    fn together(
        allocated: u64,
        identities: usize,
        depth: Depth,
        walked: u64,
    ) -> (Result<Vec<Verified>, Unverified>, u32) {
        together_grown_from((allocated, allocated), identities, depth, walked)
    }

    /// [`together`] of an item allocating the first of `sizes` whose growth is told from the second.
    fn together_grown_from(
        (allocated, base): (u64, u64),
        identities: usize,
        depth: Depth,
        walked: u64,
    ) -> (Result<Vec<Verified>, Unverified>, u32) {
        let mut setup = tree();
        let walk = std::sync::Arc::new(crate::test_support::FixedWalk::answering(Ok(walked)));
        setup.walk = Box::new(std::sync::Arc::clone(&walk));
        let paths = vec![setup.at("home/cache/a.bin"), setup.at("home/Desktop/b.txt")];
        let found: Vec<_> = paths
            .iter()
            .map(|path| identity::of(&std::fs::symlink_metadata(path).unwrap()))
            .cycle()
            .take(identities)
            .collect();
        let parts = fresher_core::Parts::new(paths).unwrap();
        let item = crate::test_support::plan_item_grown_from(1, Action::RemoveTogether(parts), allocated, base)
            .with_part_identities(found);
        let answer = crate::guard::verify_together(&item, &setup.cx(Purpose::Act), depth);
        (answer, walk.calls())
    }

    /// The tree with a link `home/link` to `home/folder`: `home/link/inner` is reached through it.
    const LINKED: &str = r#"
        [[file]]
        path = "home/cache/a.bin"
        [[file]]
        path = "home/Desktop/b.txt"
        [[dir]]
        path = "home/folder/inner"
        [[symlink]]
        path = "home/link"
        target = "folder"
        "#;

    /// `items` rehearsed quickly by a cleaner of the linked tree.
    fn rehearsed(rig: &crate::test_support::Rig, items: &[PlanItem]) -> Vec<fresher_core::Rehearsal> {
        rig.cleaner.rehearse(&[rig.setup.tree.root().to_path_buf()], items, &rig.cx(), Depth::Quick)
    }

    fn remove(setup: &Setup, relative: &str) -> PlanItem {
        plan_item(1, Action::Remove(setup.at(relative)), 4096)
    }

    /// The item as a rehearsal of a new plan freezes it.
    fn frozen(setup: &Setup, item: PlanItem) -> PlanItem {
        let identity = check(setup, &item, Purpose::Rehearse).unwrap().identity();
        item.with_identity(Some(identity))
    }

    /// The scan's bound of the items of check 12's tests: every entry of the tree was last modified then.
    const SCANNED: u64 = 1_000_000;

    /// The tree with `home/folder/inner/c.bin`, every item of the tests and everything inside last modified at
    /// `SCANNED` (a folder after what it holds, so no write moves it again).
    fn scanned() -> Setup {
        let setup = tree();
        std::fs::write(setup.at("home/folder/inner/c.bin"), b"c").unwrap();
        let items =
            ["home/cache/a.bin", "home/Desktop/b.txt", "home/folder/inner/c.bin", "home/folder/inner", "home/folder"];
        for path in items {
            modify_at(&setup.at(path), SCANNED);
        }
        setup
    }

    /// Sets the last modification of `path` to `secs` after the epoch.
    fn modify_at(path: &std::path::Path, secs: u64) {
        let time = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(secs);
        std::fs::File::open(path).unwrap().set_modified(time).unwrap();
    }

    /// `action` as an item whose finding was unchanged since `SCANNED`, checked at `depth`.
    fn bounded(setup: &Setup, action: Action, depth: Depth) -> Result<Verified, Unverified> {
        let item = crate::test_support::plan_item_unchanged_since(
            1,
            action,
            4096,
            fresher_core::Timestamp::from_secs(SCANNED),
        );
        verify(&item, &setup.cx(Purpose::Rehearse), depth)
    }

    /// The two files of the tree as one item whose finding was unchanged since `SCANNED`, checked at full depth.
    fn bounded_together(setup: &Setup) -> Result<Vec<Verified>, Unverified> {
        let parts = fresher_core::Parts::new(vec![setup.at("home/cache/a.bin"), setup.at("home/Desktop/b.txt")]);
        let action = Action::RemoveTogether(parts.unwrap());
        let item = crate::test_support::plan_item_unchanged_since(
            1,
            action,
            4096,
            fresher_core::Timestamp::from_secs(SCANNED),
        );
        crate::guard::verify_together(&item, &setup.cx(Purpose::Rehearse), Depth::Full)
    }

    mod negative {
        use std::fs;
        use std::sync::mpsc;
        use std::thread;
        use std::time::Duration;

        use fresher_testing::make_pipe;

        use fresher_core::{
            Access, Action, Capability, GuardedFolder, GuardedPlace, OpenSet, Protection, Rehearsal, SkipReason,
            ToolCommand, ToolId,
        };

        use super::{MIB, check, frozen, remove, tree, walked};
        use crate::guard::walk::WalkStop;
        use crate::guard::{GROWTH_FLOOR, Purpose, Unverified, grown, verify, verify_tool};
        use crate::test_support::{Flags, Rig, Setup, plan_item};
        use fresher_core::Depth;

        #[test]
        fn an_item_outside_the_sandbox_is_refused_first() {
            let mut setup = Setup::new_without_sandbox("[[file]]\npath = \"home/cache/a.bin\"\n");
            setup.protection = Protection::new(vec![setup.at("home/cache")], vec![], vec![]).unwrap();

            let answer = check(&setup, &remove(&setup, "home/cache/a.bin"), Purpose::Rehearse);

            assert_eq!(answer.unwrap_err(), SkipReason::NotInSandbox);
        }

        #[test]
        fn an_item_outside_the_roots_is_not_in_the_sandbox() {
            let setup = tree();

            let outside = plan_item(1, Action::Remove("/etc/hosts".into()), 4096);

            let answer = check(&setup, &outside, Purpose::Rehearse);

            assert_eq!(answer.unwrap_err(), SkipReason::NotInSandbox);
        }

        #[test]
        fn a_protected_item_in_the_sandbox_is_refused() {
            let mut setup = tree();
            setup.protection = Protection::new(vec![setup.at("home/cache")], vec![], vec![]).unwrap();

            let answer = check(&setup, &remove(&setup, "home/cache/a.bin"), Purpose::Rehearse);

            assert_eq!(answer.unwrap_err(), SkipReason::Protected);
        }

        #[test]
        fn an_item_swapped_for_another_is_replaced() {
            let setup = tree();
            let item = frozen(&setup, remove(&setup, "home/cache/a.bin"));
            fs::write(setup.at("new.bin"), b"other").unwrap();
            fs::rename(setup.at("new.bin"), setup.at("home/cache/a.bin")).unwrap();

            assert_eq!(check(&setup, &item, Purpose::Act).unwrap_err(), SkipReason::Replaced);
        }

        #[test]
        fn a_file_turned_folder_has_changed_kind() {
            let setup = tree();
            let item = frozen(&setup, remove(&setup, "home/cache/a.bin"));
            fs::rename(setup.at("home/cache/a.bin"), setup.at("moved.bin")).unwrap();
            fs::create_dir(setup.at("home/cache/a.bin")).unwrap();

            assert_eq!(check(&setup, &item, Purpose::Act).unwrap_err(), SkipReason::KindChanged);
        }

        #[test]
        fn a_file_replaced_by_a_pipe_has_changed_kind() {
            let setup = tree();
            let item = frozen(&setup, remove(&setup, "home/cache/a.bin"));
            fs::rename(setup.at("home/cache/a.bin"), setup.at("moved.bin")).unwrap();
            make_pipe(&setup.at("home/cache/a.bin")).unwrap();

            assert_eq!(check(&setup, &item, Purpose::Act).unwrap_err(), SkipReason::KindChanged);
        }

        #[test]
        fn a_pipe_with_no_writer_does_not_block_the_guard() {
            let setup = tree();
            make_pipe(&setup.at("home/cache/pipe")).unwrap();
            let item = remove(&setup, "home/cache/pipe");
            let (answer, answered) = mpsc::channel();

            thread::spawn(move || answer.send(check(&setup, &item, Purpose::Rehearse).map(|_| ())));

            let answer = answered.recv_timeout(Duration::from_secs(2)).expect("the guard blocked on the pipe");
            assert_eq!(answer, Err(SkipReason::KindChanged));
        }

        #[test]
        fn a_file_to_empty_has_changed_kind() {
            let setup = tree();
            let item = plan_item(1, Action::Empty(setup.at("home/cache/a.bin")), 4096);

            assert_eq!(check(&setup, &item, Purpose::Rehearse).unwrap_err(), SkipReason::KindChanged);
        }

        #[test]
        fn a_together_item_is_never_checked_by_its_subject_alone() {
            let setup = tree();
            let parts = fresher_core::Parts::new(vec![setup.at("home/cache/a.bin"), setup.at("home/cache/b.bin")]);
            let item = plan_item(1, Action::RemoveTogether(parts.unwrap()), 4096);

            for purpose in [Purpose::Rehearse, Purpose::Act] {
                assert_eq!(check(&setup, &item, purpose).unwrap_err(), SkipReason::CheckFailed, "{purpose:?}");
            }
        }

        #[test]
        fn parts_that_grew_together_past_the_margin_are_grown() {
            // Each part alone is within the margin of the item's size; both together are past it.
            let (answer, calls) = super::together(4096, 2, Depth::Full, 33 * MIB);

            assert_eq!(answer.unwrap_err(), Unverified::Skipped(SkipReason::Grown));
            assert_eq!(calls, 2);
        }

        #[test]
        fn parts_that_grew_together_past_the_growth_base_are_grown() {
            let (answer, _) = super::together_grown_from((0, 200 * MIB), 2, Depth::Full, 150 * MIB);

            assert_eq!(answer.unwrap_err(), Unverified::Skipped(SkipReason::Grown));
        }

        #[test]
        fn an_item_holding_another_count_of_part_identities_is_refused() {
            for count in [1, 3] {
                let (answer, calls) = super::together(4096, count, Depth::Full, 0);

                assert_eq!(answer.unwrap_err(), Unverified::Skipped(SkipReason::CheckFailed), "{count}");
                assert_eq!(calls, 0, "refused before any part is checked");
            }
        }

        #[test]
        fn an_act_on_parts_without_their_identities_is_refused() {
            let (answer, _) = super::together(4096, 0, Depth::Full, 0);

            assert!(matches!(answer.unwrap_err(), Unverified::Part { reason: SkipReason::CheckFailed, .. }));
        }

        #[test]
        fn a_single_item_names_no_part() {
            let rig = Rig::new(super::LINKED);
            let item = plan_item(1, Action::Remove(rig.at("home/link/inner")), 4096);

            let answer = super::rehearsed(&rig, &[item]);

            assert_eq!(answer, [Rehearsal::Skipped(SkipReason::ThroughLink)]);
        }

        #[test]
        fn a_refused_part_refuses_the_whole_item() {
            let setup = Setup::new(super::LINKED);
            let parts = ["home/cache/a.bin", "home/link/inner", "home/Desktop/b.txt"].map(|path| setup.at(path));
            let parts = fresher_core::Parts::new(parts.to_vec()).unwrap();
            let item = plan_item(1, Action::RemoveTogether(parts), 4096);

            let answer = crate::guard::verify_together(&item, &setup.cx(Purpose::Rehearse), Depth::Quick);

            assert!(matches!(answer, Err(Unverified::Part { reason: SkipReason::ThroughLink, .. })));
        }

        #[test]
        fn a_single_item_is_never_checked_as_parts() {
            let setup = tree();
            let item = remove(&setup, "home/cache/a.bin");

            let answer = crate::guard::verify_together(&item, &setup.cx(Purpose::Rehearse), Depth::Quick);

            assert_eq!(answer.unwrap_err(), Unverified::Skipped(SkipReason::CheckFailed));
        }

        #[test]
        fn an_act_on_an_item_without_an_identity_is_refused() {
            let setup = tree();

            let answer = check(&setup, &remove(&setup, "home/cache/a.bin"), Purpose::Act);

            assert_eq!(answer.unwrap_err(), SkipReason::CheckFailed);
        }

        #[test]
        fn a_locked_item_is_not_removable() {
            let setup = tree();
            let _flags = Flags::lock(&setup.at("home/cache/a.bin"));

            let answer = check(&setup, &remove(&setup, "home/cache/a.bin"), Purpose::Rehearse);

            assert!(matches!(answer.unwrap_err(), SkipReason::NotRemovable { .. }));
        }

        #[test]
        fn an_item_in_a_guarded_place_without_its_capability_is_refused() {
            let desktop = Capability::Folder(GuardedFolder::Desktop);
            let mut setup = tree();
            setup.guarded = vec![GuardedPlace { path: setup.at("home/Desktop"), capability: desktop }];
            setup.access = Setup::status(&[(desktop, Access::Denied)]);

            let answer = check(&setup, &remove(&setup, "home/Desktop/b.txt"), Purpose::Rehearse);

            assert_eq!(answer.unwrap_err(), SkipReason::MissingCapability { capability: desktop });
        }

        #[test]
        fn a_held_file_inside_a_folder_makes_it_in_use() {
            let mut setup = tree();
            setup.open = OpenSet::new(vec![(setup.physical("home/folder/inner"), "Preview".into())]);

            let answer = check(&setup, &remove(&setup, "home/folder"), Purpose::Rehearse);

            assert_eq!(answer.unwrap_err(), SkipReason::InUse { app: "Preview".into() });
        }

        #[test]
        fn a_held_folder_is_in_use() {
            let mut setup = tree();
            setup.open = OpenSet::new(vec![(setup.at("home/folder"), "Terminal".into())]);

            let answer = check(&setup, &remove(&setup, "home/folder"), Purpose::Rehearse);

            assert_eq!(answer.unwrap_err(), SkipReason::InUse { app: "Terminal".into() });
        }

        #[test]
        fn a_folder_that_grew_past_both_margins_is_grown() {
            let (answer, calls) = walked(MIB, Ok(MIB + 65 * MIB));

            assert_eq!(answer.unwrap_err(), Unverified::Skipped(SkipReason::Grown));
            assert_eq!(calls, 1);
        }

        #[test]
        fn a_folder_with_another_volume_inside_is_another_volume() {
            let (answer, _) = walked(MIB, Err(WalkStop::Skip(SkipReason::OtherVolume)));

            assert_eq!(answer.unwrap_err(), Unverified::Skipped(SkipReason::OtherVolume));
        }

        #[test]
        fn a_cancelled_walk_is_not_reached() {
            let (answer, _) = walked(MIB, Err(WalkStop::Cancelled));

            assert_eq!(answer.unwrap_err(), Unverified::Cancelled);
        }

        #[test]
        fn a_cancelled_walk_of_the_disk_is_not_reached() {
            let setup = tree();
            setup.cancel.cancel();
            let item = plan_item(1, Action::Remove(setup.at("home/folder")), MIB);

            let answer = verify(&item, &setup.cx(Purpose::Rehearse), Depth::Full);

            assert_eq!(answer.unwrap_err(), Unverified::Cancelled);
        }

        #[test]
        fn growth_is_told_from_the_growth_base_of_the_item() {
            let mut setup = tree();
            for (base, now, refused) in [(200, 200, false), (200, 300, true)] {
                let action = Action::Remove(setup.at("home/folder"));
                let item = crate::test_support::plan_item_grown_from(1, action, 0, base * MIB);
                setup.walk = Box::new(crate::test_support::FixedWalk::answering(Ok(now * MIB)));

                let answer = verify(&item, &setup.cx(Purpose::Rehearse), Depth::Full);

                let expected = refused.then_some(Unverified::Skipped(SkipReason::Grown));
                assert_eq!(answer.err(), expected, "{now} MiB now");
            }
        }

        #[test]
        fn growth_needs_both_margins() {
            assert!(!grown(4 * GROWTH_FLOOR, 5 * GROWTH_FLOOR));
            assert!(!grown(MIB, MIB + GROWTH_FLOOR));
            assert!(grown(MIB, MIB + GROWTH_FLOOR + 1));
            assert!(grown(4 * GROWTH_FLOOR, 5 * GROWTH_FLOOR + 1));
            assert!(grown(0, u64::MAX));
        }

        #[test]
        fn a_file_modified_after_the_scan_is_changed() {
            let setup = super::scanned();
            super::modify_at(&setup.at("home/cache/a.bin"), super::SCANNED + 1);

            let answer = super::bounded(&setup, Action::Remove(setup.at("home/cache/a.bin")), Depth::Full);

            assert_eq!(answer.unwrap_err(), Unverified::Skipped(SkipReason::Changed));
        }

        #[test]
        fn a_folder_whose_file_was_modified_after_the_scan_is_changed() {
            let setup = super::scanned();
            super::modify_at(&setup.at("home/folder/inner/c.bin"), super::SCANNED + 1);

            for action in [Action::Remove(setup.at("home/folder")), Action::Empty(setup.at("home/folder"))] {
                let answer = super::bounded(&setup, action.clone(), Depth::Full);

                assert_eq!(answer.unwrap_err(), Unverified::Skipped(SkipReason::Changed), "{action:?}");
            }
        }

        #[test]
        fn an_entry_without_a_time_under_a_bound_is_changed() {
            let mut setup = super::scanned();
            let newest = Some(fresher_core::Timestamp::from_secs(super::SCANNED));
            let measured = crate::guard::walk::Measured {
                allocated: 0,
                entries: 1,
                newest_modified: newest,
                unknown_modified: true,
            };
            setup.walk = Box::new(crate::test_support::FixedWalk::measuring(measured));

            let answer = super::bounded(&setup, Action::Remove(setup.at("home/folder")), Depth::Full);

            assert_eq!(answer.unwrap_err(), Unverified::Skipped(SkipReason::Changed));
        }

        #[test]
        fn one_changed_part_skips_the_whole_item() {
            let setup = super::scanned();
            super::modify_at(&setup.at("home/Desktop/b.txt"), super::SCANNED + 1);

            let answer = super::bounded_together(&setup);

            let changed = Unverified::Part { path: setup.at("home/Desktop/b.txt"), reason: SkipReason::Changed };
            assert_eq!(answer.unwrap_err(), changed);
        }

        #[test]
        fn a_tool_item_in_the_sandbox_is_refused() {
            let setup = tree();
            let command = ToolCommand::new(ToolId::new("docker").unwrap(), vec!["image".into(), "rm".into()]).unwrap();
            let docker = Capability::Tool(command.tool());
            let mut granted = setup;
            granted.access = Setup::status(&[(docker, Access::Granted)]);

            assert_eq!(verify_tool(&command, &granted.cx(Purpose::Act)), Err(SkipReason::NotInSandbox));
        }

        #[test]
        fn a_tool_item_has_no_path_to_verify() {
            let setup = tree();
            let command = ToolCommand::new(ToolId::new("docker").unwrap(), vec!["image".into()]).unwrap();

            let answer = check(&setup, &plan_item(1, Action::Tool(command), 4096), Purpose::Rehearse);

            assert_eq!(answer.unwrap_err(), SkipReason::CheckFailed);
        }
    }

    mod positive {
        use std::os::unix::fs::MetadataExt as _;

        use fresher_core::{Access, Capability, EntryKind, GuardedFolder, GuardedPlace, Rehearsal, SkipReason};

        use super::{MIB, check, frozen, remove, tree, walked};
        use crate::guard::Purpose;
        use crate::test_support::{Rig, Setup};

        #[test]
        fn an_untouched_item_verifies() {
            let setup = tree();
            let item = frozen(&setup, remove(&setup, "home/cache/a.bin"));

            let verified = check(&setup, &item, Purpose::Act).unwrap();

            assert_eq!(Some(verified.identity()), item.identity());
            assert_eq!(verified.placed().lexical, setup.at("home/cache/a.bin"));
            assert_eq!(verified.into_parts().0.metadata().ino(), item.identity().unwrap().file());
        }

        #[test]
        fn a_rehearsal_reads_the_identity() {
            let setup = tree();

            let verified = check(&setup, &remove(&setup, "home/folder"), Purpose::Rehearse).unwrap();

            let on_disk = std::fs::symlink_metadata(setup.at("home/folder")).unwrap();
            assert_eq!(verified.identity().file(), on_disk.ino());
            assert_eq!(verified.identity().device(), on_disk.dev());
            assert_eq!(verified.identity().kind(), EntryKind::Folder);
        }

        #[test]
        fn a_folder_that_grew_within_the_margin_passes() {
            assert!(walked(1024 * MIB, Ok(1124 * MIB)).0.is_ok());
            assert!(walked(MIB, Ok(61 * MIB)).0.is_ok());
        }

        #[test]
        fn parts_of_a_size_not_known_within_the_growth_base_verify_together() {
            let base = (0, 200 * MIB);

            let (answer, _) = super::together_grown_from(base, 2, fresher_core::Depth::Full, 100 * MIB);

            assert_eq!(answer.unwrap().len(), 2);
        }

        #[test]
        fn parts_that_grew_together_within_the_margin_pass_in_part_order() {
            let (answer, calls) = super::together(4096, 2, fresher_core::Depth::Full, 31 * MIB);

            let parts = answer.unwrap();
            assert_eq!(calls, 2);
            assert_eq!(parts.len(), 2);
            assert!(parts[0].placed().lexical.ends_with("home/cache/a.bin"));
            assert!(parts[1].placed().lexical.ends_with("home/Desktop/b.txt"));
        }

        #[test]
        fn the_refused_part_of_parts_is_named() {
            let rig = Rig::new(super::LINKED);
            let action = rig.together(&["home/cache/a.bin", "home/link/inner", "home/Desktop/b.txt"]);
            let item = crate::test_support::plan_item(1, action, 4096);

            let answer = super::rehearsed(&rig, &[item]);

            let part = rig.at("home/link/inner");
            assert_eq!(answer, [Rehearsal::SkippedPart { reason: SkipReason::ThroughLink, part }]);
        }

        #[test]
        fn a_quick_check_of_parts_does_not_walk() {
            let (answer, calls) = super::together(0, 2, fresher_core::Depth::Quick, u64::MAX);

            assert!(answer.is_ok());
            assert_eq!(calls, 0);
        }

        #[test]
        fn a_folder_that_shrank_passes() {
            assert!(walked(1024 * MIB, Ok(0)).0.is_ok());
        }

        #[test]
        fn quick_depth_does_not_walk() {
            let mut setup = tree();
            let walk = std::sync::Arc::new(crate::test_support::FixedWalk::answering(Ok(u64::MAX)));
            setup.walk = Box::new(std::sync::Arc::clone(&walk));

            assert!(check(&setup, &remove(&setup, "home/folder"), Purpose::Rehearse).is_ok());
            assert_eq!(walk.calls(), 0);
        }

        #[test]
        fn a_link_item_is_not_walked() {
            let mut setup = tree();
            std::os::unix::fs::symlink(setup.at("home/folder"), setup.at("home/link")).unwrap();
            let walk = std::sync::Arc::new(crate::test_support::FixedWalk::answering(Ok(u64::MAX)));
            setup.walk = Box::new(std::sync::Arc::clone(&walk));
            let item = crate::test_support::plan_item(1, fresher_core::Action::Remove(setup.at("home/link")), 0);

            assert!(crate::guard::verify(&item, &setup.cx(Purpose::Rehearse), fresher_core::Depth::Full).is_ok());
            assert_eq!(walk.calls(), 0);
        }

        #[test]
        fn a_full_check_of_the_disk_measures_the_folder() {
            let setup = tree();
            let item = crate::test_support::plan_item(1, fresher_core::Action::Remove(setup.at("home/folder")), 0);

            assert!(crate::guard::verify(&item, &setup.cx(Purpose::Rehearse), fresher_core::Depth::Full).is_ok());
        }

        #[test]
        fn an_unchanged_file_and_folder_pass_check_twelve() {
            let setup = super::scanned();

            for action in [
                fresher_core::Action::Remove(setup.at("home/cache/a.bin")),
                fresher_core::Action::Remove(setup.at("home/folder")),
                fresher_core::Action::Empty(setup.at("home/folder")),
            ] {
                assert!(super::bounded(&setup, action.clone(), fresher_core::Depth::Full).is_ok(), "{action:?}");
            }
            assert_eq!(super::bounded_together(&setup).unwrap().len(), 2);
        }

        #[test]
        fn an_item_without_a_bound_is_not_checked() {
            let setup = super::scanned();
            super::modify_at(&setup.at("home/cache/a.bin"), super::SCANNED + 1);
            let item = crate::test_support::plan_item(1, fresher_core::Action::Remove(setup.at("home/cache/a.bin")), 0);

            assert!(crate::guard::verify(&item, &setup.cx(Purpose::Rehearse), fresher_core::Depth::Full).is_ok());
        }

        #[test]
        fn a_quick_check_does_not_check_changes() {
            let setup = super::scanned();
            super::modify_at(&setup.at("home/cache/a.bin"), super::SCANNED + 1);
            let action = fresher_core::Action::Remove(setup.at("home/cache/a.bin"));

            assert!(super::bounded(&setup, action, fresher_core::Depth::Quick).is_ok());
        }

        #[test]
        fn a_status_change_alone_does_not_change_an_item() {
            use std::os::unix::fs::PermissionsExt as _;

            let setup = super::scanned();
            let file = setup.at("home/cache/a.bin");
            let status = |path| {
                let metadata = std::fs::metadata(path).unwrap();
                (metadata.ctime(), metadata.ctime_nsec())
            };
            let before = status(&file);
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();

            assert!(status(&file) > before);
            assert!(super::bounded(&setup, fresher_core::Action::Remove(file), fresher_core::Depth::Full).is_ok());
        }

        #[test]
        fn a_guarded_place_with_its_capability_passes() {
            let desktop = Capability::Folder(GuardedFolder::Desktop);
            let mut setup = tree();
            setup.guarded = vec![GuardedPlace { path: setup.at("home/Desktop"), capability: desktop }];
            setup.access = Setup::status(&[(desktop, Access::Granted)]);

            assert!(check(&setup, &remove(&setup, "home/Desktop/b.txt"), Purpose::Rehearse).is_ok());
        }
    }
}
