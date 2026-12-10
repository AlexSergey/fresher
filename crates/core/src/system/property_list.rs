//! Reading the asked keys of one property list a module's matches showed: a backup's `Info.plist`. Read-only, one
//! bounded no-follow read through the same port as `small_file`; only strings and dates of the asked keys are
//! returned, and the bytes and values are never logged or kept.

use std::collections::BTreeMap;

use crate::ReadError;
use crate::plist::{PlistValue, read_values};

/// The most bytes a module may read of one property list.
pub const PROPERTY_LIST_LIMIT: usize = 64 * 1024 * 1024;

/// What reading the asked keys of one property list found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PropertyList {
    /// The asked keys that hold a string or a date; a key that is absent or of another kind is not in it.
    Values(BTreeMap<String, PlistValue>),
    /// Nothing of that name is there any more.
    Missing,
    /// Something of that name is there but is not a regular file (a link, a folder, a socket): never followed.
    NotAFile,
    /// Longer than [`PROPERTY_LIST_LIMIT`].
    TooLong,
    /// Not a property list, or one that breaks its format.
    Malformed,
    /// It could not be read (permissions, privacy protection, a broken disk).
    Unreadable,
}

/// What a read of at most `PROPERTY_LIST_LIMIT + 1` bytes found, keeping only `keys`.
pub(crate) fn judge(read: Result<Vec<u8>, ReadError>, keys: &[&str]) -> PropertyList {
    match read {
        Ok(bytes) if bytes.len() > PROPERTY_LIST_LIMIT => PropertyList::TooLong,
        Ok(bytes) => match read_values(&bytes, PROPERTY_LIST_LIMIT) {
            Ok(mut values) => {
                values.retain(|key, _| keys.contains(&key.as_str()));
                PropertyList::Values(values)
            }
            Err(_) => PropertyList::Malformed,
        },
        Err(ReadError::Vanished) => PropertyList::Missing,
        Err(ReadError::Replaced) => PropertyList::NotAFile,
        Err(ReadError::NoPermission | ReadError::Guarded | ReadError::Interrupted | ReadError::Failed) => {
            PropertyList::Unreadable
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::Path;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use crate::plist::PlistValue;
    use crate::{ReadError, SmallFiles, SystemFacts};

    use super::PropertyList;

    const KEYS: [&str; 2] = ["Display Name", "Last Backup Date"];

    /// Answers `answer` to every read, of at most the asked limit; counts the reads and keeps the last limit.
    struct Answering {
        answer: Result<Vec<u8>, ReadError>,
        reads: AtomicUsize,
        last_limit: AtomicUsize,
    }

    impl SmallFiles for Answering {
        fn head(&self, _folder: &Path, _name: &str, limit: usize) -> Result<Vec<u8>, ReadError> {
            self.reads.fetch_add(1, Ordering::SeqCst);
            self.last_limit.store(limit, Ordering::SeqCst);
            self.answer.clone().map(|bytes| bytes.into_iter().take(limit).collect())
        }
    }

    fn answering(answer: Result<Vec<u8>, ReadError>) -> Arc<Answering> {
        Arc::new(Answering { answer, reads: AtomicUsize::new(0), last_limit: AtomicUsize::new(0) })
    }

    fn facts(files: &Arc<Answering>) -> SystemFacts {
        crate::system::facts::nothing_known_but(Arc::clone(files) as Arc<dyn SmallFiles>)
    }

    fn read(answer: Result<Vec<u8>, ReadError>) -> PropertyList {
        facts(&answering(answer)).property_list(Path::new("/backup"), "Info.plist", &KEYS)
    }

    const XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<plist version=\"1.0\"><dict>\
        <key>Display Name</key><string>Sam's phone</string>\
        <key>Phone Number</key><string>+1 555 0100</string>\
        <key>Build</key><integer>7</integer>\
        <key>Last Backup Date</key><date>2026-03-01T10:20:30Z</date>\
        </dict></plist>";

    /// A binary list of `Display Name` = `Bo`, `Phone Number` = `55` and `Last Backup Date` = 2001-01-01.
    fn binary() -> Vec<u8> {
        let mut bytes = b"bplist00".to_vec();
        let mut offsets = Vec::new();
        let mut object = |bytes: &mut Vec<u8>, encoded: &[u8]| {
            offsets.push(u8::try_from(bytes.len()).unwrap_or(u8::MAX));
            bytes.extend_from_slice(encoded);
        };
        object(&mut bytes, &[0xD3, 1, 3, 5, 2, 4, 6]);
        for text in ["Display Name", "Bo", "Phone Number", "55", "Last Backup Date"] {
            let length = u8::try_from(text.len()).unwrap_or(0);
            // A length of 15 or more is an integer object after the marker.
            let mut encoded = if length < 15 { vec![0x50 | length] } else { vec![0x5F, 0x10, length] };
            encoded.extend_from_slice(text.as_bytes());
            object(&mut bytes, &encoded);
        }
        let mut date = vec![0x33];
        date.extend_from_slice(&0.0_f64.to_be_bytes());
        object(&mut bytes, &date);
        let table = u64::try_from(bytes.len()).unwrap_or(0);
        bytes.extend_from_slice(&offsets);
        bytes.extend_from_slice(&[0; 6]);
        bytes.extend_from_slice(&[0, 1, 1]);
        bytes.extend_from_slice(&u64::try_from(offsets.len()).unwrap_or(0).to_be_bytes());
        bytes.extend_from_slice(&0_u64.to_be_bytes());
        bytes.extend_from_slice(&table.to_be_bytes());
        bytes
    }

    /// The values of a read that found a property list; nothing when it found anything else.
    fn values(answer: Result<Vec<u8>, ReadError>) -> BTreeMap<String, PlistValue> {
        match read(answer) {
            PropertyList::Values(values) => values,
            _ => BTreeMap::new(),
        }
    }

    mod negative {
        use std::collections::BTreeMap;
        use std::path::Path;

        use crate::ReadError;

        use super::super::{PROPERTY_LIST_LIMIT, PropertyList};
        use super::{KEYS, read, values};

        #[test]
        fn a_missing_file_is_missing() {
            assert_eq!(read(Err(ReadError::Vanished)), PropertyList::Missing);
        }

        #[test]
        fn a_link_or_a_folder_is_not_a_file() {
            assert_eq!(read(Err(ReadError::Replaced)), PropertyList::NotAFile);
        }

        #[test]
        fn any_other_read_error_is_unreadable() {
            for error in [ReadError::NoPermission, ReadError::Guarded, ReadError::Interrupted, ReadError::Failed] {
                assert_eq!(read(Err(error)), PropertyList::Unreadable, "{error:?}");
            }
        }

        #[test]
        fn one_byte_over_the_limit_is_too_long() {
            assert_eq!(read(Ok(vec![b'x'; PROPERTY_LIST_LIMIT + 1])), PropertyList::TooLong);
        }

        #[test]
        fn bytes_that_are_not_a_property_list_are_malformed() {
            assert_eq!(read(Ok(b"just some text".to_vec())), PropertyList::Malformed);
        }

        #[test]
        fn a_key_not_asked_is_never_returned() {
            for bytes in [super::XML.as_bytes().to_vec(), super::binary()] {
                let values = values(Ok(bytes));
                assert!(!values.contains_key("Phone Number"));
                assert!(values.keys().all(|key| KEYS.contains(&key.as_str())));
            }
        }

        #[test]
        fn an_asked_key_of_another_kind_is_absent() {
            let facts = super::facts(&super::answering(Ok(super::XML.as_bytes().to_vec())));

            let found = facts.property_list(Path::new("/backup"), "Info.plist", &["Build"]);

            assert_eq!(found, PropertyList::Values(BTreeMap::default()));
        }

        #[test]
        fn a_system_that_knows_nothing_reads_nothing() {
            let facts = crate::system::nothing_known();

            assert_eq!(facts.property_list(Path::new("/backup"), "Info.plist", &KEYS), PropertyList::Unreadable);
        }
    }

    mod positive {
        use std::path::Path;
        use std::sync::atomic::Ordering;

        use crate::Timestamp;
        use crate::plist::PlistValue;

        use super::super::PROPERTY_LIST_LIMIT;
        use super::{KEYS, answering, binary, facts, values};

        fn text(value: &str) -> PlistValue {
            PlistValue::Text(value.to_owned())
        }

        #[test]
        fn the_asked_keys_of_an_xml_list_are_read() {
            let values = values(Ok(super::XML.as_bytes().to_vec()));

            assert_eq!(values.len(), 2);
            assert_eq!(values["Display Name"], text("Sam's phone"));
            assert_eq!(values["Last Backup Date"], PlistValue::Date(Timestamp::from_secs(1_772_360_430)));
        }

        #[test]
        fn the_asked_keys_of_a_binary_list_are_read() {
            let values = values(Ok(binary()));

            assert_eq!(values.len(), 2);
            assert_eq!(values["Display Name"], text("Bo"));
            assert_eq!(values["Last Backup Date"], PlistValue::Date(Timestamp::from_secs(978_307_200)));
        }

        #[test]
        fn each_call_asks_the_port_once_with_the_limit_and_one() {
            let files = answering(Ok(super::XML.as_bytes().to_vec()));
            let facts = facts(&files);

            for calls in 1..=2 {
                facts.property_list(Path::new("/backup"), "Info.plist", &KEYS);
                assert_eq!(files.reads.load(Ordering::SeqCst), calls);
            }
            assert_eq!(files.last_limit.load(Ordering::SeqCst), PROPERTY_LIST_LIMIT + 1);
        }
    }
}
