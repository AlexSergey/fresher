# Why it is safe to remove

**Since:** 2026-12-10

## Problem

A developer about to remove a project's `node_modules` or a tool's cache still asks "is this one really safe?". The
category's text answers for the category; it does not show the evidence for this item, and without evidence many keep
everything.

## Direction

- A small evidence card on a finding, built only from facts the module already read, each a short line with a tick:
  - "the project has a lockfile" (`package-lock.json`, `yarn.lock`, `pnpm-lock.yaml`, `Cargo.lock`): the same packages
    come back;
  - "the project has not changed for 14 months" (the date the stale-projects module already uses);
  - "no app that uses it is open";
  - "make it again with `npm install`" (the command of [How to get it back](./how-to-get-it-back.md));
  - "goes to the Trash; Put back works until you empty it".
- A missing fact is shown as missing, never guessed: no lockfile means "the versions may differ when installed again".
- The card is the user-facing half of the deferred [Why an item matched](../deferred/match-explanations.md): one
  typed explanation per finding, in memory only, drawn by the UI.

Open questions:

- Does a missing lockfile lower the item to a higher danger level, or only add a line?
- Uncommitted work in the project: the modules never run git; is reading `.git` enough to say "nothing uncommitted",
  or is that line left out?
