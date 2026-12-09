# Yours to decide

**Since:** 2026-11-30 · **For:** 0.4.0, after plan [053](../plans/053-ai-assistants-data/readme.md) (the user,
2026-11-30)

**Plan:** taken by [061](../plans/061-suggestions/readme.md) (built on `feat/061-suggestions`): becomes sections of
Suggestions, one sidebar entry (the user, 2026-12-09).

## Problem

After a scan, the Scan screen lists two kinds of things Fresher found but does not tick for the user: "Found, but left
out" (items a module held back for now) and "Described, not cleaned" (the Docker runtimes' cards, plan
[032](../plans/032-docker/readme.md)). Many of them are worth cleaning for someone who knows what they are, but they
make the Scan screen long, and nothing in those lists can be picked.

## Direction

- Scan keeps only what is ready to clean. Both lists move to a screen of their own in the sidebar, **Yours to
  decide** (the user, 2026-11-30), laid out like Largest.
- Three sections, because the reasons differ in kind:
  - **Held back for now**: held back only by time (changed within the days set in Settings, an app removed lately, a
    log written lately). The module knows what the item is; a row can be ticked by hand at High, goes through Review
    and the same cleaner checks as any pick (as Largest's picks do, plan
    [052](../plans/052-largest-folder-picks/readme.md)), and has Ignore and Show in Finder.
  - **Needs a step from you**: held back because Fresher cannot be sure or cannot act (an app is open, a list could not
    be read, installed elsewhere, not the user's, an incomplete scan, a download running). Never tickable (rules: a
    rule that cannot tell what a path is does not claim it); each row says what to do ("Quit {app} and scan again"),
    with Show in Finder and Ignore. The system's own holders join it as lines without a path (the agent's proposal,
    2026-12-01): a pending macOS update ("Install or cancel it in Software Update") and swap in use ("A restart gives
    back {size}"), read without root as [Storage explainer](./storage-explainer.md) describes.
  - **Described, not cleaned**: the Docker runtimes' cards with their figures and the commands to copy, as today.
    Fresher still runs no command that changes Docker (plan 032, decision 1). A card whose runtime is not running has
    **Check again** (a tester, 2026-12-03, taken by the user for 0.4.0): the user starts the runtime, presses it, and
    Fresher reads that runtime alone again, without a whole scan; nothing is read before the press.
  - **Measured, not for Fresher to remove** (the user, 2026-12-01): big holders of the user's own data that a file
    removal must never touch: the Photos library, Mail, Messages, a video editor's render cache, a messenger's media.
    Each line names the holder with its size and the exact place in the app or in System Settings where it is cleaned
    ("Photos → Settings → iCloud → Optimise Mac Storage"); nothing is tickable. The place is part of the module's
    table, next to the description, and a holder whose place is not known is not listed.
- Each left-out reason is marked in the core as time-only or not, so the UI never decides it.
- Later, the Docker section may list images and volumes one per line (deferred
  [Docker's other runtimes](../deferred/docker-other-runtimes.md)); removing one through the runtime's CLI would
  revisit plan 032's decision 1 and needs the user's word.

- In 0.5.0 its two advice sections ("Described, not cleaned" and "Measured, not for Fresher to remove") move to
  [Suggestions](./suggestions.md), maybe the whole screen with them (the user, 2026-12-03).

Open questions:

- Does a tick on a time-held item pass the days threshold for that item only, or should the screen offer to change
  the setting?
- The sidebar entry: always there, or only after a scan that found something for it?
