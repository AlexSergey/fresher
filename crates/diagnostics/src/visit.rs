//! Reads an event's fields into bounded text: no value is formatted past the cap, and a failing `Debug` or
//! `Display` never panics.

use std::fmt::{self, Write as _};

use tracing::field::{Field, Visit};

use crate::redact::MAX_VALUE_CHARS;

/// The fields of one event, in the order the call site gave them, each value at most `MAX_VALUE_CHARS` characters.
#[derive(Debug, Default)]
pub(crate) struct Fields {
    pub(crate) values: Vec<(&'static str, String)>,
}

impl Visit for Fields {
    fn record_str(&mut self, field: &Field, value: &str) {
        self.values.push((field.name(), value.chars().take(MAX_VALUE_CHARS).collect()));
    }

    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        let mut text = Bounded::default();
        // A value longer than the cap, or a failing implementation, ends the writing early; what was written stays.
        let _ = write!(text, "{value:?}");
        self.values.push((field.name(), text.text));
    }
}

/// A writer that keeps the first `MAX_VALUE_CHARS` characters and refuses the rest.
#[derive(Debug, Default)]
struct Bounded {
    text: String,
    chars: usize,
}

impl fmt::Write for Bounded {
    fn write_str(&mut self, part: &str) -> fmt::Result {
        for character in part.chars() {
            if self.chars == MAX_VALUE_CHARS {
                return Err(fmt::Error);
            }
            self.text.push(character);
            self.chars += 1;
        }
        Ok(())
    }
}
