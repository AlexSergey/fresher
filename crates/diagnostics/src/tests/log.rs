mod negative {
    use std::fmt;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::path::PathBuf;

    use fresher_core::ReportPaths;

    use super::super::{RecordingSink, log_with_home, log_without_home, with_log, written};
    use crate::{LogSink, LogValue, MAX_VALUE_CHARS, SESSION_LOG_CAPACITY};

    /// A `Debug` that fails, as a broken implementation might.
    struct Failing;

    impl fmt::Debug for Failing {
        fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result {
            Err(fmt::Error)
        }
    }

    /// An error as `std::io` prints one, with a path in it.
    #[derive(Debug)]
    #[expect(dead_code, reason = "the fields are read through Debug only")]
    struct Os {
        code: i32,
        path: PathBuf,
    }

    #[test]
    fn leaves_out_every_value_with_a_slash_before_the_home_is_known() {
        let log = log_without_home();

        with_log(&log, || {
            tracing::info!(path = %"/Users/ann/Projects", "reading");
            tracing::info!("reading /Users/ann/Projects");
        });

        assert_eq!(log.len(), 2);
        assert!(log.lines().iter().flat_map(|line| &line.fields).any(|field| field.value == LogValue::LeftOut));
        for line in written(&log) {
            assert!(!line.contains('/'), "{line}");
            assert!(!line.contains("ann"), "{line}");
        }
    }

    #[test]
    fn keeps_no_path_outside_the_home_in_any_form() {
        let log = log_with_home();

        with_log(&log, || {
            tracing::warn!(path = %"/Volumes/Backup/zqone", "bare");
            tracing::warn!(path = ?PathBuf::from("/private/var/zqtwo"), "quoted");
            tracing::warn!(error = ?Os { code: 2, path: PathBuf::from("/opt/zqthree") }, "debug-wrapped");
            tracing::warn!("joined root=/etc/zqfour");
            tracing::warn!("could not read /Library/zqfive because it is gone");
            tracing::warn!(path = %"/Users/anna/zqsix", "a sibling home");
            tracing::warn!(path = %"/Users/ann/a /tmp/zqseven", "two paths");
        });

        assert_eq!(log.len(), 7);
        for line in written(&log) {
            assert!(!line.contains("zq"), "{line}");
            assert!(!line.contains("anna"), "{line}");
            assert!(!line.contains('/'), "{line}");
        }
    }

    #[test]
    fn no_part_of_a_home_path_with_spaces_is_written_when_paths_are_left_out() {
        let log = log_with_home();

        with_log(&log, || tracing::info!(path = %"/Users/ann/My Projects/old app", "found"));

        let line = &log.lines()[0];
        assert_eq!(line.fields[1].value, LogValue::InHome("~/My Projects/old app".into()));
        let left_out = line.write(ReportPaths::LeftOut);
        for part in ["My", "Projects", "old", "app", "~", "/"] {
            assert!(!left_out.contains(part), "{left_out}");
        }
    }

    #[test]
    fn cuts_a_long_value_at_the_cap() {
        let log = log_with_home();
        let value = "x".repeat(10_000);

        with_log(&log, || tracing::info!(value = %value, "{value}"));

        for field in &log.lines()[0].fields {
            assert_eq!(field.value, LogValue::Plain("x".repeat(MAX_VALUE_CHARS)), "{}", field.name);
        }
    }

    #[test]
    fn keeps_no_debug_or_trace_event() {
        let log = log_with_home();

        with_log(&log, || {
            tracing::debug!("a debug line");
            tracing::trace!("a trace line");
        });

        assert_eq!(log.len(), 0);
    }

    #[test]
    fn the_line_past_the_capacity_drops_the_oldest_and_counts_it() {
        let log = log_with_home();

        with_log(&log, || {
            for number in 0..=SESSION_LOG_CAPACITY {
                tracing::info!(number, "a line");
            }
        });

        assert_eq!(log.len(), SESSION_LOG_CAPACITY);
        assert_eq!(log.dropped(), 1);
        assert_eq!(log.lines()[0].fields[1].value, LogValue::Plain("1".into()));
    }

    #[test]
    fn a_failing_debug_value_does_not_panic() {
        let log = log_with_home();

        with_log(&log, || tracing::info!(value = ?Failing, "kept"));

        assert_eq!(log.len(), 1);
    }

    #[test]
    fn a_sink_that_logs_does_not_deadlock() {
        #[derive(Debug)]
        struct Chatty(RecordingSink);

        impl LogSink for Chatty {
            fn write(&self, line: &str) {
                tracing::warn!("the sink wrote a line");
                self.0.write(line);
            }
        }

        let log = log_with_home();
        let sink = RecordingSink::default();
        log.set_sink(Some(Box::new(Chatty(sink.clone()))));

        with_log(&log, || tracing::info!("one"));

        assert_eq!(sink.lines().len(), 1);
    }

    #[test]
    fn a_panic_hook_is_told_the_thread_is_inside_the_log_while_a_line_is_kept_or_written() {
        use std::sync::{Arc, Mutex, PoisonError};

        #[derive(Debug, Default)]
        struct Asking(Arc<Mutex<Vec<bool>>>);

        impl LogSink for Asking {
            fn write(&self, _: &str) {
                self.0.lock().unwrap_or_else(PoisonError::into_inner).push(crate::is_writing());
            }
        }

        /// A value that asks while the log records it.
        struct Formatting(Arc<Mutex<Vec<bool>>>);

        impl fmt::Debug for Formatting {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.lock().unwrap_or_else(PoisonError::into_inner).push(crate::is_writing());
                formatter.write_str("value")
            }
        }

        let log = log_with_home();
        let asked = Arc::new(Mutex::new(Vec::new()));
        log.set_sink(Some(Box::new(Asking(Arc::clone(&asked)))));

        with_log(&log, || tracing::info!(value = ?Formatting(Arc::clone(&asked)), "one"));

        assert_eq!(*asked.lock().unwrap(), [true, true]);
        assert!(!crate::is_writing());
    }

    #[test]
    fn a_panicking_sink_is_dropped_and_its_panic_stops_in_the_log() {
        #[derive(Debug)]
        struct Panicking(RecordingSink);

        impl LogSink for Panicking {
            #[expect(clippy::panic, reason = "the test needs a sink that panics while the log holds its locks")]
            fn write(&self, line: &str) {
                self.0.write(line);
                panic!("the sink broke");
            }
        }

        let log = log_with_home();
        let sink = RecordingSink::default();
        log.set_sink(Some(Box::new(Panicking(sink.clone()))));

        let outcome = catch_unwind(AssertUnwindSafe(|| {
            with_log(&log, || {
                tracing::info!("one");
                tracing::info!("two");
            });
        }));

        assert!(outcome.is_ok());
        assert_eq!(log.len(), 2);
        assert_eq!(sink.lines().len(), 1);
    }

    #[test]
    fn a_sink_that_panics_on_the_rings_lines_is_dropped() {
        #[derive(Debug)]
        struct Panicking;

        impl LogSink for Panicking {
            #[expect(clippy::panic, reason = "the test needs a sink that panics while the log replays its ring")]
            fn write(&self, _: &str) {
                panic!("the sink broke");
            }
        }

        let log = log_with_home();
        with_log(&log, || tracing::info!("one"));

        let outcome = catch_unwind(AssertUnwindSafe(|| log.set_sink(Some(Box::new(Panicking)))));
        with_log(&log, || tracing::info!("two"));

        assert!(outcome.is_ok());
        assert_eq!(log.len(), 2);
    }

    #[test]
    fn writes_a_target_or_a_field_name_that_is_not_code_as_unknown() {
        let log = log_with_home();

        with_log(&log, || tracing::info!(target: "/Users/bob/x", { "/opt/y" = 1, "a.b" = 2 }, "named"));

        let line = &log.lines()[0];
        assert_eq!(line.target, "unknown");
        let names: Vec<&str> = line.fields.iter().map(|field| field.name.as_str()).collect();
        assert_eq!(names, ["message", "unknown", "unknown"]);
        assert!(!line.write(ReportPaths::InHome).contains("bob"));
    }
}

mod positive {
    use std::path::PathBuf;

    use fresher_core::ReportPaths;

    use super::super::{RecordingSink, log_with_home, log_without_home, with_log};
    use crate::{LogField, LogValue};

    #[test]
    fn keeps_the_message_and_the_fields_in_order_at_the_clocks_time() {
        let log = log_with_home();

        with_log(&log, || {
            tracing::warn!(
                target: "fresher_engine::session",
                module = "docker",
                reason = "docker.failed.timeout",
                "a module failed"
            );
        });

        let line = &log.lines()[0];
        assert_eq!(line.at.secs(), super::super::NOW);
        assert_eq!(line.level, tracing::Level::WARN);
        assert_eq!(line.target, "fresher_engine::session");
        assert_eq!(
            line.fields,
            [
                LogField { name: "message".into(), value: LogValue::Plain("a module failed".into()) },
                LogField { name: "module".into(), value: LogValue::Plain("docker".into()) },
                LogField { name: "reason".into(), value: LogValue::Plain("docker.failed.timeout".into()) },
            ]
        );
        assert_eq!(
            line.write(ReportPaths::LeftOut),
            "2026-12-11T14:03:05Z WARN fresher_engine::session a module failed module=docker \
             reason=docker.failed.timeout"
        );
    }

    #[test]
    fn keeps_info_warn_and_error() {
        let log = log_with_home();

        with_log(&log, || {
            tracing::info!("i");
            tracing::warn!("w");
            tracing::error!("e");
        });

        let levels: Vec<_> = log.lines().iter().map(|line| line.level).collect();
        assert_eq!(levels, [tracing::Level::INFO, tracing::Level::WARN, tracing::Level::ERROR]);
    }

    #[test]
    fn writes_a_home_path_as_a_tilde_or_a_placeholder() {
        let log = log_with_home();

        with_log(&log, || tracing::info!(path = ?PathBuf::from("/Users/ann/Library/Caches"), "found"));

        let line = &log.lines()[0];
        assert!(line.write(ReportPaths::InHome).ends_with("found path=\"~/Library/Caches\""));
        assert!(line.write(ReportPaths::LeftOut).ends_with("found path=<a path in your home>"));
    }

    #[test]
    fn writes_a_value_left_out_as_its_placeholder() {
        let log = log_with_home();

        with_log(&log, || tracing::info!(path = %"/etc/hosts", "read"));

        assert!(log.lines()[0].write(ReportPaths::InHome).ends_with("read path=<left out: a path outside your home>"));
    }

    #[test]
    fn writes_a_value_on_one_line() {
        let log = log_with_home();

        with_log(&log, || tracing::info!("one\ntwo\rthree"));

        assert!(log.lines()[0].write(ReportPaths::InHome).ends_with("one two three"));
    }

    #[test]
    fn the_home_set_later_applies_to_the_lines_after_it() {
        let log = log_without_home();

        with_log(&log, || tracing::info!(path = %"/Users/ann/x", "before"));
        log.set_home(std::path::Path::new(super::super::HOME));
        with_log(&log, || tracing::info!(path = %"/Users/ann/x", "after"));

        let lines = log.lines();
        assert_eq!(lines[0].fields[1].value, LogValue::LeftOut);
        assert_eq!(lines[1].fields[1].value, LogValue::InHome("~/x".into()));
    }

    #[test]
    fn a_sink_gets_the_rings_lines_then_each_new_one() {
        let log = log_with_home();
        let sink = RecordingSink::default();

        with_log(&log, || tracing::info!("first"));
        log.set_sink(Some(Box::new(sink.clone())));
        with_log(&log, || tracing::info!(path = %"/Users/ann/x", "second"));
        log.set_sink(None);
        with_log(&log, || tracing::info!("third"));

        assert_eq!(
            sink.lines(),
            [
                "2026-12-11T14:03:05Z INFO fresher_diagnostics::tests::log::positive first",
                "2026-12-11T14:03:05Z INFO fresher_diagnostics::tests::log::positive second path=~/x",
            ]
        );
        assert_eq!(log.len(), 3);
    }

    #[test]
    fn an_event_inside_a_span_is_kept() {
        let log = log_with_home();

        with_log(&log, || {
            let span = tracing::info_span!("scan", root = %"/etc");
            span.in_scope(|| tracing::info!("inside"));
        });

        assert_eq!(log.len(), 1);
    }
}
