# 061 — Suggestions: one screen for everything Fresher does not tick

**Status:** 📝 draft · **Version:** 0.4.0 · **Date:** 2026-12-09 · **Modules:** core, engine, modules, app/tauri,
app/ui, sandbox, e2e, docs

Drafted on 2026-12-09 from the 0.4.0 roadmap talk. A draft in one file: the recommended decisions are taken and listed
under "Agent's calls"; the detailed `00-design.md` and the steps come once the mockups are approved.

## Intent

The user (2026-12-09, translated): one sidebar entry for everything Fresher found but does not tick; "the main thing
is to think through a beautiful design, so it looks great". The first step is a redesign of the UI shown to the user
as mockups **before anything else is built**.

Today the Scan screen ends with "Found, but left out" (the module tiles, the "Fresher cannot remove these" block of plan
[060](../060-what-fresher-cannot-remove/readme.md)) and "Described, not cleaned" (the Docker cards of plan
[032](../032-docker/readme.md)). Nothing there can be picked, yet it sits under the cleanup and reads as part of it.
The ideas: [Suggestions](../../ideas/suggestions.md) and [Yours to decide](../../ideas/yours-to-decide.md), both for
0.4.0.

## Goals

- **Scan holds only what can be cleaned.** Everything else moves to a new sidebar entry, **Suggestions**.
- Suggestions is laid out by what the user can do, each section a tinted group of tiles with an icon, the style of the
  approved Scan and Largest screens (a summary on top, a separator, then the tiles; never a bare list):
  - **Needs a step from you**: an app is open ("Quit Xcode to free 4.3 GB"), a list could not be read, an incomplete
    scan, a download running. Each row says the step; Show in Finder; never tickable.
  - **Only you can remove**: the block of plan 060 (needs an administrator, locked, protected by macOS), with its
    texts.
  - **Held back for now**: held back only by time (changed lately, an app removed lately). A row may be ticked by hand
    at High and goes through Review and the cleaner's checks, as Largest's picks do (plan
    [052](../052-largest-folder-picks/readme.md)).
  - **Your tools**: the Docker cards with their figures and the commands to copy, plus **Check again** per runtime
    (a tester, 2026-12-03): reads that runtime alone, only when pressed.
  - **Your data and the system**: big holders Fresher never removes, each with the exact place where it is cleaned
    (Photos' "Optimise Mac Storage", Mail's attachments, Messages' "Keep messages"), a pending macOS update, swap in
    use ("a restart gives back N"); read without root, as the [Storage explainer](../../ideas/storage-explainer.md)
    describes.
- A summary on top: how much Suggestions could give back if the user follows them, split by section (a coloured bar or
  ring, like the disk card), never added to "can be freed".
- The sidebar entry shows a count, so the user knows there is something to look at; an empty section is not shown.
- Every text, size and reason comes from the core; the UI only renders (CLAUDE.md, TypeScript rules).

## Non-goals

- Running any command or app action for the user (Docker, Photos, Software Update): Fresher still only explains.
- The Claude desktop app's machine image: no Mac here has the app; it stays deferred
  ([ai-assistant-vm-image](../../deferred/ai-assistant-vm-image.md)).
- Games, more user-data holders and unused app features: later rows, each checked on a real install first.

## Steps (rough)

1. **Mockups** (first, alone): the Suggestions screen in its states (full, one section, empty), the slimmer Scan
   screen, the sidebar entry with its count, the Docker card with Check again, a row ticked from Held back. Shown to
   the user as a design canvas; nothing else starts before the user approves them.
2. `00-design.md` and the steps from the approved mockups.
3. Core and engine: each left-out reason marked by section (step, only-you, time, tool); the system and user-data
   holders as typed lines with their place texts; one query for the screen.
4. Docker's Check again (one runtime read on demand).
5. The UI: the screen, the move from Scan, the sidebar entry, picks from Held back through Review.
6. A case file `fixtures/sandboxes/suggestions.toml` with every section, e2e, the gallery baselines, the docs
   (architecture, the categories' catalogue where a text moves), the walk.

## Agent's calls (to check)

1. **One entry, Suggestions**, holds the whole of Yours to decide as sections (the user, 2026-12-09: "one sidebar
   entry is great"); the name Yours to decide goes.
2. The sections are ordered by what frees most for the least effort: a step from you first, the tools, held back,
   only you, your data and the system.
3. Held back rows are tickable at High (as the idea says); all other rows never are.
4. The summary's total is "could give back", never part of "can be freed".
5. The left-out lines leave the Scan screen entirely; Scan shows one line "N suggestions, M GB" that opens the screen.
6. User-data holders in this plan: Photos, Mail, Messages only, each checked on the user's Mac; others later.
