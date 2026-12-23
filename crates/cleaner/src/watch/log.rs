//! What the session log tells of a cleanup's time: an item that took long, and one that is still not done. A line
//! holds the item's place in the plan, its category and numbers, never a path or a title.

use std::time::{Duration, SystemTime};

use fresher_core::{CategoryId, RecordedOutcome};

use crate::watch::{InHand, Phase, SLOW_ITEM, State};

/// The log looks at the item in hand once in this many looks of the watching thread.
const LOG_EVERY: u32 = 30;

/// An item that is still in hand after `looks` looks of the watching thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct StillInHand {
    index: u32,
    category: CategoryId,
    action: &'static str,
    phase: Phase,
    entries: u64,
    looks: u32,
}

impl StillInHand {
    /// Logs the item, looked at once `every` so often.
    pub(super) fn log(&self, every: Duration) {
        tracing::warn!(
            index = self.index,
            category = self.category.as_str(),
            action = self.action,
            phase = ?self.phase,
            entries = self.entries,
            at_least_secs = self.at_least(every).as_secs(),
            "an item is still being cleaned"
        );
    }

    /// How long it was in hand for sure: it came in hand before the first look, so all but the first wait passed.
    const fn at_least(&self, every: Duration) -> Duration {
        every.saturating_mul(self.looks - 1)
    }
}

/// One look at the item in hand: told once 30, 60, 120, 240… whole waits passed since the first look, so an item in
/// hand for hours fills no log. The first look counts for nothing: the item may have just begun.
pub(super) fn look(state: &mut State) -> Option<StillInHand> {
    let item = state.in_hand.as_mut()?;
    item.looks = item.looks.saturating_add(1);
    let waits = item.looks - 1;
    (waits.is_multiple_of(LOG_EVERY) && (waits / LOG_EVERY).is_power_of_two()).then_some(StillInHand {
        index: item.index,
        category: item.category,
        action: item.action,
        phase: item.phase,
        entries: item.entries,
        looks: item.looks,
    })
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
    /// What to log of `item`, which ended `now`, when it took long. A clock that went back counts as no time.
    pub(super) fn of(item: &InHand, now: SystemTime) -> Option<Self> {
        let between = |from: SystemTime, to: SystemTime| to.duration_since(from).unwrap_or_default();
        let slow = Self {
            index: item.index,
            category: item.category,
            action: item.action,
            entries: item.entries,
            check: between(item.began, item.passed.unwrap_or(now)),
            removal: item.passed.map_or(Duration::ZERO, |passed| between(passed, now)),
        };
        (slow.check.saturating_add(slow.removal) >= SLOW_ITEM).then_some(slow)
    }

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

/// A duration in whole milliseconds, for a log line.
pub(crate) fn millis(duration: Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    mod negative {
        use fresher_core::Action;

        use crate::test_support::plan_item;
        use crate::watch::log::look;
        use crate::watch::tests::{at, watching};
        use crate::watch::{Phase, Watch};

        #[test]
        fn a_quick_item_is_not_logged() {
            let watch = watching();
            watch.passed(at(102), Phase::Moving);

            assert_eq!(watch.end(at(104)), None);
        }

        #[test]
        fn a_clock_that_went_back_is_no_time() {
            assert_eq!(watching().end(at(10)), None);
        }

        #[test]
        fn nothing_in_hand_is_nothing_to_log() {
            let watch = watching();
            watch.end(at(100));

            assert!((0..100).all(|_| look(&mut watch.state()).is_none()));
            assert!((0..100).all(|_| look(&mut Watch::default().state()).is_none()));
        }

        #[test]
        fn a_new_item_starts_its_looks_again() {
            let watch = watching();
            assert!((0..30).all(|_| look(&mut watch.state()).is_none()));
            watch.begin(3, &plan_item(2, Action::Remove("/demo/b".into()), 0), at(130));

            assert!((0..30).all(|_| look(&mut watch.state()).is_none()));
        }
    }

    mod positive {
        use std::time::Duration;

        use crate::watch::log::look;
        use crate::watch::tests::{at, watching};
        use crate::watch::{LOOK_EVERY, Phase};

        #[test]
        fn a_slow_item_tells_its_check_and_its_removal_apart() {
            let watch = watching();
            watch.walked(40);
            watch.walked(2);
            watch.passed(at(103), Phase::MovingParts);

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
        fn an_item_that_stays_in_hand_is_logged_less_and_less_often() {
            let watch = watching();
            watch.passed(at(101), Phase::Deleting);

            let told: Vec<_> = (0..500).filter_map(|_| look(&mut watch.state())).collect();

            let secs: Vec<_> = told.iter().map(|still| still.at_least(LOOK_EVERY).as_secs()).collect();
            assert_eq!(secs, [30, 60, 120, 240, 480]);
            assert!(told.iter().all(|still| still.phase == Phase::Deleting && still.index == 2));
        }
    }
}
