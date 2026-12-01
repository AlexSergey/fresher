//! A session's id, as its transcript and its folders are named.

/// The length of a session id: five lowercase hex groups of 8, 4, 4, 4 and 12 digits, with hyphens between.
const LENGTH: usize = 36;
const HYPHENS: [usize; 4] = [8, 13, 18, 23];
const TRANSCRIPT_SUFFIX: &str = ".jsonl";

/// A session's id: a UUID in lowercase.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct SessionId(String);

impl SessionId {
    /// The id `name` is, or `None` when it is not a lowercase UUID.
    pub(crate) fn parse(name: &str) -> Option<Self> {
        let shaped = name.len() == LENGTH
            && name.bytes().enumerate().all(|(index, byte)| {
                if HYPHENS.contains(&index) { byte == b'-' } else { matches!(byte, b'0'..=b'9' | b'a'..=b'f') }
            });
        shaped.then(|| Self(name.into()))
    }

    /// The id a transcript's file name `<id>.jsonl` holds.
    pub(crate) fn transcript_id(name: &str) -> Option<Self> {
        Self::parse(name.strip_suffix(TRANSCRIPT_SUFFIX)?)
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::SessionId;

    const ID: &str = "0a1b2c3d-4e5f-6789-abcd-ef0123456789";

    mod negative {
        use super::{ID, SessionId};

        #[test]
        fn names_that_are_not_ids_are_refused() {
            let upper = ID.to_uppercase();
            let short = ID.replacen('-', "", 1);
            let moved = "0a1b2c3d4-e5f-6789-abcd-ef0123456789";
            let not_hex = "0a1b2c3d-4e5f-6789-abcd-ef012345678g";
            for name in ["", "memory", upper.as_str(), short.as_str(), moved, not_hex] {
                assert_eq!(SessionId::parse(name), None, "{name:?}");
            }
        }

        #[test]
        fn a_transcript_name_needs_its_suffix() {
            for name in [ID, &format!("{ID}.json"), &format!("{ID}.jsonl.bak"), "notes.jsonl", ".jsonl"] {
                assert_eq!(SessionId::transcript_id(name), None, "{name:?}");
            }
        }
    }

    mod positive {
        use super::{ID, SessionId};

        #[test]
        fn an_id_and_its_transcript_name_read() {
            assert_eq!(SessionId::parse(ID).map(|id| id.as_str().to_owned()), Some(ID.into()));
            assert_eq!(SessionId::transcript_id(&format!("{ID}.jsonl")), SessionId::parse(ID));
        }
    }
}
