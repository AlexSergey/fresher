# 061 — Suggestions: one screen for everything Fresher does not tick

**Status:** ✔️ done · **Version:** 0.4.0 · **Date:** 2026-12-09 · **Modules:** core, system, engine, modules,
app/tauri, app/ui, sandbox, e2e, docs

Drafted on 2026-12-09 from the 0.4.0 roadmap talk; the mockups were approved the same day with two changes (Suggestions
under the first entry; Scan renamed Clean up, Cleanups renamed History). Approved by the user on 2026-12-09 with every agent's call ("looks all right, start the implementation"); built
on `feat/061-suggestions`.

## Goal

Clean up holds only what can be cleaned; everything else Fresher found is on one screen, **Suggestions**, laid out by
what the user can do, in the approved style, with a summary on top and the sidebar's count. The design:
[`00-design.md`](./00-design.md). The ideas it takes: [Suggestions](../../ideas/suggestions.md),
[Yours to decide](../../ideas/yours-to-decide.md).

## Plans

| #   | Plan                                                               | Status   | Modules                                         |
| --- | ------------------------------------------------------------------ | -------- | ----------------------------------------------- |
| 00  | Mockups (the design canvas, approved 2026-12-09)                   | ✔️ done  | docs                                            |
| 01  | [Every line knows its section](./01-core-sections/readme.md)       | ✔️ done | core, engine, modules, testing                  |
| 02  | [The user's data and the system's holders](./02-holders/readme.md) | ✔️ done | core, system, engine, modules, testing, sandbox |
| 03  | [Docker's Check again](./03-check-again/readme.md)                 | ✔️ done | core, engine, modules, app/tauri                |
| 04  | [The screens](./04-ui/readme.md)                                   | ✔️ done | app/ui, app/tauri, e2e                          |
| 05  | [Sandbox, docs and the walk](./05-finish/readme.md)                | ✔️ done | sandbox, e2e, docs                              |

01 goes first (its types feed the rest); 02 and 03 can run in parallel after it; 04 after 01, taking the holders and
Check again as they land; 05 last.

## Conclusions

**Built on 2026-12-09** on `feat/061-suggestions` with subagents (25 tasks, each reviewed, one final whole-branch
review and its fix wave), **squash-merged into `main` before the user's walk** at the user's request ("you can merge
and push, I will look later"). **Done on 2026-12-12, after the
user's walk** (translated: "I checked all the cases, everything works, no remarks").

- Core: `LeftOutKind` is `Kept | Recent | NeedsStep | NeedsAdministrator | Locked`; a needs-step count carries the
  step the engine titles (`<reason>.step`, the open app as `subject`). Held-back findings (`Hold::Recent`) for temp,
  logs, AI assistants' sessions, downloads and old projects' build output: in no total, claim or category plan,
  planned only by their own id, at High, bound by the newest file inside. Insights carry a section, a place and a
  size; `Overview.suggestions` and `suggestionsTotal` sum the five sections; swap and a waiting macOS update are the
  system's holders; the module `user-data` describes the Photos library, Mail and Messages' attachments; Docker's
  Check again re-reads one runtime on the press (`check_insights`).
- UI: Clean up (was Scan), Suggestions with its count, History (was Cleanups); the Suggestions screen with its summary
  ring and five sections, as in the approved mockups; Clean up keeps one "N suggestions" tile.
- Outside the plan: serde_json 1.0.157 for three new advisories that stopped the pre-push gate.
- Agent's rulings during the build (all reported to the user in chat): only items held by time alone become
  tickable (app leftovers and JetBrains' recent items stay untickable lines); step tiles have no Show in Finder (a
  left-out has no id); a held item Fresher cannot remove is under Only you; a held item's time covers every file
  inside it; the waiting-update row is built at 1 GiB of the `Update` volume, unconfirmed on a Mac with an update
  staged; the Suggestions total comes from the core.

**Checked in the walk** (`npm run dev:sandbox -- suggestions`, its `EXPECTED.md`, and a real scan; test cases
SU-01..SU-06): the Photos and Mail sizes with Full Disk Access, the swap line, each place's wording on the current
macOS, Check again with a runtime running and stopped, a held pick through Review to the Trash and back, the step
titles' wording (Ollama's especially), and whether a fully left-out category's details are missed now that its lines
live on Suggestions.

**Found in the walk**, outside this plan's code and fixed on `main`: no room between the notices of a category that is
not available (`ebfc3a56`), and the scan's progress waiting at 99 % (`6e90bd0a`,
[known issue](../../known-issues/fixed/ui-scan-progress-waits-at-99.md)). The user also finds the Suggestions screen
too complicated; that is the idea [Simpler words and screens](../../ideas/simpler-words-and-screens.md).
