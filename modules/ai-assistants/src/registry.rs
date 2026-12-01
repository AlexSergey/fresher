//! A running session's file, `~/.claude/sessions/<pid>.json`: of it only the session's id and folder are read.

use std::path::PathBuf;

use serde::Deserialize;

use crate::session_id::SessionId;

/// The two fields read; every other field of the file is skipped unread.
#[derive(Deserialize)]
struct RunningSession {
    #[serde(rename = "sessionId")]
    session_id: String,
    cwd: PathBuf,
}

/// The session id and the working folder `text` holds, or `None` unless it is JSON with a UUID `sessionId` and an
/// absolute `cwd`.
pub(crate) fn read(text: &str) -> Option<(SessionId, PathBuf)> {
    let running: RunningSession = serde_json::from_str(text).ok()?;
    let id = SessionId::parse(&running.session_id)?;
    running.cwd.is_absolute().then_some((id, running.cwd))
}

#[cfg(test)]
mod tests {
    use super::read;

    const ID: &str = "0a1b2c3d-4e5f-6789-abcd-ef0123456789";

    mod negative {
        use super::{ID, read};

        #[test]
        fn text_that_is_not_json_is_refused() {
            assert_eq!(read("pid 4"), None);
        }

        #[test]
        fn a_file_without_a_session_id_or_a_folder_is_refused() {
            assert_eq!(read(r#"{"cwd":"/work"}"#), None);
            assert_eq!(read(&format!(r#"{{"sessionId":"{ID}"}}"#)), None);
        }

        #[test]
        fn an_id_that_is_not_a_uuid_or_a_relative_folder_is_refused() {
            assert_eq!(read(r#"{"sessionId":"abc","cwd":"/work"}"#), None);
            assert_eq!(read(&format!(r#"{{"sessionId":"{ID}","cwd":"work"}}"#)), None);
        }
    }

    mod positive {
        use std::path::PathBuf;

        use super::{ID, read};
        use crate::session_id::SessionId;

        #[test]
        fn the_session_name_is_never_read() {
            // A `name` of the wrong type would fail a struct that held it; the two-field struct skips it.
            let text = format!(r#"{{"sessionId":"{ID}","cwd":"/work","name":{{"broken":[1,2}}"#);
            assert_eq!(read(&text), None, "malformed JSON is still refused as a whole");
            let text = format!(r#"{{"sessionId":"{ID}","cwd":"/work","name":42,"pid":7}}"#);
            assert_eq!(read(&text), Some((SessionId::parse(ID).unwrap(), PathBuf::from("/work"))));
        }
    }
}
