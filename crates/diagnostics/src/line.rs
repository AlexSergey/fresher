//! One line of the session log and how it is written.

use fresher_core::{ReportPaths, Timestamp};
use tracing::Level;

use crate::redact::LogValue;
use crate::time::utc;

/// The field that holds an event's message.
const MESSAGE: &str = "message";
const IN_HOME: &str = "<a path in your home>";
const LEFT_OUT: &str = "<left out: a path outside your home>";

/// One event of the session, its values already redacted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogLine {
    pub at: Timestamp,
    /// `INFO`, `WARN` or `ERROR`: the log keeps nothing below `INFO`.
    pub level: Level,
    /// The module path of the call site, `fresher_engine::session`.
    pub target: String,
    /// The message (the field `message`) and the other fields, in the call site's order.
    pub fields: Vec<LogField>,
}

/// One field of an event: its name and its redacted value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogField {
    pub name: String,
    pub value: LogValue,
}

impl LogLine {
    /// `2026-12-11T14:03:05Z WARN fresher_engine::session a module failed module=docker`, on one line. With
    /// `ReportPaths::LeftOut` a value in the home is written as a placeholder.
    pub fn write(&self, paths: ReportPaths) -> String {
        let mut line = format!("{} {} {}", utc(self.at), self.level, self.target);
        for field in &self.fields {
            line.push(' ');
            if field.name != MESSAGE {
                line.push_str(&field.name);
                line.push('=');
            }
            push_one_line(&mut line, value_text(&field.value, paths));
        }
        line
    }
}

fn value_text(value: &LogValue, paths: ReportPaths) -> &str {
    match (value, paths) {
        (LogValue::Plain(text), _) | (LogValue::InHome(text), ReportPaths::InHome) => text,
        (LogValue::InHome(_), ReportPaths::LeftOut) => IN_HOME,
        (LogValue::LeftOut, _) => LEFT_OUT,
    }
}

/// Pushes `text` with every control character, a line break included, as a space.
fn push_one_line(line: &mut String, text: &str) {
    line.extend(text.chars().map(|character| if character.is_control() { ' ' } else { character }));
}
