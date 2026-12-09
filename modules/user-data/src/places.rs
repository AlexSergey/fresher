//! The three holders, the places the walk shows them at, and what the matches of one scan saw of them. Nothing here
//! reads the disk: a holder's size is what the walk summed below its folders.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use fresher_core::{ByteSize, CancelToken, Claim, EntryKind, Interest, InterestError, KnownFolder, Pattern, Subtree};

/// The least a holder takes on the disk, its folders together, for the module to describe it.
pub(crate) const HOLDER_FLOOR: ByteSize = ByteSize::new(1 << 30);

/// The suffix of a Photos library's folder name.
const LIBRARY_SUFFIX: &str = ".photoslibrary";

/// The letter Mail's data folders start with, before the version's digits (`V10`).
const MAIL_VERSION_LETTER: char = 'V';

/// What the user keeps that macOS or its app lets them make smaller, in the order the module describes them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Holder {
    /// Each `~/Pictures/<name>.photoslibrary` folder.
    PhotosLibrary,
    /// Each `~/Library/Mail/V<digits>` folder: the mail of every account and its attachments.
    Mail,
    /// `~/Library/Messages/Attachments`.
    MessagesAttachments,
}

impl Holder {
    /// Every holder, in the order of the module's interests: the interest at index `i` is `ALL[i]`'s.
    pub(crate) const ALL: [Self; 3] = [Self::PhotosLibrary, Self::Mail, Self::MessagesAttachments];

    /// The insight's identity and the middle of its text keys (`user-data.<identity>.title`).
    pub(crate) const fn identity(self) -> &'static str {
        match self {
            Self::PhotosLibrary => "photos-library",
            Self::Mail => "mail",
            Self::MessagesAttachments => "messages-attachments",
        }
    }

    /// The holder of the module's interest at `index`.
    pub(crate) fn of_interest(index: usize) -> Option<Self> {
        Self::ALL.get(index).copied()
    }

    /// The holder's interest: each of its folders as an item, so the walk goes on inside it and the folder stays
    /// visible to the Largest screen, the map and every other module.
    pub(crate) fn interest(self) -> Result<Interest, InterestError> {
        let under =
            |folder, path: &str| Interest::new(Pattern::Under(folder, path.to_owned()), Claim::Item, Vec::new());
        match self {
            Self::PhotosLibrary => {
                under(KnownFolder::Home, "Pictures/*")?.only_suffixes(vec![LIBRARY_SUFFIX.to_owned()])
            }
            Self::Mail => under(KnownFolder::Library, "Mail/*"),
            Self::MessagesAttachments => under(KnownFolder::Library, "Messages/Attachments"),
        }
    }

    /// Whether a match at `path` of `kind` is one of the holder's folders: only a folder is (never a file, a link or
    /// anything else with the name), and of Mail's only a `V` followed by digits.
    pub(crate) fn takes(self, path: &Path, kind: EntryKind) -> bool {
        kind == EntryKind::Folder
            && match self {
                Self::Mail => path.file_name().and_then(|name| name.to_str()).is_some_and(is_mail_version),
                Self::PhotosLibrary | Self::MessagesAttachments => true,
            }
    }
}

/// `V` followed by one or more ASCII digits (`V10`): the folder Mail keeps one version of its data in.
pub(crate) fn is_mail_version(name: &str) -> bool {
    name.strip_prefix(MAIL_VERSION_LETTER)
        .is_some_and(|digits| !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()))
}

/// What `folders` take on the disk together, each as `subtree` answers it; `None` when there is no folder, or when one
/// of them is not a folder of the walk or was not read in full (a size the walk could not see whole is not said).
pub(crate) fn size(folders: &[&Path], subtree: impl Fn(&Path) -> Option<Subtree>) -> Option<ByteSize> {
    if folders.is_empty() {
        return None;
    }
    let mut total = 0_u64;
    for folder in folders {
        let seen = subtree(folder).filter(|seen| seen.complete)?;
        total = total.saturating_add(seen.sizes.allocated.bytes());
    }
    Some(ByteSize::new(total))
}

/// A folder the walk matched, with the holder it is one of.
pub(crate) type Folder = (Holder, PathBuf);

/// The holders' folders matched for one scan, kept with the scan's cancel token: a scan cancelled before its `finish`
/// leaves its folders behind, and the next scan, with another token, drops them.
#[derive(Debug, Default)]
pub(crate) struct Gathered {
    scan: Mutex<Option<(CancelToken, Vec<Folder>)>>,
}

impl Gathered {
    /// Keeps `folder` of `holder` for the scan of `token`, dropping what an earlier scan left.
    pub(crate) fn add(&self, token: &CancelToken, holder: Holder, folder: PathBuf) {
        let mut kept = self.lock();
        match kept.as_mut() {
            Some((owner, folders)) if owner.is_same(token) => folders.push((holder, folder)),
            _ => *kept = Some((token.clone(), vec![(holder, folder)])),
        }
    }

    /// The folders matched for the scan of `token`, each with its holder; nothing is kept after.
    pub(crate) fn take(&self, token: &CancelToken) -> Vec<Folder> {
        match self.lock().take() {
            Some((kept, folders)) if kept.is_same(token) => folders,
            _ => Vec::new(),
        }
    }

    /// The lock, even after a panic while it was held: what it guards is a plain list.
    fn lock(&self) -> MutexGuard<'_, Option<(CancelToken, Vec<Folder>)>> {
        self.scan.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
