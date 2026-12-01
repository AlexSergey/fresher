//! The matches of one scan, gathered while the walk runs and grouped into sessions in `finish`: matches come in no
//! order. Nothing here reads the disk, and a name is all that is looked at.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use fresher_core::{CancelToken, EntryFacts, EntryKind, Inside, Sizes, Timestamp};

use crate::session_id::SessionId;
use crate::table::Place;

/// A match of a place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Candidate {
    /// The index of the row in the table.
    pub(crate) row: usize,
    pub(crate) place: Place,
    pub(crate) path: PathBuf,
    pub(crate) kind: EntryKind,
    pub(crate) sizes: Sizes,
    pub(crate) facts: EntryFacts,
    pub(crate) modified: Option<Timestamp>,
    pub(crate) changed: Option<Timestamp>,
    pub(crate) inside: Option<Inside>,
}

/// One session: its transcript, its own folder when it has one, and the folders kept for it elsewhere.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Session {
    pub(crate) row: usize,
    pub(crate) id: SessionId,
    /// The name of the project folder the transcript is in.
    pub(crate) project_folder: String,
    pub(crate) transcript: Candidate,
    pub(crate) folder: Option<Candidate>,
    pub(crate) keyed: Vec<Candidate>,
}

/// The file of a running session in the registry: `<pid>.json`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RegistryFile {
    pub(crate) row: usize,
    pub(crate) pid: u32,
    pub(crate) path: PathBuf,
}

/// What a scan gathered, grouped: the sessions sorted by transcript path, the registry files by pid.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Taken {
    pub(crate) sessions: Vec<Session>,
    pub(crate) registry: Vec<RegistryFile>,
    /// The rows whose registry holds a `.json` entry that is not a regular file named `<digits>.json`: a session may
    /// be open there unseen.
    pub(crate) odd_registry: Vec<usize>,
    /// The project folders that are links, by row and name: the sessions written through one are gathered under the
    /// folder it points to.
    pub(crate) links: Vec<(usize, String)>,
}

/// The candidates gathered for one scan, kept with the scan's cancel token: a scan cancelled before its `finish`
/// leaves its candidates behind, and the next scan, with another token, drops them instead of using them.
#[derive(Debug, Default)]
pub(crate) struct Gathered {
    scan: Mutex<Option<(CancelToken, Vec<Candidate>)>>,
}

impl Gathered {
    /// Keeps `candidate` for the scan of `token`, dropping what an earlier scan left.
    pub(crate) fn add(&self, token: &CancelToken, candidate: Candidate) {
        let mut kept = self.lock();
        match kept.as_mut() {
            Some((owner, candidates)) if owner.is_same(token) => candidates.push(candidate),
            _ => *kept = Some((token.clone(), vec![candidate])),
        }
    }

    /// The candidates gathered for the scan of `token`, grouped; nothing is kept after. A name that is not a
    /// session's, and a keyed folder without a transcript, is dropped.
    pub(crate) fn take(&self, token: &CancelToken) -> Taken {
        let mut candidates = match self.lock().take() {
            Some((kept, candidates)) if kept.is_same(token) => candidates,
            _ => Vec::new(),
        };
        candidates.sort_by(|first, second| (&first.path, first.row).cmp(&(&second.path, second.row)));
        group(candidates)
    }

    /// The lock, even after a panic while it was held: what it guards is a plain list.
    fn lock(&self) -> MutexGuard<'_, Option<(CancelToken, Vec<Candidate>)>> {
        self.scan.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The last component of `candidate`'s path as text; `None` when it is not UTF-8.
fn name(candidate: &Candidate) -> Option<&str> {
    candidate.path.file_name()?.to_str()
}

fn group(candidates: Vec<Candidate>) -> Taken {
    let mut taken = Taken::default();
    let mut folders: BTreeMap<(usize, PathBuf, SessionId), Candidate> = BTreeMap::new();
    let mut keyed: Vec<(SessionId, Candidate)> = Vec::new();
    for candidate in candidates {
        let Some(name) = name(&candidate) else { continue };
        // A link stays a part, so the session it belongs to is not claimed.
        let folder = matches!(candidate.kind, EntryKind::Folder | EntryKind::Symlink);
        match candidate.place {
            Place::Project if candidate.kind == EntryKind::File => {
                let Some(id) = SessionId::transcript_id(name) else { continue };
                let Some(project) = candidate.path.parent().and_then(|parent| parent.file_name()?.to_str()) else {
                    continue;
                };
                let project_folder = project.to_owned();
                let row = candidate.row;
                taken.sessions.push(Session {
                    row,
                    id,
                    project_folder,
                    transcript: candidate,
                    folder: None,
                    keyed: Vec::new(),
                });
            }
            Place::Project if folder => {
                let parent = candidate.path.parent().map(PathBuf::from);
                if let (Some(id), Some(parent)) = (SessionId::parse(name), parent) {
                    folders.insert((candidate.row, parent, id), candidate);
                }
            }
            Place::Keyed(_) if folder => {
                if let Some(id) = SessionId::parse(name) {
                    keyed.push((id, candidate));
                }
            }
            Place::Registry => match registry_pid(name) {
                Some(pid) if candidate.kind == EntryKind::File => {
                    taken.registry.push(RegistryFile { row: candidate.row, pid, path: candidate.path });
                }
                _ if is_json(name) => taken.odd_registry.push(candidate.row),
                _ => {}
            },
            Place::ProjectFolder if candidate.kind == EntryKind::Symlink => {
                taken.links.push((candidate.row, name.to_owned()));
            }
            _ => {}
        }
    }
    // An id with two transcripts in a row cannot be told apart: none of its parts is claimed.
    let sessions = std::mem::take(&mut taken.sessions);
    let twice = |session: &Session| {
        sessions.iter().filter(|other| other.row == session.row && other.id == session.id).count() > 1
    };
    let (repeated, mut single): (Vec<_>, Vec<_>) = sessions.iter().cloned().partition(twice);
    taken.sessions = std::mem::take(&mut single);
    for session in &mut taken.sessions {
        let parent = session.transcript.path.parent().map(PathBuf::from).unwrap_or_default();
        session.folder = folders.remove(&(session.row, parent, session.id.clone()));
    }
    keyed.retain(|(id, candidate)| !repeated.iter().any(|session| session.row == candidate.row && session.id == *id));
    for (id, candidate) in keyed {
        if let Some(session) =
            taken.sessions.iter_mut().find(|session| session.row == candidate.row && session.id == id)
        {
            session.keyed.push(candidate);
        }
    }
    taken.registry.sort_by_key(|file| (file.row, file.pid));
    taken.odd_registry.sort_unstable();
    taken.odd_registry.dedup();
    taken
}

/// Whether `name` ends with `.json`, ASCII case ignored, as the registry's interest matches it.
fn is_json(name: &str) -> bool {
    let suffix = name.len().checked_sub(".json".len()).and_then(|start| name.get(start..));
    suffix.is_some_and(|suffix| suffix.eq_ignore_ascii_case(".json"))
}

/// The pid of a registry file named `<digits>.json`.
fn registry_pid(name: &str) -> Option<u32> {
    let digits = name.strip_suffix(".json")?;
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

#[cfg(test)]
mod tests;
