# 064/03 — Finish

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-14 · **Modules:** sandbox, e2e, app/ui, docs

| #   | Step                                                        | Status      | Modules              |
| --- | ----------------------------------------------------------- | ----------- | -------------------- |
| 01  | [The sandbox and the end-to-end tests](./01-sandbox-e2e.md) | ✔️ done | sandbox, e2e, app/ui |
| 02  | [The docs](./02-docs.md)                                    | ✔️ done | docs                 |

The user's walk follows, below.

## Conclusions

**Built on 2026-12-14** on `feat/064-lighter-suggestions`; merged before the walk, which is still to do. The global plan stays
in progress until the user has walked it.

- The sandbox `suggestions.toml` sets the threshold to 10 MB, so its files stay small (134 MB on the disk by `du`): six
  large held files (five in view, one folded), three small ones, a 14 MiB step and a 1 MiB step, and the running download
  that takes nothing on the disk, which must not show. A new optional case key `line` (`in-view`, `folded`, `hidden`) is
  checked by the autotest and named in `EXPECTED.md`.
- Playwright: flows for the legend, the tabs by pointer and keys, the fold both ways, a ticked small row, the setting
  100 MB to 500 MB with one `start_scan` in all, "Only small things", back from Details, and axe per tab. 29 baselines
  changed or new, each opened.
- Measured on the last commit: `npm run sandbox:test` 132 passed; `cargo nextest run -p fresher-sandbox -p fresher-e2e
  -p fresher-app` 1165 passed, 6 skipped; `npm run test:e2e:ui` 1164 passed, 1 skipped; vitest 2034 passed. Found: the
  five goldens changed only by `notable` and `suggestionsMinSize`; four others by the blocks of files that had none.
- After the final review's fixes: vitest 2051 passed; `npm run test:e2e:ui` 1166 passed, 1 skipped; `npm run sandbox:test`
  132 passed. Two baselines, "Suggestions with nothing to suggest" in both browsers, gained the line "From the scan 2
  minutes ago": they had been taken in the moment "Nothing else to do" showed before the scan's overview arrived.
- A flaky WebKit test found on the way, also failing on the base commit: [a known
  issue](../../../known-issues/ui-keyboard-e2e-hint-filter-webkit-flaky.md).
- Not done: a run of the sandbox by hand in the real app. That is the walk.

### The walk

1. `rm -rf sandbox/suggestions && npm run dev:sandbox -- suggestions`, with `EXPECTED.md` beside it.
2. [SU-01 to SU-07](../../../test-cases/suggestions.md), SU-07 being the new one for the fold and the threshold.
3. A real scan (`npm run dev`) to judge the 100 MB default: is the screen light, and is nothing you would want first
   behind "Show more"? The default is a guess until then.
