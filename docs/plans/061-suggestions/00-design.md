# 061 — Design: Suggestions

**Status:** 🔨 in progress · **Version:** 0.4.0 · **Date:** 2026-12-09 · **Modules:** core, system, engine, modules,
app/tauri, app/ui, sandbox, e2e, docs

## Intent

The user (2026-12-09, translated): one sidebar entry for everything Fresher found but does not tick; "the main thing
is to think through a beautiful design, so it looks great". The mockups came first and were approved the same day
("everything is great, let's move on"), with two changes from the user: Suggestions sits right under the first entry,
and the first entry is renamed, because "Scan" is everywhere while that screen is really what can be removed.

Mockups: the design canvas "Fresher 0.4.0 — Suggestions (plan 061)" (the user's claude.ai artifacts; not in the
repository). Three boards: the full screen, the slimmer Clean up screen, the states.

## Goals

- **Clean up** (the screen called Scan until now) holds only what can be cleaned: the disk card, "What you can
  remove" and its groups. Everything else Fresher found moves to **Suggestions**.
- **Suggestions** is one screen in the approved style: a summary card on top (a ring split by section, the total in
  its middle, a legend with each section's size), the separator "What you can do", then one tinted section per kind,
  each a group of tiles with an icon (never a bare list).
- Every line says what the user can do, in plain words, and every text, size and reason comes from the core.
- Fresher still only explains: it runs no command, opens no app's setting and removes nothing from Suggestions on its
  own. The only removal is a held-back line the user ticks by hand, which goes through Review and the cleaner's
  checks like any pick.

## Non-goals

- Running any command or app action for the user (Docker, Photos, Software Update).
- Docker's other runtimes and one line per image ([deferred](../../deferred/docker-other-runtimes.md)).
- The AI assistant's machine image ([deferred](../../deferred/ai-assistant-vm-image.md)), games, unused app features,
  more user-data holders: later rows, each checked on a real install first.
- The demo scenario and a new GIF of the screen ([deferred](../../deferred/demo-scenarios-for-new-screens.md)): when
  the README or the site wants a picture of it.

## The screens

### The sidebar

```
Clean up
Suggestions   16
Largest
Apps

Review
History

Settings
```

- **Clean up** replaces "Scan" as the entry's and the screen's title; the "Scan" / "Scan again" button stays on it,
  so "scan" is only the action. **History** replaces "Cleanups" (the list of past cleanups), so the two do not read
  alike. Internal ids, routes and file names keep their names (`scan`, `cleanups`): only what the user reads changes.
- Suggestions shows a count (the number of tiles and rows on it) after a scan that found any; no count before a scan
  or when there is nothing.

### Suggestions

From top to bottom (board 1):

1. The header: "Suggestions", "From the scan {time} ago", **Scan again**.
2. The summary card: the ring of the sections' sizes, "{size} yours to decide" in its middle; the title "{n} things
   Fresher found but does not tick"; the line "Each one says what to do. None of it is in “can be freed”, and Fresher
   removes none of it on its own."; the legend, one row per section shown, with its colour and size. With one section
   the card is one line, no ring (board 3a).
3. The separator "What you can do".
4. The sections, each with its icon, title, a short line after "·" and its size on the right; an empty section is
   not shown:

| Section                       | Colour | What is in it                                                                        | Tile                                                                                       |
| ----------------------------- | ------ | ------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------ |
| **Needs a step from you**     | green  | left out for a step: an app is open, a download running, a list unread, a folder macOS kept closed | the step as its title ("Quit Xcode to free 4.3 GB"), the reason, size, Show in Finder or the step's button |
| **Your tools**                | cyan   | the Docker runtimes' insights (plan [032](../032-docker/readme.md))                   | the figures, the used/unused bar, the command to copy, **Check again**, Details            |
| **Held back for now**         | violet | left out only by time: changed lately, an app removed lately                          | one row each, a checkbox, the High badge, size, Show in Finder                             |
| **Only you can remove**       | amber  | the block of plan [060](../060-what-fresher-cannot-remove/readme.md): needs an administrator, locked, protected by macOS | one row per reason with its text and Show in Finder, as today                              |
| **Your data and the system**  | pink   | the Photos library, Mail's attachments, Messages, a pending macOS update, swap in use | the holder, what it is, size, and the place where it is cleaned ("Photos › Settings › iCloud › Optimise Mac Storage") |

The order is by what frees most for the least effort, as approved in the mockups.

5. States (board 3): one section (3a), nothing to suggest (3b: one calm card "Nothing else to do"), Check again
   running (3c: the figures dimmed until the answer, "Asking Docker…"), a held-back row ticked (3d: the selection bar
   "1 picked · {size} · Review").

### Clean up

The screen keeps the disk card and "What you can remove" (board 2). "Found, but left out", "Fresher cannot remove
these" and "Described, not cleaned" leave it. Under the groups, after the separator "Not for Fresher to tick", one
tile: "{n} suggestions", a line of what they are, a thin bar in the sections' colours, and "Open Suggestions". No
tile when there is nothing to suggest.

## The design

### Core: every line knows its section

- `LeftOutKind::ForNow` splits in two, so the UI never guesses a section:
  - `Recent`: held back only by time (changed within the days set in Settings, an app removed lately, a log written
    lately). The module knows what the item is.
  - `NeedsStep`: held back until the user does something (an app is open, a download running, a list could not be
    read, could not tell, a partial scan).
  Every module's reasons are classified in its `decide.rs`; the contract test lists them. `NeedsAdministrator` and
  `Locked` stay as plan 060 made them.
- A `NeedsStep` reason may name what the step is about: `LeftOutItem` gains `subject: Option<Text>` (the app's name
  for an open app), so the tile can say "Quit Xcode to free 4.3 GB". Counts of one reason and one subject add up
  together. The step's title is a core text per reason (`<module>.left-out.<reason>.step`), the reason's sentence
  stays its line.
- **Held-back lines are findings**, so they can be picked by id like every pick: a module reports an item it holds
  back only by time as a finding marked `hold: Some(Hold::Recent)` instead of a left-out. The engine keeps such
  findings out of every total, `found`, "can be freed" and every whole-category plan (as it does the unremovable
  ones), lists them under `FindingSet::HeldBack`, and plans one only when its id is picked. Its danger in Review is
  High, whatever its category's level, and the cleaner checks it again like any finding.
- **Insights say their section and their place:** `Insight` gains `section` (`Tool` for Docker's, `Holder` for the
  user's data and the system) and `place: Option<Text>` (where the holder is cleaned). An insight of a holder whose
  place is not known is not made.
- `Overview` gains `suggestions`: per section, the number of lines and their size, so the sidebar count, the summary
  ring and the Clean up tile read one figure. Nothing in it is added to `found`.

### New: the user's data and the system's holders

- A module `user-data` (group: your files) reads, by `stat` and the walk, never by opening a file:
  - the Photos library (`~/Pictures/*.photoslibrary`, the one the walk sees), place: "Photos › Settings › iCloud ›
    Optimise Mac Storage", said only as "If you use iCloud Photos" since Fresher cannot tell;
  - Mail's attachments (`~/Library/Mail/V*/…/Attachments`), place: "Mail › Settings › Accounts › Download
    Attachments";
  - Messages' attachments (`~/Library/Messages/Attachments`), place: "Messages › Settings › General › Keep messages".
  Each under a size floor (1 GB) is not suggested. All three need Full Disk Access; without it they are not shown,
  and the coverage line says why.
- The system's holders come from facts the app reads without root ([Storage explainer](../../ideas/storage-explainer.md)):
  - swap in use (`vm.swapusage` through `fresher-system`): "A restart gives these back";
  - a pending macOS update: the Update volume and Preboot's size beyond their usual, already measured for the map
    (plan [012](../012-storage-map/readme.md)): "System Settings › General › Software Update". No network.
  They are insights of a small engine-side source, not a module, because they read no folder.
- Every row is checked on the user's Mac before it ships (the paths, the places' wording in the current macOS).

### Docker's Check again

A new command `check_insights(module)` runs one module's describe step alone (Docker's CLI read), only when pressed,
and sends `InsightsChanged { module, insights }`. The card keeps its figures dimmed while it runs and says "Asking
Docker…"; a runtime that is not running says so as today. Nothing is read before the press.

### UI

- `screens/suggestions/`: the screen, its summary card (the disk card's ring component reused with the sections'
  parts), the section heading, the tiles per kind, the empty state. Tokens: the five section colours are named
  semantic tokens (`--suggestion-step`, `-tool`, `-held`, `-only-you`, `-holder`) built from the existing primitives.
- `screens/scan/`: `left-out-only`, `cannot-remove` and `described-only` move to `screens/suggestions/` and become its
  sections; Clean up gets the "N suggestions" tile.
- Held-back rows tick into the same selection Review reads, at High; Review says a held-back line "changed lately"
  next to it, as it says a project folder may hold uncommitted work.
- The frame: the nav order and the two new labels; the count from `overview.suggestions`.

### Tests and docs

- Core and engine: the kinds' split, `subject`, held-back findings in no total and no category plan, picked by id,
  High in the view; `suggestions` sums; `check_insights`.
- Modules: every reason's kind in the contract tests; the modules that hold back by time report findings with
  `hold`; `user-data`'s rules on fixture trees.
- UI unit tests per component; e2e: the sidebar, the screen in its states, Check again, a held-back pick through
  Review, the Clean up tile; the gallery baselines.
- A case file `fixtures/sandboxes/suggestions.toml` with every section, and `EXPECTED.md` walked by hand.
- Docs: architecture (the sections, `Hold`, the new command), the categories' catalogue (`user-data`, the moved
  texts), the test cases, the README's and the site's words where they name "Scan" as the screen, the changelog.

## Open questions

None left: the mockups and the two renames are decided.

## Decisions

- One sidebar entry, Suggestions, holds the whole of Yours to decide as sections; the name Yours to decide goes (the
  user, 2026-12-09).
- The mockups are approved (the user, 2026-12-09: "overall I like it", then "everything is great, let's move on").
- Suggestions sits right under the first entry (the user, 2026-12-09).
- The entry and screen Scan is renamed **Clean up**, and Cleanups is renamed **History** (the user, 2026-12-09, from
  the agent's options).

- The plan and every agent's call below are approved; the implementation runs autonomously with subagents, taking
  the recommended decisions (the user, 2026-12-09).

## Agent's calls (to check)

1. The sections' order: a step from you, your tools, held back, only you, your data and the system.
2. Held-back lines are tickable at High; no other line ever is.
3. The summary's total is "yours to decide", never part of "can be freed".
4. Held-back items become findings with `hold` (pickable by id, checked again by the cleaner) instead of left-outs
   with a path the UI would send back.
5. `LeftOutKind::ForNow` splits into `Recent` and `NeedsStep`; the "could not tell" reasons are steps ("Scan again",
   "Turn on Full Disk Access") rather than a section of their own.
6. User-data holders in this plan: Photos, Mail's attachments, Messages' attachments, each over 1 GB, each checked on
   the user's Mac; others later.
7. The system's holders (swap, a pending update) are an engine source of insights, not a module.
8. Internal ids keep `scan` and `cleanups`; only the user's words change.
9. The "folders macOS kept closed" note leaves Clean up for a step tile ("Turn on Full Disk Access"); Clean up keeps
   only its one-line "partial scan" notice.
