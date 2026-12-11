use std::path::Path;

use crate::Redactor;

fn redactor() -> Redactor {
    Redactor::new(Some(Path::new(super::HOME)))
}

mod negative {
    use std::path::Path;

    use super::redactor;
    use crate::{LogValue, MAX_VALUE_CHARS, Redactor};

    #[test]
    fn leaves_out_every_value_with_a_slash_before_the_home_is_known() {
        let redactor = Redactor::new(None);

        for value in ["/Users/ann/Projects", "~/Projects", "a/b", "1/2 done", "/"] {
            assert_eq!(redactor.redact(value), LogValue::LeftOut, "{value:?}");
        }
    }

    #[test]
    fn leaves_out_a_sibling_home_that_starts_like_the_home() {
        for value in ["/Users/anna", "/Users/anna/x", "\"/Users/anna/x\"", "/Users/ann.old/x", "/Users/ann x/y"] {
            assert_eq!(redactor().redact(value), LogValue::LeftOut, "{value:?}");
        }
    }

    #[test]
    fn leaves_out_a_path_outside_the_home_in_any_form() {
        let values = [
            "/etc/hosts",
            "\"/Volumes/Backup/x\"",
            "Os { code: 2, kind: NotFound, path: \"/private/var/x\" }",
            "root=/opt/data",
            "could not read /Library/Caches now",
            "/Users/bob/Documents",
            "copied ~/a to /tmp/b",
            "~/a=/etc/x",
            "\"~/a\" and \"/etc/x\"",
            "PATH=~/bin:/usr/bin",
            "x/Users/ann/y",
            "/x/Users/ann/y",
            "/Users/ann/../bob/secret",
            "file:///etc/hosts",
            "/Users/ann/a|/etc/passwd",
            "/Users/ann/link->/Volumes/Data/x",
            "cp /Users/ann/a -o/Volumes/Backup",
            "/Users/ann/a)/opt/x",
            "copied /Users/ann/a x/Users/bob/secret to the Trash",
            "/Users/ann/a\u{1}/etc/passwd",
            "/Users/ann/a /etc/passwd",
            "\"/Users/ann/a\"|/etc/passwd",
            "found /Users/ann/a|/etc/passwd",
            "files /Users/ann/a,/Users/bob/secret",
            "/Users/ann/a,/Volumes/Bob/x",
            "x=/Users/ann/a,/Users/bob",
            "/Users/ann/a&/etc/passwd",
            "/Users/ann/a!/opt/x",
            "/Users/ann/a~/etc",
            "x /Users/ann/a+/Volumes/Data",
            "/Users/ann/a@/etc/x",
            "/Users/ann/a#/etc/x",
            "/Users/ann/a%/etc/x",
            "/Users/ann/a\u{2028}x/etc/passwd",
            "/Users/ann/a\u{a0}x/etc/passwd",
            "/Users/ann/a\tx/etc/passwd",
            "/Users/ann/a%2F..%2Fbob",
            "/Users/ann/a%2f..%2fbob",
            "/Users/ann/%2E%2E/%2E%2E/bob",
            "/Users/ann/a%2f%2e%2e%2fbob",
            "see /Users/ann/x%2C%2FUsers%2Fbob",
            "see /Users/ann/x%40%2FUsers%2Fbob",
            "/Users/ann/a%20/Users/bob",
            "%2FUsers%2Fbob%2Fsecret",
            "/Users/ann/a %2Fetc%2Fpasswd",
            "see /Users/ann/a,%2Fetc",
        ];

        for value in values {
            assert_eq!(redactor().redact(value), LogValue::LeftOut, "{value:?}");
        }
    }

    #[test]
    fn the_reviewers_cases_are_left_out_with_a_home_spelled_with_a_trailing_slash() {
        let redactor = Redactor::new(Some(Path::new("/Users/ann/")));
        let values = [
            "/Users/ann/a|/etc/passwd",
            "/Users/ann/link->/Volumes/Data/x",
            "cp /Users/ann/a -o/Volumes/Backup",
            "/Users/ann/a)/opt/x",
            "copied /Users/ann/a x/Users/bob/secret",
            "/Users/ann/a\u{1}/etc/passwd",
        ];

        for value in values {
            assert_eq!(redactor.redact(value), LogValue::LeftOut, "{value:?}");
        }
    }

    #[test]
    fn leaves_out_a_home_path_with_spaces_inside_a_sentence() {
        assert_eq!(redactor().redact("found /Users/ann/My Projects/app here"), LogValue::LeftOut);
    }

    #[test]
    fn leaves_out_a_path_given_as_the_home_relative_text_it_did_not_make() {
        assert_eq!(redactor().redact("~/Projects"), LogValue::LeftOut);
    }

    #[test]
    fn a_root_or_relative_home_is_no_home() {
        for home in ["/", "", "Users/ann"] {
            let redactor = Redactor::new(Some(Path::new(home)));

            assert_eq!(redactor.redact("/Users/ann/x"), LogValue::LeftOut, "{home:?}");
        }
    }

    #[test]
    fn cuts_a_long_value_at_the_cap() {
        let long = "é".repeat(10_000);

        assert_eq!(redactor().redact(&long), LogValue::Plain("é".repeat(MAX_VALUE_CHARS)));
    }

    #[test]
    fn a_home_path_cut_by_the_cap_is_left_out() {
        let value = format!("{}{}", "a ".repeat(147), "/Users/ann/x");

        assert_eq!(redactor().redact(&value), LogValue::LeftOut);
    }
}

mod positive {
    use super::redactor;
    use crate::LogValue;

    #[test]
    fn keeps_a_value_without_a_path() {
        assert_eq!(redactor().redact("module=docker"), LogValue::Plain("module=docker".into()));
    }

    #[test]
    fn writes_the_home_as_a_tilde() {
        let cases = [
            ("/Users/ann", "~"),
            ("/Users/ann/", "~/"),
            ("/Users/ann/Library/Caches", "~/Library/Caches"),
            ("\"/Users/ann/Library\"", "\"~/Library\""),
            ("Os { path: \"/Users/ann/x\" }", "Os { path: \"~/x\" }"),
            ("root=/Users/ann/x", "root=~/x"),
            ("in /Users/ann/x and /Users/ann/y", "in ~/x and ~/y"),
        ];

        for (value, expected) in cases {
            assert_eq!(redactor().redact(value), LogValue::InHome(expected.into()), "{value:?}");
        }
    }

    #[test]
    fn keeps_the_punctuation_of_a_name_before_a_letter_and_reads_an_encoded_slash_as_one() {
        let cases = [
            ("/Users/ann/a,b/c&d!e", "~/a,b/c&d!e"),
            ("copied /Users/ann/x+y/@z#1 to the Trash", "copied ~/x+y/@z#1 to the Trash"),
            ("/Users/ann/a%2Fb", "~/a/b"),
        ];

        for (value, expected) in cases {
            assert_eq!(redactor().redact(value), LogValue::InHome(expected.into()), "{value:?}");
        }
    }

    #[test]
    fn keeps_a_home_path_with_spaces_whole() {
        assert_eq!(
            redactor().redact("/Users/ann/My Projects/old app/build"),
            LogValue::InHome("~/My Projects/old app/build".into())
        );
    }

    #[test]
    fn keeps_a_whole_value_that_is_one_home_path_whatever_its_names_hold() {
        let cases = [
            ("/Users/ann/a x/b", "~/a x/b"),
            ("/Users/ann/a|b", "~/a|b"),
            ("  /Users/ann/Photos (old) x/y  ", "~/Photos (old) x/y"),
        ];

        for (value, expected) in cases {
            assert_eq!(redactor().redact(value), LogValue::InHome(expected.into()), "{value:?}");
        }
    }
}
