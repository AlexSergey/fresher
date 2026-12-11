//! Any text with the home or another absolute path spliced in, at any place, or both in any order, gives no value
//! that keeps anything of the path outside the home: the outside path's names carry the marker `zq`, which no other
//! part of the input holds, and no written line may hold it. With paths left out, a line holds no `~/` and no `/`.

use proptest::prelude::*;

use crate::LogValue;
use fresher_core::ReportPaths;

/// Text around the spliced paths: anything but `z`, `q` and capitals, so neither `zq` nor the home can be formed.
const TEXT: &str = "[a-py0-9 \"'=:(){}\\[\\],;<>~./\\\\_-]{0,20}";
/// The relative part of a path inside the home, spaces included.
const IN_HOME: &str = "[a-p0-9 ._-]{0,12}(/[a-p0-9 ._-]{1,12}){0,3}";
/// A path outside the home, each name marked with `zq`.
const OUTSIDE: &str =
    "(/Users/annzq|/Volumes/zq[a-p]{0,6}|/zq[a-p]{1,6}|/private/var/zq[a-p]{0,6})(/zq[a-p ]{0,6}){0,3}";
/// What joins two paths: words, pipes, arrows, options, punctuation of names, spaces, control characters.
const JOINER: &str = "[a-p |>)!o,&+@#%~\\-\\x01\\t\\n]{0,8}";
/// The joiner's last character, right before the second path: a break, or punctuation a name may hold but after
/// which a `/` starts another path.
const BREAK: &str = "[ |>),&!+@#%~\\x01\\t\\n]";

/// The path as a call site might log it: bare, quoted, in a `Debug` error, after `=`.
fn wrapped(path: &str) -> impl Strategy<Value = String> + use<> {
    prop_oneof![
        Just(path.to_owned()),
        Just(format!("{path:?}")),
        Just(format!("Os {{ code: 2, path: {path:?} }}")),
        Just(format!("root={path}")),
    ]
}

fn in_home() -> impl Strategy<Value = String> {
    prop_oneof![Just(super::HOME.to_owned()), IN_HOME.prop_map(|rest| format!("{}/{rest}", super::HOME))]
}

/// One path in text, and whether it is outside the home.
fn spliced() -> impl Strategy<Value = (String, bool)> {
    let path = prop_oneof![in_home().prop_map(|path| (path, false)), OUTSIDE.prop_map(|path| (path, true))]
        .prop_flat_map(|(path, outside)| wrapped(&path).prop_map(move |wrapped| (wrapped, outside)));

    (TEXT, path, TEXT).prop_map(|(before, (path, outside), after)| (format!("{before}{path}{after}"), outside))
}

/// A path in the home and one outside it, in either order, joined by text, in text.
fn both() -> impl Strategy<Value = String> {
    (TEXT, in_home(), JOINER, BREAK, OUTSIDE, any::<bool>(), TEXT).prop_map(
        |(before, home, joiner, last, outside, home_first, after)| {
            let (first, second) = if home_first { (home, outside) } else { (outside, home) };
            format!("{before}{first}{joiner}{last}{second}{after}")
        },
    )
}

/// Logs `value` as a message and as a `Debug` field; answers the log.
fn logged(value: &str) -> std::sync::Arc<crate::SessionLog> {
    let log = super::log_with_home();
    super::with_log(&log, || {
        tracing::info!(value = %value, "{value}");
        tracing::info!(value = ?value, "spliced");
    });
    log
}

/// The part of a written line after its time, level and target.
fn values(line: &str) -> &str {
    line.splitn(4, ' ').nth(3).unwrap_or("")
}

fn check_written(log: &crate::SessionLog) -> Result<(), TestCaseError> {
    for line in log.lines() {
        for field in &line.fields {
            match &field.value {
                LogValue::Plain(text) => {
                    prop_assert!(!text.contains('/'), "{text}");
                    prop_assert!(text.chars().count() <= crate::MAX_VALUE_CHARS);
                }
                LogValue::InHome(text) => prop_assert!(text.chars().count() <= crate::MAX_VALUE_CHARS),
                LogValue::LeftOut => {}
            }
        }
        let in_home = line.write(ReportPaths::InHome);
        let left_out = line.write(ReportPaths::LeftOut);
        for written in [&in_home, &left_out] {
            let values = values(written);
            prop_assert!(!values.contains("zq"), "{written}");
            prop_assert!(!values.contains(super::HOME), "{written}");
            prop_assert!(!values.contains("/.."), "{written}");
        }
        prop_assert!(!left_out.contains("~/"), "{left_out}");
        prop_assert!(!left_out.contains('/'), "{left_out}");
    }
    Ok(())
}

proptest! {
    #[test]
    fn a_written_line_holds_no_path_outside_the_home((value, outside) in spliced()) {
        let log = logged(&value);

        check_written(&log)?;
        if outside {
            let lines = log.lines();
            let carrying = [&lines[0].fields[0], &lines[0].fields[1], &lines[1].fields[1]];
            for field in carrying {
                prop_assert_eq!(&field.value, &LogValue::LeftOut, "{:?}", value);
            }
        }
    }

    #[test]
    fn a_value_with_a_home_path_and_an_outside_path_is_left_out(value in both()) {
        let log = logged(&value);

        check_written(&log)?;
        let lines = log.lines();
        let carrying = [&lines[0].fields[0], &lines[0].fields[1], &lines[1].fields[1]];
        for field in carrying {
            prop_assert_eq!(&field.value, &LogValue::LeftOut, "{:?}", value);
        }
    }
}
