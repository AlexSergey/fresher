//! What the session log tells of a cleanup's time: an item that took long, and one that is still not done. A line
//! holds the item's place in the plan, its category and numbers, never a path or a title.

use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime};

use fresher_core::{Action, CategoryId, PlanItem, RecordedOutcome};

/// An item that took at least this long gets a line when it ends; the log keeps a bounded number of lines, so the
/// quick ones get none.
pub(crate) const SLOW_ITEM: Duration = Duration::from_secs(5);
/// How often the watching thread looks at the item in hand.
const LOOK_EVERY: Duration = Duration::from_secs(30);

/// What is being done to the item in hand.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Phase {
    Checking,
    Removing,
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

/// An item that is still in hand after `looks` looks of the watching thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct StillInHand {
    index: u32,
    category: CategoryId,
    action: &'static str,
    phase: Phase,
    entries: u64,
    looks: u32,
}

/// An item that took `SLOW_ITEM` or longer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SlowItem {
    index: u32,
    category: CategoryId,
    action: &'static str,
    entries: u64,
    check: Duration,
    removal: Duration,
}

impl SlowItem {
    pub(crate) fn log(&self, outcome: RecordedOutcome) {
        tracing::info!(
            index = self.index,
            category = self.category.as_str(),
            action = self.action,
            entries = self.entries,
            check_ms = millis(self.check),
            removal_ms = millis(self.removal),
            ?outcome,
            "an item took long to clean"
        );
    }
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
    /// The cleanup turns to `item`, at `index` in its plan.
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

    /// The item in hand passed its checks: its removal begins.
    pub(crate) fn passed(&self, now: SystemTime) {
        if let Some(item) = &mut self.state().in_hand {
            item.phase = Phase::Removing;
            item.passed = Some(now);
        }
    }

    /// The item in hand ended; what to log of it when it took long. A clock that went back counts as no time.
    pub(crate) fn end(&self, now: SystemTime) -> Option<SlowItem> {
        let item = self.state().in_hand.take()?;
        let between = |from: SystemTime, to: SystemTime| to.duration_since(from).unwrap_or_default();
        let slow = SlowItem {
            index: item.index,
            category: item.category,
            action: item.action,
            entries: item.entries,
            check: between(item.began, item.passed.unwrap_or(now)),
            removal: item.passed.map_or(Duration::ZERO, |passed| between(passed, now)),
        };
        (slow.check.saturating_add(slow.removal) >= SLOW_ITEM).then_some(slow)
    }

    /// Logs an item that stays in hand, until the `Ending` is dropped.
    pub(crate) fn run(&self) {
        let mut state = self.state();
        while !state.ended {
            let (woken, waited) = self.ended.wait_timeout(state, LOOK_EVERY).unwrap_or_else(PoisonError::into_inner);
            state = woken;
            if waited.timed_out()
                && let Some(still) = look(&mut state)
            {
                tracing::warn!(
                    index = still.index,
                    category = still.category.as_str(),
                    action = still.action,
                    phase = ?still.phase,
                    entries = still.entries,
                    // The item came in hand before the first look, so all but the last wait passed for sure.
                    at_least_secs = LOOK_EVERY.as_secs().saturating_mul(u64::from(still.looks - 1)),
                    "an item is still being cleaned"
                );
            }
        }
    }

    /// Ends `run` when it is dropped, on a return or a panic.
    pub(crate) const fn ending(&self) -> Ending<'_> {
        Ending(self)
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

/// One look at the item in hand: told on its 2nd, 3rd, 5th, 9th… look, so an item in hand for hours fills no log. The
/// first look tells nothing: the item may have just begun.
fn look(state: &mut State) -> Option<StillInHand> {
    let item = state.in_hand.as_mut()?;
    item.looks = item.looks.saturating_add(1);
    (item.looks > 1 && (item.looks - 1).is_power_of_two()).then_some(StillInHand {
        index: item.index,
        category: item.category,
        action: item.action,
        phase: item.phase,
        entries: item.entries,
        looks: item.looks,
    })
}

/// A duration in whole milliseconds, for a log line.
pub(crate) fn millis(duration: Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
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

    fn at(secs: u64) -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(secs)
    }

    /// A watch whose item in hand, the third of its plan, began at second 100.
    fn watching() -> Watch {
        let watch = Watch::default();
        watch.begin(2, &plan_item(1, Action::Empty("/demo/cache".into()), 0), at(100));
        watch
    }

    mod negative {
        use super::{at, watching};
        use crate::watch::{Watch, look};

        #[test]
        fn a_quick_item_is_not_logged() {
            let watch = watching();
            watch.passed(at(102));

            assert_eq!(watch.end(at(104)), None);
        }

        #[test]
        fn a_clock_that_went_back_is_no_time() {
            assert_eq!(watching().end(at(10)), None);
        }

        #[test]
        fn nothing_in_hand_is_nothing_to_tell() {
            let watch = watching();
            watch.end(at(100));

            assert_eq!(look(&mut watch.state()), None);
            assert_eq!(look(&mut Watch::default().state()), None);
        }

        #[test]
        fn a_new_item_starts_its_looks_again() {
            let watch = watching();
            look(&mut watch.state());
            let item = super::plan_item(2, super::Action::Remove("/demo/b".into()), 0);
            watch.begin(3, &item, at(130));

            assert_eq!(look(&mut watch.state()), None);
        }
    }

    mod positive {
        use std::time::Duration;

        use super::{at, watching};
        use crate::watch::{Phase, look};

        #[test]
        fn a_slow_item_tells_its_check_and_its_removal_apart() {
            let watch = watching();
            watch.walked(40);
            watch.walked(2);
            watch.passed(at(103));

            let slow = watch.end(at(110)).unwrap();

            assert_eq!((slow.index, slow.action, slow.entries), (2, "empty", 42));
            assert_eq!((slow.check, slow.removal), (Duration::from_secs(3), Duration::from_secs(7)));
        }

        #[test]
        fn a_slow_check_that_refused_the_item_has_no_removal() {
            let slow = watching().end(at(105)).unwrap();

            assert_eq!((slow.check, slow.removal), (Duration::from_secs(5), Duration::ZERO));
        }

        #[test]
        fn an_item_that_stays_in_hand_is_told_less_and_less_often() {
            let watch = watching();
            watch.passed(at(101));

            let told: Vec<_> = (0..20).filter_map(|_| look(&mut watch.state())).collect();

            assert_eq!(told.iter().map(|still| still.looks).collect::<Vec<_>>(), [2, 3, 5, 9, 17]);
            assert!(told.iter().all(|still| still.phase == Phase::Removing && still.index == 2));
        }

        #[test]
        fn the_watching_thread_ends_with_the_cleanup() {
            let watch = watching();

            std::thread::scope(|scope| {
                let _ending = watch.ending();
                scope.spawn(|| watch.run());
            });

            assert!(watch.state().ended);
        }
    }
}
