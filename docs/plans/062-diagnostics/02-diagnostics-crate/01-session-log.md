# 062/02/01 — The crate and the session log

**Status:** ✔️ done · **Version:** 0.4.0 · **Date:** 2026-12-10 · **Modules:** diagnostics, scripts, docs

## What

- `crates/diagnostics/` (new): `Cargo.toml` (`fresher-diagnostics`, `[lints] workspace = true`, edition,
  rust-version, license and publish from the workspace; deps `fresher-core`, `tracing`, `thiserror`; dev-deps
  `fresher-testing`, `proptest`), `src/lib.rs` with `#![forbid(unsafe_code)]`, added to the workspace members.
- `scripts/check-crate-deps.ts`: the row `['fresher-diagnostics', ['fresher-core']]` and its test.
- `src/redact.rs`: `Redactor { home: Option<PathBuf> }`, `redact(&self, value: &str) -> LogValue` (`Plain`,
  `InHome`, `LeftOut`) by the four rules of the design (the home as a whole path prefix becomes `~`; any other `/`
  leaves the value out whole; 300 characters at most).
- `src/log.rs`: `SessionLog` implementing `tracing::Subscriber` (`enabled` for `info` and above; `event` visits
  the fields into `LogField { name, value: LogValue }`; spans get ids and are otherwise ignored);
  `LogLine { at, level, target, fields }`; a ring of 2 000 lines behind a `Mutex` (poison taken, never a panic);
  `set_home`, `lines() -> Vec<LogLine>`, `dropped()`, `len()`; `set_sink(Option<Box<dyn LogSink>>)` where
  `LogSink: Send + Sync { fn write(&self, line: &str); }` gets each new line written (and the ring's lines when set).
  The clock is the core's `Clock` port.
- `LogLine::write(&self, paths: ReportPaths) -> String`: `2026-12-11T14:03:05Z WARN target message key=value`; an
  `InHome` value as `<a path in your home>` when paths are left out.
- `docs/architecture/README.md`: the crate's row (the rest of the docs in 05/02).

## Interfaces

Produces: `SessionLog`, `LogSink`, `LogLine`, `LogValue`, `Redactor` for 02/02 and 03/01.

## Checks

- Negative first (`src/tests/`): before `set_home` any value with a `/` is left out; `/Users/anna/x` with home
  `/Users/ann` is left out; a bare, a quoted, a `Debug`-wrapped and an `=`-joined path outside the home are left
  out whole; a home path with spaces is `InHome` and no part of it leaks when paths are left out; a 10 000-character
  value is cut at 300; `debug` and `trace` events are not kept; the 2 001st line drops the first and counts it.
- Property (`proptest`): any text with the home or another absolute path spliced in, at any place, gives a written
  line with no `/` outside `~/…` and, with paths left out, no `~/` at all.
- Positive: an event's message and fields come back in order with the fake clock's time; a sink gets the ring's lines
  then each new one; `tracing::subscriber::with_default` drives every test (no global state).
- `cargo nextest run -p fresher-diagnostics`; `npm run check:crate-deps`; `npm run check:machete`; clippy, fmt.

## Conclusions

- `thiserror` is not a dependency yet: nothing in this step fails (the subscriber and the sink never return an
  error); the report adds it if it needs one. `SessionLog::new` and `set_home` take `&Path`, and `LogLine::level` is
  `tracing::Level`. `SESSION_LOG_CAPACITY` (2 000) and `MAX_VALUE_CHARS` (300) are public.
- The rule, deny by default: a value is cut at 300 characters first, and every `%2F` or `%2f` in it counts as a `/`
  (an `InHome` value is kept with it written `/`). A `/` continues a path only right after a letter, a digit, `.`, `_`,
  `-` or another `/`; any other character may stand inside a name, but a `/` after it starts another path. A value
  that, trimmed, is one path starting at the home (the home as a whole path prefix, no control character, no
  whitespace but the space, no `/..`, every `/` continuing the path) is `InHome` whole, so `~/My Projects/old app` and
  `~/a|b` are kept. In any other value the home becomes `~` only as a whole path (after the start, a space, a quote,
  `=`, `:`, an opening bracket, `,`, `;` or `<`; before `/`, the end, a quote, a closing bracket or `,`), and the `~/…`
  run it starts goes on over letters, digits, `/` and `._-+@#%&!~,` only; any `/` outside such a run, or not
  continuing it, leaves the whole value out. So `~/a|/etc/passwd`, `~/a,/Users/bob`, `~/a&/etc/passwd`,
  `cp ~/a -o/Volumes/Backup`, `~/a%2F..%2Fbob` and a home path with spaces inside a sentence are left out.
- Targets and field names that are not code identifiers (`[A-Za-z0-9_:]`) are written `unknown`.
- A value is formatted into a writer that stops at the cap, so a long or failing `Debug` neither allocates past it nor
  panics. A sink that panics is dropped (recording stops) and its panic goes no further than the log. A sink that
  logs while it writes does not wait for itself: the line it logs is kept in the ring only. The sink's lock is taken
  before the ring's, so a new sink gets every line once and in order.
