# What an installation added

**Since:** 2026-12-13

## Problem

An installer puts files in many places, and nobody tells the user which. Later the app is removed and the rest stays.

## Direction

- The user presses Start, installs the app, presses Stop; Fresher lists the files and folders that appeared meanwhile in
  the known places of app data, with their sizes.
- Two read-only looks at those places and their difference; nothing runs in between and nothing starts on its own
  ([`../rules.md`](../rules.md)).
- It says honestly what it knows: "this appeared while you were installing", not "this app wrote it". macOS does not
  record which program made a file, and other apps write at the same time.
- The saved list could make a later uninstall more exact, as a hint that is checked, never as a reason to remove.

Open questions:

- Does it need the app open between Start and Stop, or is the first look kept on disk?
- Is it worth its own screen, or is it a use of [Storage History](./storage-history.md) (compare any two states)?
