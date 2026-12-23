//! What a cleanup tells of the item it has had in hand for long, with a real watching thread and a clock the test
//! moves. A wait on a channel has a limit only so a failure does not hang.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use fresher_core::{Action, CancelToken, Cleaner as _, ItemProgress, Method, PlanItem};

use crate::test_support::{Rig, confirmed};

const TREE: &str = r#"
    [[file]]
    path = "home/a.bin"
    [[file]]
    path = "home/b.bin"
    [[file]]
    path = "home/cache/deep/deeper/one.bin"
    [[file]]
    path = "home/cache/deep/two.bin"
    [[file]]
    path = "home/cache/three.bin"
    [[symlink]]
    path = "home/link"
    target = "cache"
    "#;

const LOOK: Duration = Duration::from_millis(1);
const SLOW: Duration = Duration::from_secs(6);
const HANG: Duration = Duration::from_secs(120);

/// A rig whose watching thread looks every `LOOK`, and whose first move takes `SLOW` on the clock and ends only once
/// a progress was told; with what to tell it through.
fn slow_first_move(toml: &str) -> (Rig, Sender<ItemProgress>, Arc<Mutex<Vec<ItemProgress>>>) {
    let mut rig = Rig::new(toml);
    rig.cleaner.look_every = LOOK;
    let (sender, receiver) = channel();
    let receiver: Mutex<Receiver<ItemProgress>> = Mutex::new(receiver);
    let first = Arc::new(Mutex::new(Vec::new()));
    let (clock, seen) = (Arc::clone(&rig.clock), Arc::clone(&first));
    let rig = rig.meddling(move || {
        clock.advance(SLOW);
        let told = receiver.lock().unwrap().recv_timeout(HANG).unwrap();
        seen.lock().unwrap().push(told);
    });
    (rig, sender, first)
}

/// The first progress told while the first move of `action` to the Trash runs.
fn told_while_moving(action: impl FnOnce(&Rig) -> Action) -> ItemProgress {
    let (rig, sender, first) = slow_first_move(TREE);
    let items = rig.items(vec![action(&rig)]);
    execute(&rig, &items, &|item| sender.send(item).unwrap());
    let told = first.lock().unwrap();
    told[0]
}

fn execute(rig: &Rig, items: &[PlanItem], progress: &(dyn Fn(ItemProgress) + Sync)) {
    let plan = confirmed(&rig.setup, items, Method::Trash);
    rig.cleaner.execute(plan, &rig.cx(), &CancelToken::new(), progress, &mut |_| {});
}

mod negative {
    use std::fmt::Write as _;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::{Duration, SystemTime};

    use fresher_core::{Action, CancelToken, Cleaner as _, Clock, Ended, ItemOutcome, Method};
    use fresher_testing::FakeClock;

    use super::{LOOK, SLOW, TREE, execute, slow_first_move};
    use crate::pipeline::execute_watched;
    use crate::remove::Tally;
    use crate::test_support::{Rig, confirmed};
    use crate::watch::Watch;

    #[test]
    fn a_quick_cleanup_tells_no_progress() {
        let mut rig = Rig::new(TREE);
        rig.cleaner.look_every = LOOK;
        let items = rig.items(vec![Action::Remove(rig.at("home/a.bin")), Action::Empty(rig.at("home/cache"))]);
        let told = Mutex::new(Vec::new());

        execute(&rig, &items, &|item| told.lock().unwrap().push(item));

        assert_eq!(*told.lock().unwrap(), []);
    }

    /// A clock on which every reading comes six seconds after the one before: whatever is in hand at a look is slow.
    struct Racing(FakeClock);

    impl Clock for Racing {
        fn now(&self) -> SystemTime {
            self.0.advance(SLOW);
            self.0.now()
        }
    }

    #[derive(Debug, PartialEq, Eq)]
    enum Heard {
        Progress(u32),
        End(u32),
    }

    #[test]
    fn no_progress_of_an_item_follows_its_end() {
        const ITEMS: usize = 300;
        let tree = (0..ITEMS).fold(String::new(), |mut tree, n| {
            writeln!(tree, "[[file]]\npath = \"home/{n}.bin\"").unwrap();
            tree
        });
        // The first move waits for a progress, so at least one is heard.
        let (mut rig, sender, _) = slow_first_move(&tree);
        rig.cleaner.ports.clock = Arc::new(Racing(FakeClock::at(1_000)));
        // As often as it can: the more looks, the more of them fall on an item's end.
        rig.cleaner.look_every = Duration::from_micros(1);
        let items = rig.items((0..ITEMS).map(|n| Action::Remove(rig.at(&format!("home/{n}.bin")))).collect());
        let plan = confirmed(&rig.setup, &items, Method::Trash);
        let heard = Mutex::new(Vec::new());

        rig.cleaner.execute(
            plan,
            &rig.cx(),
            &CancelToken::new(),
            &|item| {
                // Were the cleanup not held meanwhile, it would end the item first.
                (0..100).for_each(|_| thread::yield_now());
                heard.lock().unwrap().push(Heard::Progress(item.index));
                sender.send(item).unwrap();
            },
            &mut |item| heard.lock().unwrap().push(Heard::End(item.index)),
        );

        let mut ended = 0;
        for one in heard.into_inner().unwrap() {
            match one {
                // Every item before it ended, and it did not.
                Heard::Progress(index) => assert_eq!(index, ended),
                Heard::End(index) => {
                    assert_eq!(index, ended);
                    ended += 1;
                }
            }
        }
        assert_eq!(usize::try_from(ended).unwrap(), ITEMS);
    }

    #[test]
    fn a_panic_of_the_listener_leaves_the_cleanup_after_the_watching_thread_ended() {
        let (rig, sender, first) = slow_first_move(TREE);
        let items = rig.items(vec![Action::Remove(rig.at("home/a.bin")), Action::Remove(rig.at("home/b.bin"))]);
        let plan = confirmed(&rig.setup, &items, Method::Trash);

        // A thread that did not end would keep `execute` from returning at all.
        let left = catch_unwind(AssertUnwindSafe(|| {
            rig.cleaner.execute(plan, &rig.cx(), &CancelToken::new(), &|item| sender.send(item).unwrap(), &mut |item| {
                assert_ne!(item.outcome, ItemOutcome::Moved, "the listener failed");
            })
        }));

        let message = left.unwrap_err().downcast::<String>().unwrap();
        assert!(message.contains("the listener failed"), "{message}");
        assert_eq!(first.lock().unwrap().len(), 1);
        assert!(rig.at("home/b.bin").exists());
    }

    #[test]
    fn a_cleanup_without_its_watching_thread_runs_the_same() {
        let rig = Rig::new(TREE);
        let clock = Arc::clone(&rig.clock);
        let rig = rig.meddling(move || clock.advance(SLOW));
        let items = rig.items(vec![Action::Remove(rig.at("home/a.bin")), Action::Empty(rig.at("home/cache"))]);
        let plan = confirmed(&rig.setup, &items, Method::Trash);
        let mut outcomes = Vec::new();

        let ended = execute_watched(
            &rig.cleaner.cleaning(),
            &plan,
            &rig.cx(),
            &CancelToken::new(),
            &Watch::default(),
            &Tally::default(),
            &mut |item| outcomes.push(item.outcome),
        );

        assert_eq!(outcomes, [ItemOutcome::Moved, ItemOutcome::Emptied { moved: 2, skipped: 0 }]);
        assert_eq!(ended, Ended::Completed);
    }
}

mod positive {
    use std::sync::Mutex;
    use std::sync::mpsc::{Receiver, channel};
    use std::thread;

    use fresher_core::{
        Action, CancelToken, Clock as _, CommandOutput, CommandRunError, CommandRunner, ItemOutcome, ItemProgress,
        ItemStage, Method, Protection, ToolCommand, ToolId,
    };
    use fresher_testing::FakeClock;

    use super::{HANG, LOOK, SLOW, TREE, execute, slow_first_move, told_while_moving};
    use crate::guard::{GuardContext, Purpose};
    use crate::pipeline::{WatchedWalk, act_on};
    use crate::remove::{Tally, run_tool};
    use crate::test_support::{Rig, Setup, confirmed, plan_item};
    use crate::watch::{Phase, Watch};

    #[test]
    fn a_slow_move_is_told_with_its_index_and_its_seconds() {
        let (mut rig, sender, first) = slow_first_move(TREE);
        let items = rig.items(vec![Action::Remove(rig.at("home/a.bin")), Action::Remove(rig.at("home/cache"))]);
        // The first item is refused at its check, so the slow move is the second one's.
        rig.setup.protection = Protection::new(vec![rig.at("home/a.bin")], vec![], vec![]).unwrap();

        execute(&rig, &items, &|item| sender.send(item).unwrap());

        assert_eq!(*first.lock().unwrap(), [ItemProgress { index: 1, seconds: 6, stage: ItemStage::Moving }]);
    }

    #[test]
    fn an_emptying_to_the_trash_counts_the_folders_own_entries() {
        let told = told_while_moving(|rig| Action::Empty(rig.at("home/cache")));

        // Two of its own; the check's walk read six.
        assert_eq!(told.stage, ItemStage::MovingParts { gone: 0, of: 2 });
    }

    #[test]
    fn several_paths_to_the_trash_count_the_paths() {
        let told = told_while_moving(|rig| rig.together(&["home/cache", "home/a.bin", "home/link"]));

        assert_eq!(told.stage, ItemStage::MovingParts { gone: 0, of: 3 });
    }

    type ActionOf = fn(&Rig) -> Action;

    /// A whole delete ends with as many gone as were to go, so the two count the same things.
    #[test]
    fn a_delete_counts_every_entry_it_was_to_delete() {
        let actions: [(ActionOf, u64); 5] = [
            (|rig| Action::Remove(rig.at("home/a.bin")), 1),
            (|rig| Action::Remove(rig.at("home/link")), 1),
            (|rig| Action::Remove(rig.at("home/cache")), 6),
            (|rig| Action::Empty(rig.at("home/cache")), 5),
            (|rig| rig.together(&["home/cache", "home/a.bin", "home/link"]), 8),
        ];
        for (action, count) in actions {
            let rig = Rig::new(TREE);
            let items = rig.items(vec![action(&rig)]);
            let plan = confirmed(&rig.setup, &items, Method::Permanent);
            let (watch, tally) = (Watch::default(), Tally::default());
            watch.begin(0, &items[0], rig.clock.now());
            let walk = WatchedWalk(&watch);
            let guard = GuardContext { walk: &walk, ..rig.setup.cx(Purpose::Act) };

            act_on(&items[0], &guard, &plan, &rig.cleaner.ports, &watch, &tally);

            let told = watch.told(&tally, rig.clock.now() + SLOW).unwrap();
            assert_eq!(told.stage, ItemStage::Deleting { gone: count, of: count }, "{:?}", items[0].action());
        }
    }

    /// A tool that takes `SLOW` on the clock and ends only once a progress was told.
    struct SlowTool<'a> {
        clock: &'a FakeClock,
        told: Mutex<Receiver<ItemProgress>>,
        first: Mutex<Option<ItemProgress>>,
    }

    impl CommandRunner for SlowTool<'_> {
        fn run(&self, _: &str, _: &[&str], _: &CancelToken) -> Result<CommandOutput, CommandRunError> {
            self.clock.advance(SLOW);
            *self.first.lock().unwrap() = Some(self.told.lock().unwrap().recv_timeout(HANG).unwrap());
            Ok(CommandOutput { status: 0, stdout: String::new(), stderr: String::new() })
        }
    }

    /// No tool runs in a sandbox, the only reach a test acts in: here the watching thread runs beside the tool's
    /// removal itself.
    #[test]
    fn a_slow_tool_is_told_as_a_tool() {
        let setup = Setup::new("");
        let command = ToolCommand::new(ToolId::new("docker").unwrap(), vec!["image".into(), "rm".into()]).unwrap();
        let item = plan_item(1, Action::Tool(command.clone()), 0);
        let plan = confirmed(&setup, &[], Method::Trash);
        let (watch, tally, clock) = (Watch::default(), Tally::default(), FakeClock::at(1_000));
        let (sender, told) = channel();
        let runner = SlowTool { clock: &clock, told: Mutex::new(told), first: Mutex::new(None) };

        let removed = thread::scope(|scope| {
            let _ending = watch.ending();
            scope.spawn(|| watch.run(LOOK, &clock, &tally, &|item| sender.send(item).unwrap()));
            watch.begin(4, &item, clock.now());
            watch.passed(clock.now(), Phase::removing(item.action(), false));
            run_tool(&command, plan.act(), &runner)
        });

        assert_eq!(removed.outcome, ItemOutcome::ToolDone);
        let first = runner.first.into_inner().unwrap();
        assert_eq!(first, Some(ItemProgress { index: 4, seconds: 6, stage: ItemStage::Tool }));
    }
}
