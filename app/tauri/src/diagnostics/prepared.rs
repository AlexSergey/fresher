//! The report the user is looking at: the text a save writes is the text under the latest id, never a newer one.

use fresher_core::ReportId;

/// A prepared report: its text and the file name the preview gave it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Kept {
    pub(crate) text: String,
    pub(crate) file_name: String,
}

/// The latest prepared report; preparing another replaces it, so an older id is refused like an unknown one.
#[derive(Debug, Default)]
pub(super) struct Prepared {
    next: u64,
    latest: Option<(ReportId, Kept)>,
}

impl Prepared {
    /// Keeps `text` under a new id, in place of the report kept before.
    pub(super) fn keep(&mut self, kept: Kept) -> ReportId {
        self.next += 1;
        let id = ReportId::new(self.next);
        self.latest = Some((id, kept));
        id
    }

    /// The report kept under `id`; `None` for an id never given and for one a later report replaced.
    pub(super) fn get(&self, id: ReportId) -> Option<&Kept> {
        self.latest.as_ref().filter(|(latest, _)| *latest == id).map(|(_, kept)| kept)
    }
}
