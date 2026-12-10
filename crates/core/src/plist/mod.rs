//! A reader of the values of the top-level dictionary of a property list, in the XML form and the binary form
//! (`bplist00`). Pure parsing of bytes: the caller reads the file.
//!
//! Only strings and dates are returned; every other value kind is skipped. A value that cannot be decoded (non-ASCII
//! bytes in a binary ASCII string, invalid UTF-16, a date that does not fit) drops its entry instead of failing the
//! read; so does a key that cannot be decoded.

mod binary;
mod date;
mod xml;

#[cfg(test)]
mod tests;

use std::collections::BTreeMap;

use crate::Timestamp;

/// The largest property list [`read_strings`] reads: 1 MiB.
pub const MAX_PLIST: usize = 1024 * 1024;

const BINARY_MAGIC: &[u8] = b"bplist00";
const UTF8_BOM: &[u8] = b"\xEF\xBB\xBF";
const XML_STARTS: [&[u8]; 3] = [b"<?xml", b"<plist", b"<!DOCTYPE"];

/// A value of the top-level dictionary that the reader returns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlistValue {
    /// A string.
    Text(String),
    /// A date, in whole seconds since the Unix epoch; never before 1970.
    Date(Timestamp),
}

/// Why a property list could not be read.
#[derive(Clone, Debug, thiserror::Error, PartialEq, Eq)]
pub enum PlistError {
    /// The input is larger than the limit of the read.
    #[error("the property list is larger than the limit of the read")]
    TooLarge,
    /// The input is neither an XML nor a binary property list.
    #[error("the input is not a property list")]
    NotAPlist,
    /// The input claims to be a property list but breaks its format.
    #[error("the property list is malformed: {0}")]
    Malformed(&'static str),
    /// The top-level object is not a dictionary.
    #[error("the top-level object of the property list is not a dictionary")]
    NotADictionary,
}

/// Reads the entries of the top-level dictionary of a property list of at most [`MAX_PLIST`] bytes whose value is a
/// string.
pub fn read_strings(bytes: &[u8]) -> Result<BTreeMap<String, String>, PlistError> {
    let values = read_values(bytes, MAX_PLIST)?;
    let strings = values
        .into_iter()
        .filter_map(|(key, value)| match value {
            PlistValue::Text(text) => Some((key, text)),
            PlistValue::Date(_) => None,
        })
        .collect();
    Ok(strings)
}

/// Reads the entries of the top-level dictionary of a property list of at most `limit` bytes whose value is a string
/// or a date.
///
/// The form is detected from the first bytes: `bplist00` is the binary form; `<?xml`, `<plist` or `<!DOCTYPE`, after
/// an optional UTF-8 byte order mark and whitespace, is the XML form. When a key repeats, the last value wins. An XML
/// date is read only as `YYYY-MM-DDTHH:MM:SSZ`; a binary date only when it is finite and not before 1970, its
/// fraction of a second dropped.
///
/// The strings of the dictionary may decode to at most 4 × `limit` bytes together, so many keys sharing one string
/// cannot grow beyond it.
pub fn read_values(bytes: &[u8], limit: usize) -> Result<BTreeMap<String, PlistValue>, PlistError> {
    if bytes.len() > limit {
        return Err(PlistError::TooLarge);
    }
    if bytes.starts_with(BINARY_MAGIC) {
        return binary::read_values(bytes, limit);
    }
    let text = bytes.strip_prefix(UTF8_BOM).unwrap_or(bytes);
    let start = text.iter().position(|byte| !byte.is_ascii_whitespace()).unwrap_or(text.len());
    let rest = text.get(start..).unwrap_or_default();
    if XML_STARTS.iter().any(|prefix| rest.starts_with(prefix)) {
        xml::read_values(rest)
    } else {
        Err(PlistError::NotAPlist)
    }
}
