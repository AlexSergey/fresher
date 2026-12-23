//! The cleaner's two entry points: the rehearsal, which checks and does nothing, and the execution of a confirmed
//! plan, item by item in plan order, never in parallel.

use std::fs::{File, Metadata};
use std::path::{Path, PathBuf};
use std::slice;
use std::thread;
use std::time::Duration;

use fresher_core::{
    Action, CancelToken, CleanupContext, ConfirmedPlan, Depth, Ended, EntryKind, ItemDone, ItemOutcome, ItemProgress,
    OpenSet, PlanItem, Protection, Rehearsal, RunningSet, SkipReason,
};

use crate::CleanerPorts;
use crate::guard::Verified;
use crate::guard::walk::{HeldWalk, Measured, SizeWalk, WalkStop};
use crate::guard::{GuardContext, Purpose, Unverified, verify, verify_together, verify_tool};
use crate::paths::{Roots, expand_home};
use crate::reach::Reach;
use crate::remove::{Course, Removed, Tally, Way, delete, empty, run_tool, to_trash, together};
use crate::watch::{Phase, Watch, millis};

/// The snapshot of open files and running apps is taken again when this much time has passed on the clock.
pub(crate) const SNAPSHOT_AGE: Duration = Duration::from_secs(2);

/// What is in use at one moment: the open files under the roots and the running apps.
#[derive(Debug)]
struct InUse {
    open: OpenSet,
    running: RunningSet,
}

impl InUse {
    /// Both taken now; `None` when either cannot be: nothing is acted on without them.
    fn take(ports: &CleanerPorts, within: &[PathBuf]) -> Option<Self> {
        let open = ports.open_files.snapshot(within).ok()?;
        let running = RunningSet::new(ports.running.list().ok()?);
        Some(Self { open, running })
    }
}

/// The app's walk, telling the watch how many entries it read.
#[derive(Debug)]
struct WatchedWalk<'a>(&'a Watch);

impl SizeWalk for WatchedWalk<'_> {
    fn measure(
        &self,
        item: &File,
        metadata: &Metadata,
        device: u64,
        cancel: &CancelToken,
    ) -> Result<Measured, WalkStop> {
        let measured = HeldWalk.measure(item, metadata, device, cancel)?;
        self.0.walked(measured.entries);
        Ok(measured)
    }
}

/// What the cleaner was made with.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Cleaning<'a> {
    pub(crate) reach: &'a Reach,
    pub(crate) user: u32,
    pub(crate) home: &'a Path,
    pub(crate) system: &'a Protection,
    pub(crate) ports: &'a CleanerPorts,
    /// How long the watching thread waits before each look at the item in hand.
    pub(crate) look_every: Duration,
}

impl Cleaning<'_> {
    /// The roots an item may lie in: the plan's that the settings still hold, both read with `~` as the home.
    pub(crate) fn roots(&self, plan: &[PathBuf], current: &[PathBuf]) -> Roots {
        Roots::new(&expand_home(plan, self.home), &expand_home(current, self.home))
    }

    #[expect(clippy::too_many_arguments, reason = "each is one thing the guard checks against")]
    fn guard<'a>(
        &'a self,
        cx: &'a CleanupContext<'_>,
        roots: &'a Roots,
        in_use: &'a InUse,
        groups: &'a [u32],
        purpose: Purpose,
        walk: &'a dyn SizeWalk,
        cancel: &'a CancelToken,
    ) -> GuardContext<'a> {
        GuardContext {
            reach: self.reach,
            user: self.user,
            groups,
            system: self.system,
            protection: cx.protection,
            roots,
            access: cx.access,
            guarded: cx.guarded,
            open: &in_use.open,
            running: &in_use.running,
            purpose,
            walk,
            cancel,
        }
    }
}

/// Every check of every item, in order, and nothing done: one snapshot of open files and running apps, then each
/// item's identity or
/// why it would be skipped. It holds an unconfirmed plan's items and no `Act`, so it cannot call a removal. A snapshot
/// that cannot be taken skips every item (`CheckFailed`).
pub(crate) fn rehearse(
    cleaning: &Cleaning<'_>,
    plan_roots: &[PathBuf],
    items: &[PlanItem],
    cx: &CleanupContext<'_>,
    depth: Depth,
) -> Vec<Rehearsal> {
    let roots = cleaning.roots(plan_roots, cx.roots);
    let Some(in_use) = InUse::take(cleaning.ports, &roots.within()) else {
        return items.iter().map(|_| Rehearsal::Skipped(SkipReason::CheckFailed)).collect();
    };
    let never = CancelToken::new();
    let groups = cleaning.ports.groups.groups(&never);
    let guard = cleaning.guard(cx, &roots, &in_use, &groups, Purpose::Rehearse, &HeldWalk, &never);
    let rehearse_one = |item: &PlanItem| match item.action() {
        Action::Tool(command) => match verify_tool(command, &guard) {
            Ok(()) => Rehearsal::Passed(None),
            Err(reason) => Rehearsal::Skipped(reason),
        },
        Action::Remove(_) | Action::Empty(_) => match verify(item, &guard, depth) {
            Ok(verified) => Rehearsal::Passed(Some(verified.identity())),
            Err(unverified) => refused(unverified),
        },
        Action::RemoveTogether(_) => match verify_together(item, &guard, depth) {
            Ok(parts) => Rehearsal::PassedTogether(parts.iter().map(Verified::identity).collect()),
            Err(unverified) => refused(unverified),
        },
    };
    items.iter().map(rehearse_one).collect()
}

/// Acts on the confirmed plan's items one at a time, in plan order: the cancel token (once set, every remaining item
/// is `NotReached` and no snapshot is taken), the snapshot of open files taken again when `SNAPSHOT_AGE` has passed,
/// every check with the folder walk, then the item's removal; `out` gets each item's end before the next one starts. A
/// snapshot that cannot be taken skips every item from then on (`CheckFailed`): nothing is acted on without it. In a
/// dry run every check still runs and every item that passes them ends `DryRun`: nothing is acted on. A thread watches
/// the item in hand: it tells `progress` of one that takes long, never after that item's end, and the log. It ends
/// with the cleanup and touches nothing; without it the cleanup runs the same.
pub(crate) fn execute(
    cleaning: &Cleaning<'_>,
    plan: &ConfirmedPlan,
    cx: &CleanupContext<'_>,
    cancel: &CancelToken,
    progress: &(dyn Fn(ItemProgress) + Sync),
    out: &mut dyn FnMut(ItemDone),
) -> Ended {
    let (watch, tally) = (Watch::default(), Tally::default());
    let look = || watch.run(cleaning.look_every, &*cleaning.ports.clock, &tally, progress);
    thread::scope(|scope| {
        let _ending = watch.ending();
        let watching = thread::Builder::new().name("fresher-cleanup-watch".into());
        if let Err(error) = watching.spawn_scoped(scope, look) {
            tracing::warn!(%error, "the progress of a slow item of this cleanup will not be told");
        }
        execute_watched(cleaning, plan, cx, cancel, &watch, &tally, out)
    })
}

/// `execute`, telling `watch` of each item and `tally` of what went of it.
fn execute_watched(
    cleaning: &Cleaning<'_>,
    plan: &ConfirmedPlan,
    cx: &CleanupContext<'_>,
    cancel: &CancelToken,
    watch: &Watch,
    tally: &Tally,
    out: &mut dyn FnMut(ItemDone),
) -> Ended {
    let ports = cleaning.ports;
    let walk = WatchedWalk(watch);
    let began = ports.clock.now();
    tracing::info!(items = plan.items().len(), method = ?plan.method(), "a cleanup began");
    let roots = cleaning.roots(plan.plan().roots(), cx.roots);
    let within = roots.within();
    let groups = ports.groups.groups(cancel);
    let mut snapshot = InUse::take(ports, &within);
    let mut taken = ports.clock.now();
    for (index, item) in (0..).zip(plan.items()) {
        let now = ports.clock.now();
        tally.start();
        watch.begin(index, item, now);
        let old = now.duration_since(taken).map_or(true, |age| age >= SNAPSHOT_AGE);
        if old && !cancel.is_cancelled() {
            snapshot = snapshot.and_then(|_| InUse::take(ports, &within));
            taken = now;
        }
        let removed = if cancel.is_cancelled() {
            Removed::ended(ItemOutcome::NotReached)
        } else if let Some(in_use) = &snapshot {
            let guard = cleaning.guard(cx, &roots, in_use, &groups, Purpose::Act, &walk, cancel);
            act_on(item, &guard, plan, ports, watch, tally)
        } else {
            Removed::ended(ItemOutcome::Skipped { reason: SkipReason::CheckFailed })
        };
        if let Some(slow) = watch.end(ports.clock.now()) {
            slow.log(removed.outcome.recorded(removed.status));
        }
        out(ItemDone {
            index,
            finding: item.finding(),
            sizes: item.sizes(),
            outcome: removed.outcome,
            trashed: removed.trashed,
            status: removed.status,
            went: removed.went,
        });
    }
    let ended = if cancel.is_cancelled() { Ended::Cancelled } else { Ended::Completed };
    let took = ports.clock.now().duration_since(began).unwrap_or_default();
    tracing::info!(?ended, took_ms = millis(took), "a cleanup ended");
    ended
}

/// One item: every check right before the act, then the removal its action and the plan's method call for. An item of
/// several paths passes every check on every part before its first part is acted on. A reach that does not act (the
/// dry run) ends an item that passed every check `DryRun`, before any act: no tool runs, nothing is moved, emptied or
/// deleted.
fn act_on(
    item: &PlanItem,
    guard: &GuardContext<'_>,
    plan: &ConfirmedPlan,
    ports: &CleanerPorts,
    watch: &Watch,
    tally: &Tally,
) -> Removed {
    let act = plan.act();
    let course = Course { cancel: guard.cancel, tally };
    let phase = Phase::removing(item.action(), plan.permanent().is_some());
    if let Action::Tool(command) = item.action() {
        return match verify_tool(command, guard) {
            #[cfg(debug_assertions)]
            Ok(()) if !guard.reach.acts() => Removed::ended(ItemOutcome::Skipped { reason: SkipReason::DryRun }),
            Ok(()) => {
                watch.passed(ports.clock.now(), phase);
                run_tool(command, act, &*ports.commands)
            }
            Err(reason) => Removed::ended(ItemOutcome::Skipped { reason }),
        };
    }
    let way = match plan.permanent() {
        Some(consent) => Way::Permanent(consent),
        None => Way::Trash(&*ports.trash),
    };
    if matches!(item.action(), Action::RemoveTogether(_)) {
        let verified = match verify_together(item, guard, Depth::Full) {
            Ok(verified) => verified,
            Err(unverified) => return not_verified(unverified),
        };
        #[cfg(debug_assertions)]
        if !guard.reach.acts() {
            drop(verified);
            return Removed::ended(ItemOutcome::Skipped { reason: SkipReason::DryRun });
        }
        tally.expect(match way {
            Way::Trash(_) => count(verified.len()),
            Way::Permanent(_) => to_delete(&verified, watch),
        });
        watch.passed(ports.clock.now(), phase);
        return together(verified, act, way, course);
    }
    let verified = match verify(item, guard, Depth::Full) {
        Ok(verified) => verified,
        Err(unverified) => return not_verified(unverified),
    };
    #[cfg(debug_assertions)]
    if !guard.reach.acts() {
        drop(verified);
        return Removed::ended(ItemOutcome::Skipped { reason: SkipReason::DryRun });
    }
    if matches!(way, Way::Permanent(_)) {
        let entries = to_delete(slice::from_ref(&verified), watch);
        // An emptied folder stays.
        let stays = u64::from(matches!(item.action(), Action::Empty(_)));
        tally.expect(entries.saturating_sub(stays));
    }
    watch.passed(ports.clock.now(), phase);
    match (item.action(), way) {
        (Action::Empty(_), way) => empty(verified, act, way, course),
        (Action::Remove(_), Way::Permanent(consent)) => delete(verified, act, consent, course),
        (Action::Remove(_), Way::Trash(trash)) => to_trash(verified, act, trash),
        // `verify` refuses both before this: neither is ever acted on as a single path.
        (Action::RemoveTogether(_) | Action::Tool(_), _) => {
            Removed::ended(ItemOutcome::Skipped { reason: SkipReason::CheckFailed })
        }
    }
}

/// How many entries go when the verified `parts` are deleted: those the check's walks read, and each part that is a
/// link, which is not walked.
fn to_delete(parts: &[Verified], watch: &Watch) -> u64 {
    let links = parts.iter().filter(|part| part.identity().kind() == EntryKind::Symlink).count();
    watch.entries().saturating_add(count(links))
}

fn count(parts: usize) -> u64 {
    u64::try_from(parts).unwrap_or(u64::MAX)
}

/// A rehearsal's answer for an item that did not pass the guard: its reason, with the refused part of an item of
/// several paths; a cancel during the walk is `CheckFailed`.
fn refused(unverified: Unverified) -> Rehearsal {
    match unverified {
        Unverified::Skipped(reason) => Rehearsal::Skipped(reason),
        Unverified::Part { path, reason } => Rehearsal::SkippedPart { reason, part: path },
        Unverified::Cancelled => Rehearsal::Skipped(SkipReason::CheckFailed),
    }
}

/// The end of an item that did not pass the guard: skipped with the check's reason, or not reached on a cancel.
fn not_verified(unverified: Unverified) -> Removed {
    match unverified {
        Unverified::Skipped(reason) | Unverified::Part { reason, .. } => {
            Removed::ended(ItemOutcome::Skipped { reason })
        }
        Unverified::Cancelled => Removed::ended(ItemOutcome::NotReached),
    }
}

#[cfg(test)]
mod tests {
    use fresher_core::{Action, ToolCommand, ToolId};

    use crate::test_support::Rig;

    const TREE: &str = r#"
            [[file]]
            path = "home/a.bin"
            [[file]]
            path = "home/b.bin"
            [[file]]
            path = "home/c.bin"
            [[file]]
            path = "home/cache/inner/d.bin"
            [[file]]
            path = "outside/keep.txt"
            [[symlink]]
            path = "home/cache/to-outside"
            target = "../../outside"
            "#;

    fn rig() -> Rig {
        Rig::new(TREE)
    }

    /// The same tree with no sandbox marker, under a cleaner that checks and acts on nothing.
    #[cfg(debug_assertions)]
    fn dry_rig() -> Rig {
        Rig::dry_run(TREE)
    }

    /// A file, a folder, a folder to empty and the tool: one of each act.
    #[cfg(debug_assertions)]
    fn every_act(rig: &Rig) -> Vec<Action> {
        vec![
            Action::Remove(rig.at("home/a.bin")),
            Action::Remove(rig.at("home/cache")),
            Action::Empty(rig.at("home/cache")),
            tool(),
        ]
    }

    fn tool() -> Action {
        Action::Tool(ToolCommand::new(ToolId::new("docker").unwrap(), vec!["image".into(), "rm".into()]).unwrap())
    }

    fn files(rig: &Rig) -> Vec<Action> {
        ["home/a.bin", "home/b.bin", "home/c.bin"].map(|path| Action::Remove(rig.at(path))).into()
    }

    mod negative {
        use std::time::Duration;

        use fresher_core::{
            Action, CancelToken, Cleaner as _, Depth, Ended, ItemOutcome, Method, Protection, Rehearsal, SkipReason,
        };
        use fresher_testing::{FakeOpenFiles, FakeRunningApps};

        use super::{files, rig, tool};
        use crate::test_support::{listing, plan_item};

        #[test]
        fn a_rehearsal_changes_nothing() {
            let rig = rig();
            let before = listing(rig.setup.tree.root());
            let actions = vec![
                Action::Remove(rig.at("home/a.bin")),
                Action::Remove(rig.at("home/cache")),
                Action::Empty(rig.at("home/cache")),
                Action::Remove(rig.at("home/cache/to-outside")),
                tool(),
            ];
            let items: Vec<_> = (1..).zip(actions).map(|(id, action)| plan_item(id, action, 4096)).collect();
            let roots = vec![rig.setup.tree.root().to_path_buf()];

            for depth in [Depth::Quick, Depth::Full] {
                let rehearsed = rig.cleaner.rehearse(&roots, &items, &rig.cx(), depth);
                assert_eq!(rehearsed[4], Rehearsal::Skipped(SkipReason::NotInSandbox));
                assert!(rehearsed[..4].iter().all(|answer| matches!(answer, Rehearsal::Passed(Some(_)))));
            }

            assert_eq!(listing(rig.setup.tree.root()), before);
            assert_eq!(rig.trash.moved(), Vec::<std::path::PathBuf>::new());
            assert_eq!(rig.runner.calls(), Vec::<String>::new());
        }

        #[test]
        #[cfg(debug_assertions)]
        fn a_dry_run_moves_empties_deletes_and_runs_nothing() {
            let rig = super::dry_rig();
            let before = listing(rig.setup.tree.root());
            let mut actions = super::every_act(&rig);
            actions.push(Action::Remove(rig.at("home/cache/to-outside")));

            for method in [Method::Trash, Method::Permanent] {
                for item in rig.items(actions.clone()) {
                    let (done, ended) = rig.execute(&[item], method, &CancelToken::new());

                    assert_eq!(done[0].outcome, ItemOutcome::Skipped { reason: SkipReason::DryRun }, "{method:?}");
                    assert_eq!(done[0].trashed, Vec::new());
                    assert_eq!(ended, Ended::Completed);
                }
            }

            assert_eq!(listing(rig.setup.tree.root()), before);
            assert_eq!(rig.trash.moved(), Vec::<std::path::PathBuf>::new());
            assert_eq!(rig.runner.calls(), Vec::<String>::new());
        }

        #[test]
        #[cfg(debug_assertions)]
        fn a_dry_run_still_skips_what_a_check_refuses() {
            use fresher_core::{ToolCommand, ToolId};

            let mut rig = super::dry_rig();
            let forced =
                ToolCommand::new(ToolId::new("docker").unwrap(), vec!["image".into(), "rm".into(), "--force".into()])
                    .unwrap();
            let items = rig.items(vec![
                Action::Remove(rig.at("home/cache/to-outside/keep.txt")),
                Action::Remove(rig.at("home/a.bin")),
                Action::Remove(rig.at("home/b.bin")),
                Action::Tool(forced),
                Action::Remove(rig.at("home/c.bin")),
            ]);
            // Ignored and held open once the plan is made: each item passed its rehearsal.
            rig.setup.protection = Protection::default().with_ignored(&[rig.at("home/a.bin")]).unwrap();
            rig.open_files.hold(rig.at("home/b.bin"), "Preview");
            let before = listing(rig.setup.tree.root());

            let (done, _) = rig.execute(&items[..4], Method::Permanent, &CancelToken::new());
            let home = vec![rig.at("home")];
            let cx = fresher_core::CleanupContext { roots: &home, ..rig.cx() };
            let plan = crate::test_support::confirmed(&rig.setup, &items[4..], Method::Permanent);
            let mut outside = Vec::new();
            rig.cleaner.execute(plan, &cx, &CancelToken::new(), &|_| {}, &mut |item| outside.push(item.outcome));

            let outcomes: Vec<_> = done.into_iter().map(|item| item.outcome).chain(outside).collect();
            let skipped = |reason| ItemOutcome::Skipped { reason };
            assert_eq!(
                outcomes,
                [
                    skipped(SkipReason::ThroughLink),
                    skipped(SkipReason::Ignored),
                    skipped(SkipReason::InUse { app: "Preview".into() }),
                    skipped(SkipReason::ForcedTool),
                    // The root `c.bin` was planned under is no longer a scan root: removed since the plan was made.
                    skipped(SkipReason::OutsideRoots),
                ]
            );
            assert_eq!(listing(rig.setup.tree.root()), before);
            assert_eq!(rig.runner.calls(), Vec::<String>::new());
        }

        #[test]
        #[cfg(debug_assertions)]
        fn a_cancelled_dry_run_leaves_the_rest_not_reached() {
            let cancel = CancelToken::new();
            let rig = super::dry_rig();
            let items = rig.items(files(&rig));
            let plan = crate::test_support::confirmed(&rig.setup, &items, Method::Trash);
            let mut done = Vec::new();

            let ended = rig.cleaner.execute(plan, &rig.cx(), &cancel, &|_| {}, &mut |item| {
                done.push(item.outcome);
                cancel.cancel();
            });

            let dry_run = ItemOutcome::Skipped { reason: SkipReason::DryRun };
            assert_eq!(done, [dry_run, ItemOutcome::NotReached, ItemOutcome::NotReached]);
            assert_eq!(ended, Ended::Cancelled);
        }

        #[test]
        fn a_cancel_leaves_every_later_item_not_reached() {
            let cancel = CancelToken::new();
            let rig = rig().meddling({
                let cancel = cancel.clone();
                move || cancel.cancel()
            });
            let items = rig.items(files(&rig));

            let (done, ended) = rig.execute(&items, Method::Trash, &cancel);

            let outcomes: Vec<_> = done.iter().map(|item| item.outcome.clone()).collect();
            assert_eq!(outcomes, [ItemOutcome::Moved, ItemOutcome::NotReached, ItemOutcome::NotReached]);
            assert_eq!(ended, Ended::Cancelled);
            assert!(rig.at("home/b.bin").exists() && rig.at("home/c.bin").exists());
        }

        #[test]
        fn a_cancel_takes_no_more_snapshots_for_the_items_left() {
            let cancel = CancelToken::new();
            let rig = rig();
            let clock = std::sync::Arc::clone(&rig.clock);
            let items = rig.items(files(&rig));
            let plan = crate::test_support::confirmed(&rig.setup, &items, Method::Trash);
            let snapshots = rig.open_files.snapshots();
            let mut done = Vec::new();

            rig.cleaner.execute(plan, &rig.cx(), &cancel, &|_| {}, &mut |item| {
                done.push(item.outcome);
                cancel.cancel();
                clock.advance(Duration::from_secs(60));
            });

            assert_eq!(done, [ItemOutcome::Moved, ItemOutcome::NotReached, ItemOutcome::NotReached]);
            assert_eq!(rig.open_files.snapshots() - snapshots, 1);
        }

        #[test]
        fn an_item_that_fails_its_check_is_skipped_and_the_next_goes_on() {
            let mut rig = rig();
            let items = rig.items(files(&rig));
            rig.setup.protection = Protection::new(vec![rig.at("home/a.bin")], vec![], vec![]).unwrap();

            let (done, ended) = rig.execute(&items, Method::Trash, &CancelToken::new());

            assert_eq!(done[0].outcome, ItemOutcome::Skipped { reason: SkipReason::Protected });
            assert_eq!(done[1].outcome, ItemOutcome::Moved);
            assert_eq!(done[2].outcome, ItemOutcome::Moved);
            assert_eq!(ended, Ended::Completed);
            assert!(rig.at("home/a.bin").exists());
        }

        #[test]
        fn a_failed_snapshot_acts_on_nothing() {
            let rig = rig().with_open_files(FakeOpenFiles::failing());
            let items: Vec<_> = (1..).zip(files(&rig)).map(|(id, action)| plan_item(id, action, 4096)).collect();
            let before = listing(rig.setup.tree.root());

            let (done, _) = rig.execute(&items, Method::Permanent, &CancelToken::new());
            let rehearsed =
                rig.cleaner.rehearse(&[rig.setup.tree.root().to_path_buf()], &items, &rig.cx(), Depth::Full);

            assert!(done.iter().all(|item| item.outcome == ItemOutcome::Skipped { reason: SkipReason::CheckFailed }));
            assert!(rehearsed.iter().all(|answer| *answer == Rehearsal::Skipped(SkipReason::CheckFailed)));
            assert_eq!(listing(rig.setup.tree.root()), before);
        }

        #[test]
        fn an_item_a_running_app_owns_is_skipped_as_in_use() {
            let notes = fresher_testing::running_app("Notes", &["b.bin"]).unwrap();
            // Not running when the plan is made, running when the cleanup starts.
            let rig = rig().with_running(FakeRunningApps::new(Vec::new()).then(vec![notes]));
            let items = rig.items(files(&rig));

            let (done, ended) = rig.execute(&items, Method::Trash, &CancelToken::new());

            let outcomes: Vec<_> = done.iter().map(|item| item.outcome.clone()).collect();
            let in_use = ItemOutcome::Skipped { reason: SkipReason::InUse { app: "Notes".into() } };
            assert_eq!(outcomes, [ItemOutcome::Moved, in_use, ItemOutcome::Moved]);
            assert_eq!(ended, Ended::Completed);
            assert!(rig.at("home/b.bin").exists());
        }

        #[test]
        fn a_failed_listing_of_the_running_apps_acts_on_nothing() {
            let rig = rig().with_running(FakeRunningApps::failing("the process table cannot be read"));
            let items: Vec<_> = (1..).zip(files(&rig)).map(|(id, action)| plan_item(id, action, 4096)).collect();
            let before = listing(rig.setup.tree.root());

            let (done, _) = rig.execute(&items, Method::Trash, &CancelToken::new());
            let rehearsed =
                rig.cleaner.rehearse(&[rig.setup.tree.root().to_path_buf()], &items, &rig.cx(), Depth::Full);

            assert!(done.iter().all(|item| item.outcome == ItemOutcome::Skipped { reason: SkipReason::CheckFailed }));
            assert!(rehearsed.iter().all(|answer| *answer == Rehearsal::Skipped(SkipReason::CheckFailed)));
            assert_eq!(listing(rig.setup.tree.root()), before);
        }

        #[test]
        fn an_app_started_after_the_first_snapshot_is_seen_after_two_seconds() {
            let preview = fresher_testing::running_app("Preview", &["c.bin"]).unwrap();
            let rig = rig().with_running(FakeRunningApps::new(Vec::new()).then(vec![preview]));
            let clock = std::sync::Arc::clone(&rig.clock);
            let rig = rig.meddling(move || clock.advance(Duration::from_secs(2)));
            let items = rig.items(files(&rig));
            let listed = rig.running.calls();

            let (done, _) = rig.execute(&items, Method::Trash, &CancelToken::new());

            assert_eq!(done[1].outcome, ItemOutcome::Moved);
            assert_eq!(done[2].outcome, ItemOutcome::Skipped { reason: SkipReason::InUse { app: "Preview".into() } });
            assert_eq!(rig.running.calls() - listed, 2);
        }

        #[test]
        fn a_file_opened_after_the_first_snapshot_is_seen_after_two_seconds() {
            let rig = rig();
            let (clock, open_files) = (std::sync::Arc::clone(&rig.clock), std::sync::Arc::clone(&rig.open_files));
            let (b, c) = (rig.at("home/b.bin"), rig.at("home/c.bin"));
            let rig = rig.meddling(move || {
                open_files.hold(b.clone(), "Preview");
                open_files.hold(c.clone(), "Preview");
                clock.advance(Duration::from_secs(2));
            });
            let mut items = rig.items(files(&rig));
            items.truncate(2);
            let snapshots = rig.open_files.snapshots();

            let (done, _) = rig.execute(&items, Method::Trash, &CancelToken::new());

            assert_eq!(done[0].outcome, ItemOutcome::Moved);
            assert_eq!(done[1].outcome, ItemOutcome::Skipped { reason: SkipReason::InUse { app: "Preview".into() } });
            assert_eq!(rig.open_files.snapshots() - snapshots, 2);
        }

        #[test]
        fn a_file_opened_within_two_seconds_is_not_seen_yet() {
            let rig = rig();
            let (clock, open_files) = (std::sync::Arc::clone(&rig.clock), std::sync::Arc::clone(&rig.open_files));
            let b = rig.at("home/b.bin");
            let rig = rig.meddling(move || {
                open_files.hold(b.clone(), "Preview");
                clock.advance(Duration::from_millis(1_999));
            });
            let items = rig.items(files(&rig));
            let snapshots = rig.open_files.snapshots();

            let (done, _) = rig.execute(&items[..2], Method::Trash, &CancelToken::new());

            assert_eq!(done[1].outcome, ItemOutcome::Moved);
            assert_eq!(rig.open_files.snapshots() - snapshots, 1);
        }

        #[test]
        fn a_tool_item_never_runs_in_the_sandbox() {
            let rig = rig();
            let items = vec![plan_item(1, tool(), 100)];

            let (done, _) = rig.execute(&items, Method::Trash, &CancelToken::new());

            assert_eq!(done[0].outcome, ItemOutcome::Skipped { reason: SkipReason::NotInSandbox });
            assert_eq!(rig.runner.calls(), Vec::<String>::new());
        }

        #[test]
        fn an_item_without_an_identity_is_not_acted_on() {
            let rig = rig();
            let items = vec![plan_item(1, Action::Remove(rig.at("home/a.bin")), 4096)];

            let (done, _) = rig.execute(&items, Method::Permanent, &CancelToken::new());

            assert_eq!(done[0].outcome, ItemOutcome::Skipped { reason: SkipReason::CheckFailed });
            assert!(rig.at("home/a.bin").exists());
        }

        #[test]
        fn a_root_written_with_a_tilde_is_read_under_the_home() {
            let rig = rig();
            let items = rig.items(files(&rig));
            let tilde = vec![std::path::PathBuf::from("~")];
            let cx = fresher_core::CleanupContext { roots: &tilde, ..rig.cx() };
            let plan = crate::test_support::confirmed(&rig.setup, &items[..1], Method::Trash);
            let mut done = Vec::new();

            rig.cleaner.execute(plan, &cx, &CancelToken::new(), &|_| {}, &mut |item| done.push(item));

            assert_eq!(done[0].outcome, ItemOutcome::Moved);
        }

        #[test]
        fn a_root_that_cannot_be_made_canonical_acts_on_nothing() {
            let rig = rig();
            let items = rig.items(files(&rig));
            for roots in [vec![std::path::PathBuf::from("home")], vec![std::path::PathBuf::from("~/gone")]] {
                let cx = fresher_core::CleanupContext { roots: &roots, ..rig.cx() };
                let plan = crate::test_support::confirmed_over(&roots, &items, Method::Permanent);
                let mut done = Vec::new();

                rig.cleaner.execute(plan, &cx, &CancelToken::new(), &|_| {}, &mut |item| done.push(item));

                assert!(done.iter().all(|item| matches!(item.outcome, ItemOutcome::Skipped { .. })));
            }
            assert!(rig.at("home/a.bin").exists());
        }

        #[test]
        fn the_systems_protection_applies_when_the_context_has_none() {
            let rig = rig().with_system(|rig| Protection::new(vec![rig.at("home/a.bin")], vec![], vec![]).unwrap());
            let items: Vec<_> = (1..).zip(files(&rig)).map(|(id, action)| plan_item(id, action, 4096)).collect();

            let rehearsed =
                rig.cleaner.rehearse(&[rig.setup.tree.root().to_path_buf()], &items, &rig.cx(), Depth::Full);
            let (done, _) = rig.execute(&items, Method::Permanent, &CancelToken::new());

            assert!(matches!(rehearsed[0], Rehearsal::Skipped(SkipReason::NotInSandbox | SkipReason::Protected)));
            assert!(matches!(done[0].outcome, ItemOutcome::Skipped { .. }));
            assert!(rig.at("home/a.bin").exists());
        }

        #[test]
        fn a_root_no_longer_scanned_acts_on_nothing() {
            let rig = rig();
            let items = rig.items(files(&rig));
            let other = vec![rig.at("home")];
            let cx = fresher_core::CleanupContext { roots: &other, ..rig.cx() };
            let plan = crate::test_support::confirmed(&rig.setup, &items, Method::Permanent);
            let mut done = Vec::new();

            rig.cleaner.execute(plan, &cx, &CancelToken::new(), &|_| {}, &mut |item| done.push(item));

            assert!(done.iter().all(|item| item.outcome == ItemOutcome::Skipped { reason: SkipReason::NotInSandbox }));
            assert!(rig.at("home/a.bin").exists());
        }

        #[test]
        fn an_item_of_a_walked_place_held_open_at_the_act_is_skipped_as_in_use() {
            // A temporary folder outside the home, a root of the cleanup as a walked place is.
            let rig = crate::test_support::Rig::new(
                "[[file]]\npath = \"home/a.bin\"\n[[file]]\npath = \"T/held.tmp\"\n\
                 [[file]]\npath = \"T/build/out.o\"\n[[file]]\npath = \"T/old.tmp\"\n",
            );
            // The sandbox's check 1 wants a marker at or below the root the item is placed in.
            rig.setup.tree.mark_sandbox(std::path::Path::new("T")).unwrap();
            let actions = ["T/held.tmp", "T/build", "T/old.tmp"].map(|path| Action::Remove(rig.at(path))).into();
            let items = rig.items(actions);
            rig.open_files.hold(rig.at("T/held.tmp"), "Editor");
            rig.open_files.hold(rig.at("T/build/out.o"), "Compiler");
            let roots = vec![rig.at("home"), rig.at("T")];
            let cx = fresher_core::CleanupContext { roots: &roots, ..rig.cx() };
            let plan = crate::test_support::confirmed_over(&roots, &items, Method::Trash);
            let mut done = Vec::new();

            rig.cleaner.execute(plan, &cx, &CancelToken::new(), &|_| {}, &mut |item| done.push(item));

            let outcomes: Vec<_> = done.iter().map(|item| item.outcome.clone()).collect();
            let in_use = |app: &str| ItemOutcome::Skipped { reason: SkipReason::InUse { app: app.into() } };
            assert_eq!(outcomes, [in_use("Editor"), in_use("Compiler"), ItemOutcome::Moved]);
            assert!(rig.at("T/held.tmp").exists() && rig.at("T/build/out.o").exists());
            assert!(!rig.at("T/old.tmp").exists());
        }
    }

    mod positive {
        use fresher_core::{
            Action, CancelToken, Cleaner as _, Depth, Ended, ItemOutcome, Method, Rehearsal, SkipReason,
        };

        use super::{files, rig};
        use crate::test_support::{DiskImage, plan_item};

        #[test]
        fn items_go_in_plan_order_one_at_a_time() {
            let rig = rig();
            let items = rig.items(files(&rig));
            let plan = crate::test_support::confirmed(&rig.setup, &items, Method::Trash);
            let mut seen = Vec::new();

            let ended = rig.cleaner.execute(plan, &rig.cx(), &CancelToken::new(), &|_| {}, &mut |item| {
                seen.push((item.index, item.finding.get(), rig.trash.moved().len(), item.outcome));
            });

            assert_eq!(ended, Ended::Completed);
            assert_eq!(
                seen,
                [(0, 1, 1, ItemOutcome::Moved), (1, 2, 2, ItemOutcome::Moved), (2, 3, 3, ItemOutcome::Moved)]
            );
            assert_eq!(
                rig.trash.moved(),
                files(&rig).iter().map(|action| crate::test_support::physical_of(&rig, action)).collect::<Vec<_>>()
            );
        }

        #[test]
        fn the_trash_method_moves_and_the_permanent_method_deletes() {
            let rig = rig();
            let items = rig.items(vec![Action::Remove(rig.at("home/a.bin")), Action::Empty(rig.at("home/cache"))]);

            let (moved, _) = rig.execute(&items[..1], Method::Trash, &CancelToken::new());
            let (deleted, _) = rig.execute(&items[1..], Method::Permanent, &CancelToken::new());

            assert_eq!(moved[0].outcome, ItemOutcome::Moved);
            assert_eq!(moved[0].trashed[0].original, rig.at("home/a.bin"));
            assert_eq!(deleted[0].outcome, ItemOutcome::Emptied { moved: 2, skipped: 0 });
            assert_eq!(deleted[0].trashed, Vec::new());
            assert_eq!(rig.trash.moved().len(), 1);
            assert!(rig.at("home/cache").is_dir() && rig.at("outside/keep.txt").exists());
        }

        #[test]
        #[cfg(debug_assertions)]
        fn a_dry_run_rehearses_and_ends_every_item_dry_run_without_a_marker() {
            let rig = super::dry_rig();
            let roots = vec![rig.setup.tree.root().to_path_buf()];
            let mut sandbox = super::dry_rig();
            sandbox.cleaner.reach = crate::reach::Reach::Sandbox;
            let actions = super::every_act(&rig);
            let items: Vec<_> = (1..).zip(actions).map(|(id, action)| plan_item(id, action, 4096)).collect();

            for depth in [Depth::Quick, Depth::Full] {
                let rehearsed = rig.cleaner.rehearse(&roots, &items, &rig.cx(), depth);
                assert!(rehearsed[..3].iter().all(|answer| matches!(answer, Rehearsal::Passed(Some(_)))), "{depth:?}");
                assert_eq!(rehearsed[3], Rehearsal::Passed(None));
            }
            let sandboxed = sandbox.cleaner.rehearse(
                &[sandbox.setup.tree.root().to_path_buf()],
                &sandbox.items(super::every_act(&sandbox)),
                &sandbox.cx(),
                Depth::Full,
            );
            assert!(sandboxed.iter().all(|answer| *answer == Rehearsal::Skipped(SkipReason::NotInSandbox)));

            let items = rig.items(super::every_act(&rig));
            let (done, ended) = rig.execute(&items, Method::Trash, &CancelToken::new());

            let seen: Vec<_> = done.iter().map(|item| (item.index, item.finding.get(), item.outcome.clone())).collect();
            let dry_run = ItemOutcome::Skipped { reason: SkipReason::DryRun };
            assert_eq!(
                seen,
                [(0, 1, dry_run.clone()), (1, 2, dry_run.clone()), (2, 3, dry_run.clone()), (3, 4, dry_run)]
            );
            assert_eq!(ended, Ended::Completed);
        }

        #[test]
        fn a_full_rehearsal_reports_what_would_happen_with_the_folder_walk() {
            let rig = rig();
            let roots = vec![rig.setup.tree.root().to_path_buf()];
            let items = vec![plan_item(1, Action::Remove(rig.at("home/cache")), 4096)];
            let Some(_image) = DiskImage::mount_at(&rig.at("home/cache/inner/mounted")) else { return };

            let quick = rig.cleaner.rehearse(&roots, &items, &rig.cx(), Depth::Quick);
            let full = rig.cleaner.rehearse(&roots, &items, &rig.cx(), Depth::Full);

            assert!(matches!(quick[0], Rehearsal::Passed(Some(_))));
            assert_eq!(full[0], Rehearsal::Skipped(SkipReason::OtherVolume));
        }
    }

    mod groups;
    mod progress;
    mod timing;
    mod together;
}
