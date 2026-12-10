//! What `Info.plist` says of a backup: the device's name, its model and the date of the backup.

use std::collections::BTreeMap;

use fresher_core::Timestamp;
use fresher_core::plist::PlistValue;

/// The only keys of `Info.plist` the module asks for.
pub(crate) const INFO_KEYS: [&str; 5] =
    ["Display Name", "Device Name", "Product Name", "Product Type", "Last Backup Date"];

/// The device a backup is of, as `Info.plist` describes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Description {
    /// The device's name: `Display Name`, else `Device Name`.
    pub(crate) device: String,
    /// The device's model: `Product Name`, else `Product Type` as it is.
    pub(crate) model: String,
    /// `Last Backup Date`.
    pub(crate) made: Timestamp,
}

impl Description {
    /// The description the values give; `None` when the name, the model or the date is missing. A text that is empty
    /// or only whitespace counts as missing, and so does a value of the wrong kind.
    pub(crate) fn from_values(values: &BTreeMap<String, PlistValue>) -> Option<Self> {
        let made = match values.get("Last Backup Date") {
            Some(PlistValue::Date(made)) => *made,
            _ => return None,
        };
        Some(Self {
            device: first_text(values, "Display Name", "Device Name")?,
            model: first_text(values, "Product Name", "Product Type")?,
            made,
        })
    }
}

/// The text of `first`, else the text of `second`; a missing, empty or non-text value is skipped.
fn first_text(values: &BTreeMap<String, PlistValue>, first: &str, second: &str) -> Option<String> {
    [first, second].into_iter().find_map(|key| match values.get(key) {
        Some(PlistValue::Text(text)) if !text.trim().is_empty() => Some(text.clone()),
        _ => None,
    })
}

#[cfg(test)]
mod tests;
