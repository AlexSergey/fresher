# 064/01 — The numbers

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-14 · **Modules:** core, engine, app/tauri, app/ui

| #   | Step                                                              | Status      | Modules                         |
| --- | ----------------------------------------------------------------- | ----------- | ------------------------------- |
| 01  | [The threshold, zero lines and notable lines](./01-threshold.md)  | ✔️ done | core, engine, app/tauri, app/ui |

## Conclusions

**Built on 2026-12-14** on `feat/064-lighter-suggestions` (merged before the walk; the user has not walked it yet).

- `core.suggestions.min-size`, "Smallest suggestion to show": the choices and the default of Largest's smallest file
  (100 MB), effect `Now`. `Overview.suggestionsMinSize` is the threshold the engine used.
- `Sizes::takes_nothing()` (`allocated == 0` and complete) judges a zero line everywhere: needs-a-step counts, recent
  counts, held findings and Only you reasons are dropped before counting; `get_findings` for `held-back` leaves them out,
  so its total agrees with the section. An incomplete zero stays.
- `notable` in `SuggestionTotal` and `SuggestionsTotal`: a step or held-back line of at least the threshold, every
  coverage step, every line of the other sections. A held finding is judged by its own size. `lines` and `sizes` keep
  their meaning.
- Found: the 14 Rust tests that went red (five goldens, five sandbox autotests, four in `crates/e2e/tests/temp.rs`)
  held files that take no blocks; each was confirmed by giving the files blocks before any golden was touched. The
  engine reads the threshold and releases the settings lock before it locks the results.
- The interface needed no change to ask the overview again when the setting changes: any `setting-changed` marks it stale.
- Left for the walk: the setting's row on the real settings page (no test renders that row).
