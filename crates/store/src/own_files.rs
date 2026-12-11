//! The names of the files the store writes atomically: the targets of its temporary files.

use crate::CachePolicy;
use crate::points::FILE_NAME as POINTS;
use crate::scan_cache::{current_file_name, previous_file_name};
use crate::session::MARKER_FILE_NAME as SESSION;
use crate::settings_file::FILE_NAME as SETTINGS;

/// The names of the files the store writes atomically: `settings.json`, both files of each scan cache slot under
/// `policy` (a save writes the current one, clearing writes both), `points.jsonl` (appended to, but rewritten whole at
/// its limit) and `session.json` (rewritten whole at each change). A temporary file of one of them is
/// `.<name>.<random>.tmp` (`atomic.rs`); the journal is only appended to, so it has none.
pub fn atomically_written_files(policy: CachePolicy) -> Vec<String> {
    let slots = (1..=policy.scopes.get()).flat_map(|number| [current_file_name(number), previous_file_name(number)]);
    std::iter::once(SETTINGS.to_owned()).chain(slots).chain([POINTS.to_owned(), SESSION.to_owned()]).collect()
}

#[cfg(test)]
mod tests {
    mod positive {
        use crate::{CachePolicy, atomically_written_files};

        #[test]
        fn names_the_settings_each_cache_file_the_points_and_the_session_marker() {
            assert_eq!(
                atomically_written_files(CachePolicy::DEFAULT),
                [
                    "settings.json",
                    "scan-1.bin",
                    "scan-1.previous.bin",
                    "scan-2.bin",
                    "scan-2.previous.bin",
                    "points.jsonl",
                    "session.json"
                ]
            );
        }
    }
}
