# 055/02/01 — The `version` shape and the `install` way back

**Status:** ✔️ done · **Version:** 0.3.0 · **Date:** 2026-12-03 · **Modules:** modules

`modules/dev-caches`: `NameShape::Version` (`tools.rs`, TOML `name = "version"`) with `name::version(&OsStr) ->
Option<&str>` (two or three groups of ASCII digits joined by `.`, the first of 1 to 3 digits, the others of 1 to 9); `decide.rs`' `fits` takes it; `lib.rs`'
`title` gives a `version`-shaped row's title the argument `version` (the folder's name). `ComesBack::Install` (TOML
`comes-back = "install"`) with the reason key `dev-caches.finding.reason-install` and its text (design 4). The
`tools.toml` header comment names both. No row uses them yet; the unit tests parse a table of their own.

Tests first, negative first: the names `version` refuses and takes (design 5); a `version` shape without a final `*`
is `ShapeWithoutStar`; a table row with `name = "version"` and a matched folder named `latest` is not claimed; a
folder named `24.15.0` is offered titled with `version = "24.15.0"`; an `install` row's finding carries
`reason-install`. Checks: `cargo nextest run -p fresher-module-dev-caches`, clippy, fmt.

**Built** (`fa1acf92`): as designed; the reason text `dev-caches.finding.reason-install` was added with the way back (Task 2), not with the texts of step 02.
