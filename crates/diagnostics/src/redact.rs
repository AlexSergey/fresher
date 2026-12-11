//! The privacy rules of the session log, applied to one field's value at a time; every doubt leaves the value out:
//!
//! 1. a value is cut at `MAX_VALUE_CHARS` characters first, so no file's contents can ride on a field and a cut never
//!    shortens a path into something the rules would keep; then every `%2F` or `%2f` counts as a `/` and every `%2E`
//!    or `%2e` as a `.`;
//! 2. a value that, trimmed, is one path starting at the home (the home as a whole path prefix, no control character,
//!    no whitespace but the space, every `/` right after a letter, a digit, `.`, `_`, `-` or `/`, never right after a
//!    `%XX` escape) is `InHome` whole, the home written `~`: a path with spaces is kept whole;
//! 3. in any other value, the home becomes `~` where it is a whole path (`/Users/ann`, `/Users/ann/…`, never
//!    `/Users/anna`), and the `~/…` it starts runs over letters, digits, `/` and `._-+@#%&!~,` only, a `/` continuing
//!    it only right after a letter, a digit, `.`, `_`, `-` or `/` (never right after a `%XX` escape); any other `/`
//!    leaves the whole value out, so a path with spaces inside a sentence is left out;
//! 4. a value that holds a `~` made by rule 2 or 3 is `InHome`, any other `Plain`; any `/..` leaves it out.

use std::path::Path;

/// The most characters a value keeps, so no file's contents can ride on a field.
pub const MAX_VALUE_CHARS: usize = 300;

/// Characters that may stand right before the home for it to start a path; also the start of the value or a space.
const BEFORE_PATH: &str = "\"'`=:([{,;<";
/// Characters that may follow the home for it to be the home itself; also `/`, the end of the value.
const AFTER_HOME: &str = "\"'`)]}>,";
/// The characters of a name in a `~/…` run inside other text, besides letters and digits.
const NAME_PUNCTUATION: &str = "._-+@#%&!~,";
/// The characters, besides letters and digits, after which a `/` continues a path; after any other, it starts one.
const BEFORE_SLASH: &str = "._-/";

/// A field's value after the privacy rules.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LogValue {
    /// A value with no path.
    Plain(String),
    /// A value with a path in the home, written `~/…`.
    InHome(String),
    /// A value that held a path outside the home, or one the rules could not tell: nothing of it is kept.
    LeftOut,
}

/// Applies the privacy rules for one home.
#[derive(Clone, Debug, Default)]
pub struct Redactor {
    /// The home's spelling without a trailing `/`; `None` when it is not known, is the root or is not absolute.
    home: Option<String>,
}

impl Redactor {
    pub fn new(home: Option<&Path>) -> Self {
        let home = home
            .and_then(|home| home.to_str())
            .map(|home| home.trim_end_matches('/'))
            .filter(|home| home.len() > 1 && home.starts_with('/'))
            .map(str::to_owned);
        Self { home }
    }

    /// `value` after the four rules.
    pub fn redact(&self, value: &str) -> LogValue {
        let value = slashes_decoded(&value.chars().take(MAX_VALUE_CHARS).collect::<String>());
        if value.contains("/..") {
            return LogValue::LeftOut;
        }
        let Some(home) = &self.home else {
            return if value.contains('/') { LogValue::LeftOut } else { LogValue::Plain(value) };
        };
        if let Some(path) = whole_home_path(value.trim(), home) {
            return LogValue::InHome(path);
        }
        let (text, made) = replace_home(&value, home);
        classify(text, &made)
    }
}

/// Rule 2: `value` written `~/…` when it is one path starting at the home.
fn whole_home_path(value: &str, home: &str) -> Option<String> {
    let rest = value.strip_prefix(home)?;
    let odd = |character: char| character.is_control() || (character.is_whitespace() && character != ' ');
    if !(rest.is_empty() || rest.starts_with('/')) || rest.chars().any(odd) {
        return None;
    }
    for (at, character) in rest.char_indices() {
        if character == '/' && at > 0 && !rest.get(..at).is_some_and(slash_may_follow) {
            return None;
        }
    }
    Some(format!("~{rest}"))
}

/// `value` with every whole occurrence of `home` written `~`, and the byte positions of the `~`s it made.
fn replace_home(value: &str, home: &str) -> (String, Vec<usize>) {
    let mut text = String::with_capacity(value.len());
    let mut made = Vec::new();
    let mut rest = value;
    let mut previous = None;

    while let Some(at) = rest.find(home) {
        let (before, found) = rest.split_at(at);
        let after = found.strip_prefix(home).unwrap_or(found);
        text.push_str(before);
        let previous_char = before.chars().next_back().or(previous);
        if starts_a_path(previous_char) && ends_the_home(after.chars().next()) {
            made.push(text.len());
            text.push('~');
            previous = Some('~');
        } else {
            text.push_str(home);
            previous = home.chars().next_back();
        }
        rest = after;
    }
    text.push_str(rest);
    (text, made)
}

/// Rule 3: every `/` must be inside a `~/…` run made by `replace_home`; a run ends at any character that is not a
/// name's or `/`.
fn classify(text: String, made: &[usize]) -> LogValue {
    let mut in_home = false;
    let mut previous = None;
    for (at, character) in text.char_indices() {
        if character == '/' {
            let after_made = previous == Some('~') && at.checked_sub(1).is_some_and(|tilde| made.contains(&tilde));
            if after_made {
                in_home = true;
            } else if !(in_home && text.get(..at).is_some_and(slash_may_follow)) {
                return LogValue::LeftOut;
            }
        } else if !is_name(character) {
            in_home = false;
        }
        previous = Some(character);
    }
    if made.is_empty() { LogValue::Plain(text) } else { LogValue::InHome(text) }
}

/// `value` with every `%2F`, `%2f`, `%2E` or `%2e` written `/` or `.`, so an encoded slash or dot is held to the same
/// rules as a plain one.
pub(crate) fn slashes_decoded(value: &str) -> String {
    value.replace("%2F", "/").replace("%2f", "/").replace("%2E", ".").replace("%2e", ".")
}

/// Whether a `/` right after `before` continues the path `before` ends in: after a letter, a digit, `.`, `_`, `-` or
/// `/`, but not after a `%XX` escape, which could hide any punctuation.
pub(crate) fn slash_may_follow(before: &str) -> bool {
    let mut last = before.chars().rev();
    let Some(last_char) = last.next() else {
        return false;
    };
    let escaped = last_char.is_ascii_hexdigit()
        && last.next().is_some_and(|tens| tens.is_ascii_hexdigit())
        && last.next() == Some('%');
    !escaped && (last_char.is_alphanumeric() || BEFORE_SLASH.contains(last_char))
}

/// Whether `character` may be part of a name in a `~/…` run.
fn is_name(character: char) -> bool {
    character.is_alphanumeric() || NAME_PUNCTUATION.contains(character)
}

/// Whether a path may start right after `previous` (`None`: the start of the value).
fn starts_a_path(previous: Option<char>) -> bool {
    previous.is_none_or(|previous| previous.is_whitespace() || BEFORE_PATH.contains(previous))
}

/// Whether the home ends right before `next` (`None`: the end of the value).
fn ends_the_home(next: Option<char>) -> bool {
    next.is_none_or(|next| next == '/' || AFTER_HOME.contains(next))
}
