# 064 — A lighter Suggestions: tabs, the largest first, the small folded

**Status:** 🔨 in progress · **Version:** 0.5.0 · **Date:** 2026-12-13 · **Modules:** core, engine, app/tauri, app/ui,
sandbox, e2e, docs

A one-file draft from a tester's feedback on 0.4.0. Approved by the user on 2026-12-13. The recommended decisions are taken and listed under "Agent's
calls"; the details are in [`00-design.md`](./00-design.md).

## Intent

A tester of 0.4.0 (2026-12-13, translated): "'Quit Perplexity to free 0 bytes': if it is 0, do not show it. I would
show an app when it takes more than 500 MB, and only the 3 to 5 heaviest, the rest hidden until opened, because it
takes a lot of room and you have to scroll down to Your tools. Maybe tabs on top, a category on each: all of it on one
screen feels overloaded." And: "you have to scroll down, and something gets lost from view."

The user (the same day, translated): the points are valid; 500 MB is probably too high a threshold, so think about the
default and let Settings change it. After walking 0.4.0 the user also found the screen too complicated
([Simpler words and screens](../../ideas/simpler-words-and-screens.md)).

Today (plan [061](../061-suggestions/readme.md)) every section is drawn in full, one under another, and every line has
the same weight: a step that frees nothing takes as large a tile as one that frees 5 GB.

## Goals

- **Nothing that frees nothing.** A line whose files take 0 bytes on the disk is not drawn and not counted. The size is
  a true zero, not a rounded one: the files hold no blocks on the disk, as empty ones do. A line with no size by its nature ("Turn on
  Full Disk Access") stays.
- **A tab per section** in place of the long page: Needs a step, Your tools, Held back, Only you, Your data. Each tab
  shows its number of lines, the summary card above keeps every section's size, so what is on another tab stays in
  view. A press on a section in the summary's legend opens its tab. An empty section has no tab.
- **The largest first, five at most.** A tab shows its five largest lines of at least the threshold; all the others
  are under one line, "Show 12 more · 340 MB". Nothing is hidden without being named and counted.
- **The threshold is a setting**, "Smallest suggestion to show": 10 MB, 50 MB, **100 MB (default)**, 500 MB, 1 GB, the
  choices and the default of Largest's smallest file. It applies at once, with no new scan.
- The sidebar's count is the lines worth a look: those at or over the threshold and those with no size. The size
  "yours to decide" still sums everything, the folded lines included.

## Design in short

- **The core decides, the UI draws.** The engine drops the zero lines and says for each section how many lines and how
  many bytes are under the threshold (`Overview.suggestions`), so the sidebar, the summary, the Clean up tile and the
  tabs read one figure. Each line says which side of the threshold it is on. The UI only orders, shows five and folds.
- The setting is a core choice like `core.largest.min-size`, `core.suggestions.min-size`.
- **By section:**

  | Tab          | Threshold and five at most                                                                   |
  | ------------ | -------------------------------------------------------------------------------------------- |
  | Needs a step | yes; steps with no size (a permission to turn on) first, never folded                         |
  | Your tools   | no: a tool's card says what is unused inside it, which its size on the disk does not          |
  | Held back    | yes; a row ticked by the user stays in view, never folded                                     |
  | Only you     | no: at most three reasons, folded already                                                     |
  | Your data    | no: a handful of rows; the system's are shown from 1 GiB already                              |

- The tabs are the component Largest uses (`design/layout/tabs`), with its keyboard behaviour.
- The tab open first is the first one in the core's order; coming back from a tool's Details returns to its tab.

## Non-goals

- New names for the danger levels and the rest of [Simpler words and screens](../../ideas/simpler-words-and-screens.md):
  a plan of its own, after labels are tried on people who have never seen Fresher.
- A threshold on Clean up: everything there can be ticked and is worth its bytes.
- New kinds of suggestions.

## Plans

| #   | Plan                               | Status         | Depends on | What                                                     |
| --- | ---------------------------------- | -------------- | ---------- | -------------------------------------------------------- |
| 01  | [The numbers](./01-core/readme.md) | ✔️ done        | —          | the threshold's setting, zero lines, notable lines       |
| 02  | [The screen](./02-ui/readme.md)    | ✔️ done        | 01         | the tabs, the legend, the counts, the fold               |
| 03  | [Finish](./03-finish/readme.md)    | ✔️ done        | 02         | the sandbox, the end-to-end tests, the docs, the walk    |

## Open questions

None.

## Decisions

- 2026-12-13, the user: the plan is approved and starts with the mockups; it goes into 0.5.0 before
  [010 History](../010-history/readme.md).

- 2026-12-14, the user: build it autonomously, taking the recommended decisions: tabs, with no separate round of mockups. The
  built screen is judged in the walk.

## Agent's calls (to check)

1. **100 MB by default**, not 500 MB: several caches of 200 to 400 MB add up to gigabytes and would all be folded, and
   Largest already uses 100 MB, so one number means "big" in the whole app. A guess until it is checked against a few
   real scans, before it is fixed.
2. **Five lines**, the top of the tester's "3 to 5": a screen's worth in two columns.
3. One fold for both reasons (small, or beyond the fifth), so there is one thing to open, not two.
4. Folded lines stay in the total, so the sizes still add up.
5. Tabs rather than folded sections as the first choice; the mockups show both.

## Conclusions

**Built on 2026-12-14** on the branch `feat/064-lighter-suggestions`, with subagents, each task reviewed. **Merged into
`main` before the walk** on the same day, at the user's word ("merge it, I will check several at once later"): the plan
stays in progress until the user has walked it.

- The core drops the lines that free nothing, counts the lines worth a look (`notable`) and carries the threshold
  (`Overview.suggestionsMinSize`); the setting is "Smallest suggestion to show", 100 MB by default, and applies at once.
- Suggestions has a tab per section, a legend that opens them, one count of what is worth a look everywhere, and a fold
  of Needs a step and Held back: the five largest lines, the rest under "Show 12 more · 340 MB".
- The sandbox, the end-to-end tests, the baselines, the architecture, the testing guide and the test cases follow it
  (details in the sub-plans' conclusions). All suites were green on the last commit; one WebKit test that is flaky
  also on the base commit is a [known issue](../../known-issues/ui-keyboard-e2e-hint-filter-webkit-flaky.md).
- The agent's calls 1 to 5 above, and 6 to 14 of [`00-design.md`](./00-design.md), are still to check in the walk.

### The walk

1. `rm -rf sandbox/suggestions && npm run dev:sandbox -- suggestions`, with `EXPECTED.md`.
2. [SU-01 to SU-07](../../test-cases/suggestions.md).
3. A real scan, to judge the 100 MB default.

Then the plan is done.
