# Simpler words and screens

**Since:** 2026-12-12

## Problem

The app does the right thing, but it is hard to read. Two sources, the same day:

- **The user, after walking 0.4.0:** Suggestions works, but looks very complicated and may put people off. The labels
  of the danger levels are confusing too.
- **A reader of the article about Fresher:**
  - "Usually safe" reads as "safe, with exceptions": may it delete a file I need one time in ten?
  - "Look before removing": I can look at a file an IDE uses, but how do I know whether it is safe to remove?
  - Moved to the Trash, the space is not freed: now the Trash is big.
  - Apps fill their caches again, so the disk fills again. Why does each app pile data up and not remove it? Some have
    a setting for it, such as Docker's automatic clean-up.
  - Of the four levels they would use only "Safe to remove", and that after a backup.

What the levels mean to the user: "Usually safe" is what you can get back (a project's `node_modules` is installed
again); "Look before removing" is for more advanced users, who recognize a forgotten pile of logs or a second copy of
an app in `~/Applications`. Neither label says so.

## Direction

**The words**

- Name a level by what happens after the removal, not by how likely harm is. Today's Low already explains itself under
  the heading ("You may need to download them again"), but the heading is what people read. To try, as the agent's
  proposals: "Comes back by itself", "You can get it back", "Check first", "May be your only copy".
- "Look before removing" says what to look at and how to decide, per category: what the files are, who made them, what
  is lost. The evidence for one item is [Why it is safe to remove](./why-it-is-safe.md), the way back is
  [How to get it back](./how-to-get-it-back.md).
- Say plainly, before and after a cleanup, that the space is free only once the Trash is emptied, and why the Trash
  comes first.

**Suggestions**

- Less at once: five sections, a ring, steps, tool cards and rows with checkboxes compete on one screen. Start from
  the one or two things worth doing, with the rest folded or a click away.
- Keep apart what asks for an action and what only informs (swap, what is held back for now).
- Both are built by plan [064](../plans/064-lighter-suggestions/readme.md) (2026-12-14, walked by the user on
  2026-12-24): a tab per section, the five largest lines, the small ones only counted, and a setting for the smallest line
  shown. The words and "Why it fills again" stay ideas.

- The user after the walk of 0.5.0 (2026-12-24, translated): "Suggestions got better, it is divided and there is no chaos.
  Later I would work on the UI and UX some more." Seen that day: in a narrow window the disk card cuts "Your files and
  apps" short when the size beside it has a plus.

**Why it fills again**

- What grew since the last scan is [Storage history](./storage-history.md), what came back after a cleanup is
  [Cleanup Guardian](./cleanup-guardian.md): both only from scans the user starts, no background process.
- Why it grew is open. A first step is a checked table per app: what it keeps, and its own setting that limits it
  (Docker's clean-up of the build cache), shown as a step on [Suggestions](./suggestions.md).

Open questions:

- Are four levels one too many for most people? Would a simple view show only the first two, with the others behind
  "Show more"?
- Do new labels keep the meaning of the levels in [`categories/README.md`](../categories/README.md), or do the levels
  change too?
- How to test it: show mockups of both to a few people who have never seen Fresher and ask what each label means,
  before any code.
