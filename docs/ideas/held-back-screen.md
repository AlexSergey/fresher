# A screen for what was held back

**Since:** 2026-11-30 · **For:** 0.4.0, after plan [053](../plans/053-ai-assistants-data/readme.md) (the user,
2026-11-30)

## Problem

After a scan, the Scan screen lists "Found, but left out": items a module found but held back for now. Many of them are
worth cleaning for someone who knows what they are, but they make the Scan screen long, and nothing in that list can
be picked.

## Direction

- The list leaves the Scan screen for a screen of its own, laid out like Largest: **Held back** (the agent's proposal
  for the name; "On hold" and "Not yet" were the alternatives).
- Two sections, because the reasons differ in kind:
  - **Yours to decide**: held back only by time (changed within the days set in Settings, an app removed lately, a log
    written lately). The module knows what the item is; a row can be ticked by hand at High, goes through Review and
    the same cleaner checks as any pick (as Largest's picks do, plan 052), and has Ignore and Show in Finder.
  - **Needs a step from you**: held back because Fresher cannot be sure or cannot act (an app is open, a list could not
    be read, installed elsewhere, not the user's, an incomplete scan, a download running). Never tickable (rules: a
    rule that cannot tell what a path is does not claim it); each row says what to do ("Quit {app} and scan again"),
    with Show in Finder and Ignore.
- Each left-out reason is marked in the core as time-only or not, so the UI never decides it.

Open questions:

- Does a tick on a time-held item ignore the days threshold for that item only, or should the screen offer to change
  the setting?
