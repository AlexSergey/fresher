//! The item a cleanup has in hand, watched by a thread of its own: it tells the progress of an item that takes long,
//! and the session log of the time ([`log`]). It only looks: the cleanup runs the same without it.

mod log;

use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime};

use fresher_core::{Action, CategoryId, Clock, ItemProgress, ItemStage, PlanItem};

use crate::remove::Tally;

pub(crate) use log::{SlowItem, millis};

/// An item in hand for at least this long has its progress told, and gets a line in the log when it ends; the log
/// keeps a bounded number of lines, so the quick ones get none.
pub(crate) const SLOW_ITEM: Duration = Duration::from_secs(5);
/// How long the watching thread waits before each look at the item in hand.
pub(crate) const LOOK_EVERY: Duration = Duration::from_secs(1);

/// What is being done to the item in hand: a stage of its progress, without the numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Phase {
    Checking,
    Deleting,
    MovingParts,
    Moving,
    Tool,
}

impl Phase {
    /// How an item with `action` is removed, deleted when `permanent`, else moved to the Trash.
    pub(crate) const fn removing(action: &Action, permanent: bool) -> Self {
        match (action, permanent) {
            (Action::Tool(_), _) => Self::Tool,
            (_, true) => Self::Deleting,
            (Action::Remove(_), false) => Self::Moving,
            (Action::Empty(_) | Action::RemoveTogether(_), false) => Self::MovingParts,
        }
    }
}

/// The item in hand.
#[derive(Clone, Copy, Debug)]
struct InHand {
    index: u32,
    category: CategoryId,
    action: &'static str,
    phase: Phase,
    /// The entries the check's walk read, the item's own included.
    entries: u64,
    began: SystemTime,
    /// When its checks had passed and its removal began.
    passed: Option<SystemTime>,
    /// How many times the watching thread found it in hand.
    looks: u32,
}

#[derive(Debug, Default)]
struct State {
    in_hand: Option<InHand>,
    ended: bool,
}

/// The item a cleanup has in hand, shared with the thread that watches it.
#[derive(Debug, Default)]
pub(crate) struct Watch {
    state: Mutex<State>,
    ended: Condvar,
}

impl Watch {
    /// The cleanup turns to `item`, at `index` in its plan. Its tally was started before.
    pub(crate) fn begin(&self, index: u32, item: &PlanItem, now: SystemTime) {
        self.state().in_hand = Some(InHand {
            index,
            category: item.category(),
            action: action_name(item.action()),
            phase: Phase::Checking,
            entries: 0,
            began: now,
            passed: None,
            looks: 0,
        });
    }

    /// The check's walk read `entries` of the item in hand (of one part, for an item of several paths).
    pub(crate) fn walked(&self, entries: u64) {
        if let Some(item) = &mut self.state().in_hand {
            item.entries = item.entries.saturating_add(entries);
        }
    }

    /// The entries the check's walks read of the item in hand, over all its parts.
    pub(crate) fn entries(&self) -> u64 {
        self.state().in_hand.map_or(0, |item| item.entries)
    }

    /// The item in hand passed its checks: its removal begins, as `phase` says.
    pub(crate) fn passed(&self, now: SystemTime, phase: Phase) {
        if let Some(item) = &mut self.state().in_hand {
            item.phase = phase;
            item.passed = Some(now);
        }
    }

    /// The item in hand ended; what to log of it when it took long. No progress of it is told once this returned: the
    /// watching thread tells one only under the lock this takes, of an item in hand.
    pub(crate) fn end(&self, now: SystemTime) -> Option<SlowItem> {
        let item = self.state().in_hand.take()?;
        SlowItem::of(&item, now)
    }

    /// Looks at the item in hand after each whole wait of `every`, until the `Ending` is dropped: tells `progress` of
    /// one that takes long, at most once a look, and logs one that stays. `progress` is called under the lock, so it
    /// may only publish.
    pub(crate) fn run(&self, every: Duration, clock: &dyn Clock, tally: &Tally, progress: &dyn Fn(ItemProgress)) {
        let mut state = self.state();
        while !state.ended {
            let (woken, waited) = self.ended.wait_timeout(state, every).unwrap_or_else(PoisonError::into_inner);
            state = woken;
            if state.ended || !waited.timed_out() {
                continue;
            }
            if let Some(item) = tell(&state, tally, clock.now()) {
                progress(item);
            }
            if let Some(still) = log::look(&mut state) {
                still.log(every);
            }
        }
    }

    /// Ends `run` when it is dropped, on a return or a panic.
    pub(crate) const fn ending(&self) -> Ending<'_> {
        Ending(self)
    }

    /// What a look at `now` would tell.
    #[cfg(test)]
    pub(crate) fn told(&self, tally: &Tally, now: SystemTime) -> Option<ItemProgress> {
        tell(&self.state(), tally, now)
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Ends the watching thread when it is dropped.
#[derive(Debug)]
pub(crate) struct Ending<'a>(&'a Watch);

impl Drop for Ending<'_> {
    fn drop(&mut self) {
        self.0.state().ended = true;
        self.0.ended.notify_all();
    }
}

/// The progress to tell at `now`: of the item in hand once it is there for `SLOW_ITEM`. A clock that went back counts
/// as no time.
fn tell(state: &State, tally: &Tally, now: SystemTime) -> Option<ItemProgress> {
    let item = state.in_hand.as_ref()?;
    let in_hand = now.duration_since(item.began).ok().filter(|time| *time >= SLOW_ITEM)?;
    let seconds = u32::try_from(in_hand.as_secs()).unwrap_or(u32::MAX);
    Some(ItemProgress { index: item.index, seconds, stage: stage(item.phase, tally) })
}

/// The stage of an item in `phase`, with its numbers. Before how many are to go is known, its folder is still being
/// listed: that is a check.
fn stage(phase: Phase, tally: &Tally) -> ItemStage {
    let (gone, of) = tally.counts();
    match phase {
        Phase::Deleting | Phase::MovingParts if of == 0 => ItemStage::Checking,
        Phase::Checking => ItemStage::Checking,
        Phase::Deleting => ItemStage::Deleting { gone, of },
        Phase::MovingParts => ItemStage::MovingParts { gone, of },
        Phase::Moving => ItemStage::Moving,
        Phase::Tool => ItemStage::Tool,
    }
}

const fn action_name(action: &Action) -> &'static str {
    match action {
        Action::Remove(_) => "remove",
        Action::Empty(_) => "empty",
        Action::RemoveTogether(_) => "remove-together",
        Action::Tool(_) => "tool",
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, SystemTime};

    use fresher_core::Action;

    use crate::test_support::plan_item;
    use crate::watch::Watch;

    pub(super) fn at(secs: u64) -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(secs)
    }

    /// A watch whose item in hand, the third of its plan, began at second 100.
    pub(super) fn watching() -> Watch {
        let watch = Watch::default();
        watch.begin(2, &plan_item(1, Action::Empty("/demo/cache".into()), 0), at(100));
        watch
    }

    mod negative {
        use std::time::Duration;

        use fresher_core::{Action, ItemStage};

        use super::{at, watching};
        use crate::remove::Tally;
        use crate::test_support::plan_item;
        use crate::watch::{Phase, Watch};

        #[test]
        fn an_item_in_hand_for_less_than_five_seconds_is_not_told() {
            let watch = watching();

            assert_eq!(watch.told(&Tally::default(), at(100) + Duration::from_millis(4_999)), None);
        }

        #[test]
        fn nothing_in_hand_is_nothing_to_tell() {
            assert_eq!(Watch::default().told(&Tally::default(), at(1_000)), None);
        }

        #[test]
        fn an_item_that_ended_is_not_told() {
            let watch = watching();
            let tally = Tally::default();
            assert!(watch.told(&tally, at(110)).is_some());

            watch.end(at(110));

            assert_eq!(watch.told(&tally, at(110)), None);
        }

        #[test]
        fn a_clock_that_went_back_tells_nothing() {
            assert_eq!(watching().told(&Tally::default(), at(10)), None);
        }

        #[test]
        fn a_new_item_starts_its_time_and_its_count_again() {
            let watch = watching();
            let tally = Tally::default();
            tally.expect(9);
            tally.one();
            watch.passed(at(101), Phase::Deleting);
            watch.end(at(110));

            tally.start();
            watch.begin(3, &plan_item(2, Action::Remove("/demo/b".into()), 0), at(110));

            assert_eq!(watch.told(&tally, at(114)), None);
            assert_eq!(watch.told(&tally, at(115)).unwrap().stage, ItemStage::Checking);
            watch.passed(at(115), Phase::Deleting);
            tally.expect(4);
            assert_eq!(watch.told(&tally, at(115)).unwrap().stage, ItemStage::Deleting { gone: 0, of: 4 });
        }
    }

    mod positive {
        use std::panic::{AssertUnwindSafe, catch_unwind};
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::mpsc::channel;
        use std::time::Duration;

        use fresher_core::{Action, ItemProgress, ItemStage, Parts, ToolCommand, ToolId};
        use fresher_testing::FakeClock;

        use super::{at, watching};
        use crate::remove::Tally;
        use crate::watch::Phase;

        #[test]
        fn an_item_in_hand_for_five_seconds_is_told_in_whole_seconds() {
            let watch = watching();
            let told = |millis| watch.told(&Tally::default(), at(100) + Duration::from_millis(millis)).unwrap();

            assert_eq!(told(5_000), ItemProgress { index: 2, seconds: 5, stage: ItemStage::Checking });
            assert_eq!(told(125_999).seconds, 125);
        }

        #[test]
        fn each_phase_is_told_as_its_stage() {
            let (gone, of) = (1, 3);
            let tally = Tally::default();
            tally.expect(of);
            tally.one();
            for (phase, stage) in [
                (Phase::Checking, ItemStage::Checking),
                (Phase::Deleting, ItemStage::Deleting { gone, of }),
                (Phase::MovingParts, ItemStage::MovingParts { gone, of }),
                (Phase::Moving, ItemStage::Moving),
                (Phase::Tool, ItemStage::Tool),
            ] {
                let watch = watching();
                watch.passed(at(101), phase);

                assert_eq!(watch.told(&tally, at(105)).unwrap().stage, stage);
            }
        }

        #[test]
        fn the_action_and_the_method_give_the_phase() {
            let tool = ToolCommand::new(ToolId::new("docker").unwrap(), vec!["image".into(), "rm".into()]).unwrap();
            let parts = Parts::new(vec!["/demo/a".into(), "/demo/b".into()]).unwrap();
            for (action, to_trash, permanent) in [
                (Action::Remove("/demo/a".into()), Phase::Moving, Phase::Deleting),
                (Action::Empty("/demo/a".into()), Phase::MovingParts, Phase::Deleting),
                (Action::RemoveTogether(parts), Phase::MovingParts, Phase::Deleting),
                (Action::Tool(tool), Phase::Tool, Phase::Tool),
            ] {
                assert_eq!(Phase::removing(&action, false), to_trash);
                assert_eq!(Phase::removing(&action, true), permanent);
            }
        }

        #[test]
        fn a_folder_not_listed_yet_is_still_being_checked() {
            let watch = watching();
            let tally = Tally::default();
            watch.passed(at(101), Phase::MovingParts);
            assert_eq!(watch.told(&tally, at(105)).unwrap().stage, ItemStage::Checking);

            tally.expect(2);

            assert_eq!(watch.told(&tally, at(105)).unwrap().stage, ItemStage::MovingParts { gone: 0, of: 2 });
        }

        #[test]
        fn more_gone_than_expected_raises_what_is_told_to_go() {
            let watch = watching();
            let tally = Tally::default();
            watch.passed(at(101), Phase::Deleting);
            tally.expect(1);
            tally.one();
            tally.one();

            assert_eq!(watch.told(&tally, at(105)).unwrap().stage, ItemStage::Deleting { gone: 2, of: 2 });
        }

        /// So `end`, which takes the same lock, returns only after a progress being told, and none is told after it.
        #[test]
        fn a_progress_is_told_while_the_lock_is_held() {
            let (watch, clock, tally) = (watching(), FakeClock::at(106), Tally::default());
            let (sender, held) = channel();

            let first = std::thread::scope(|scope| {
                let _ending = watch.ending();
                scope.spawn(|| {
                    watch.run(Duration::from_millis(1), &clock, &tally, &|_| {
                        sender.send(watch.state.try_lock().is_err()).unwrap();
                    });
                });
                held.recv_timeout(Duration::from_secs(120)).unwrap()
            });

            assert!(first && held.try_iter().all(|held| held));
        }

        #[test]
        fn the_watching_thread_ends_with_the_cleanup_and_with_its_panic() {
            for panics in [false, true] {
                let (watch, clock, tally) = (watching(), FakeClock::at(100), Tally::default());
                let ran = AtomicBool::new(false);

                let left = catch_unwind(AssertUnwindSafe(|| {
                    std::thread::scope(|scope| {
                        let _ending = watch.ending();
                        scope.spawn(|| {
                            watch.run(Duration::from_millis(1), &clock, &tally, &|_| {});
                            ran.store(true, Ordering::Relaxed);
                        });
                        assert!(!panics, "the cleanup panicked");
                    });
                }));

                assert_eq!(left.is_err(), panics);
                assert!(ran.load(Ordering::Relaxed));
            }
        }
    }
}
