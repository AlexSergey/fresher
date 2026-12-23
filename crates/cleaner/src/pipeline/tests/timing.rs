//! What a cleanup writes to the log of its time.

use std::fmt::{self, Write as _};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use fresher_core::{Action, CancelToken, Method};
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Metadata, Subscriber};

use crate::test_support::Rig;

/// Keeps every event of its thread as one line of `name=value` fields.
#[derive(Clone, Default)]
struct Lines(Arc<Mutex<Vec<String>>>);

struct Line(String);

impl Visit for Line {
    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        write!(self.0, "{}={value:?} ", field.name()).unwrap();
    }
}

impl Subscriber for Lines {
    fn enabled(&self, _: &Metadata<'_>) -> bool {
        true
    }
    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }
    fn record(&self, _: &Id, _: &Record<'_>) {}
    fn record_follows_from(&self, _: &Id, _: &Id) {}
    fn event(&self, event: &Event<'_>) {
        let mut line = Line(String::new());
        event.record(&mut line);
        self.0.lock().unwrap().push(line.0);
    }
    fn enter(&self, _: &Id) {}
    fn exit(&self, _: &Id) {}
}

/// The log of a cleanup of a folder of two files and a file, whose first move takes `first_move` on the clock.
fn log_of(first_move: Duration) -> Vec<String> {
    let rig = Rig::new(
        r#"
        [[file]]
        path = "home/cache/a.bin"
        [[file]]
        path = "home/cache/b.bin"
        [[file]]
        path = "home/c.bin"
        "#,
    );
    let clock = Arc::clone(&rig.clock);
    let rig = rig.meddling(move || clock.advance(first_move));
    let items = rig.items(vec![Action::Remove(rig.at("home/cache")), Action::Remove(rig.at("home/c.bin"))]);
    let lines = Lines::default();
    tracing::subscriber::with_default(lines.clone(), || rig.execute(&items, Method::Trash, &CancelToken::new()));
    let kept = lines.0.lock().unwrap().clone();
    assert!(kept.iter().all(|line| !line.contains('/') && !line.contains("cache.") && !line.contains(".bin")));
    kept
}

mod negative {
    use std::time::Duration;

    use super::log_of;

    #[test]
    fn quick_items_get_no_line_of_their_own() {
        let lines = log_of(Duration::from_secs(1));

        assert_eq!(lines.len(), 2, "the beginning and the end: {lines:?}");
        assert!(lines[0].contains("a cleanup began") && lines[0].contains("items=2"));
        assert!(lines[1].contains("a cleanup ended") && lines[1].contains("took_ms=1000"));
    }
}

mod positive {
    use std::sync::mpsc::channel;
    use std::thread;
    use std::time::Duration;

    use fresher_core::{Action, Clock as _};
    use fresher_testing::FakeClock;

    use super::{Lines, log_of};
    use crate::remove::Tally;
    use crate::test_support::plan_item;
    use crate::watch::{Phase, Watch};

    #[test]
    fn an_item_still_in_hand_is_logged_with_no_path() {
        let (watch, tally, clock) = (Watch::default(), Tally::default(), FakeClock::at(1_000));
        watch.begin(3, &plan_item(1, Action::Remove("/demo/cache.bin".into()), 0), clock.now());
        watch.passed(clock.now(), Phase::Deleting);
        clock.advance(Duration::from_secs(6));
        let lines = Lines::default();
        let (looked, looks) = channel();

        // The log is kept per thread, so the watching runs on this one; each look tells a progress, and the 31st logs.
        thread::scope(|scope| {
            let ending = watch.ending();
            scope.spawn(move || {
                let _ending = ending;
                looks.iter().nth(31);
            });
            tracing::subscriber::with_default(lines.clone(), || {
                watch.run(Duration::from_millis(1), &clock, &tally, &|_| looked.send(()).unwrap_or_default());
            });
        });

        let kept = lines.0.lock().unwrap().clone();
        for part in ["still being cleaned", "index=3", "action=\"remove\"", "phase=Deleting", "at_least_secs="] {
            assert!(kept[0].contains(part), "{part}: {}", kept[0]);
        }
        assert!(kept.iter().all(|line| !line.contains('/') && !line.contains(".bin")), "{kept:?}");
    }

    #[test]
    fn a_slow_item_is_told_with_its_entries_and_no_path() {
        let lines = log_of(Duration::from_secs(90));

        assert_eq!(lines.len(), 3, "{lines:?}");
        for part in ["took long", "index=0", "entries=3", "check_ms=0", "removal_ms=90000", "outcome=Moved"] {
            assert!(lines[1].contains(part), "{part}: {}", lines[1]);
        }
    }
}
