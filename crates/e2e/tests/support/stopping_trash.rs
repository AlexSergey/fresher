//! A Trash that waits after a known move until the flow has stopped the cleanup, so that a stop comes part way through
//! an item with no timing in it. Pulled in with `#[path]` only by the homes that use it.

use std::fs::File;
use std::path::Path;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use fresher_core::{Landed, Trash, TrashError};
use fresher_engine::Engine;
use fresher_testing::FakeTrash;

/// How long either side waits for the other before the test fails instead of hanging.
const PATIENCE: Duration = Duration::from_secs(30);

/// The fake Trash, waiting once, after its move number `after`, for the flow's stop.
#[derive(Debug)]
pub(crate) struct StoppingTrash {
    inner: FakeTrash,
    after: usize,
    reached: Mutex<Sender<()>>,
    stopped: Mutex<Receiver<()>>,
}

/// The flow's side of a [`StoppingTrash`].
#[derive(Debug)]
pub(crate) struct Stop {
    reached: Receiver<()>,
    stopped: Sender<()>,
}

impl StoppingTrash {
    pub(crate) fn new(inner: FakeTrash, after: usize) -> (Self, Stop) {
        let (reached, at_the_move) = channel();
        let (stopped, go_on) = channel();
        let trash = Self { inner, after, reached: Mutex::new(reached), stopped: Mutex::new(go_on) };
        (trash, Stop { reached: at_the_move, stopped })
    }
}

impl Trash for StoppingTrash {
    fn move_to_trash(&self, path: &Path, held: &File) -> Result<Landed, TrashError> {
        let landed = self.inner.move_to_trash(path, held);
        if self.inner.moved().len() == self.after {
            self.reached.lock().unwrap().send(()).unwrap();
            self.stopped.lock().unwrap().recv_timeout(PATIENCE).unwrap();
        }
        landed
    }

    fn put_back(&self, landed: &Path, original: &Path) -> Result<(), TrashError> {
        self.inner.put_back(landed, original)
    }
}

impl Stop {
    /// The user's Stop, pressed while the Trash is at its known move.
    pub(crate) fn press(&self, engine: &Engine) {
        self.reached.recv_timeout(PATIENCE).unwrap();
        engine.cancel_cleanup().unwrap();
        self.stopped.send(()).unwrap();
    }
}
