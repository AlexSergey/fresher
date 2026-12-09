# Suggestions

**Since:** 2026-12-03 · **For:** 0.4.0 (the user, 2026-12-04; was 0.5.0)

**Plan:** taken by [061](../plans/061-suggestions/readme.md) (built on `feat/061-suggestions`), one sidebar entry with
Yours to decide as its sections (the user, 2026-12-09). Not yet taken: an unused app feature's machine image (deferred).

## Problem

Some big holders are not Fresher's to remove, yet the user would remove them if told what they are and how. A tester's
Mac had 11 GB in the Claude desktop app's virtual machine image, which the app uses only for its local agent mode and
code sandbox; the tester had not used that mode for a long time and did not know the image was there. Docker's cards
already work this way (figures and the commands to copy, Fresher runs nothing), but such advice is scattered: Docker on
Scan, the big data holders and the system's holders planned in [Yours to decide](./yours-to-decide.md), nothing for an
app feature left unused.

## Direction

- One block, **Suggestions**, gathers every piece of advice Fresher gives but does not act on: each line names the
  holder, its size, why it is suggested, and the exact steps to free it, in the holder's own app or with a command to
  copy. Nothing in it is tickable and Fresher removes none of it.
- A suggestion can rest on use, read without starting anything: "You have not used the Claude app's local agent mode
  since {date}: its machine image takes 11 GB. Quit the app, then move `vm_bundles/claudevm.bundle` to the Trash; the
  app downloads it again the next time the mode starts." The date comes from the newest file of the mode's own
  sessions folder.
- What it gathers: Docker's cards (plan [032](../plans/032-docker/readme.md)), the holders of the user's own data with
  the place to clean them (Photos, Mail, Messages), the system's holders (a pending macOS update, swap), and unused app
  features with a big download (the assistant's machine image, deferred
  [The AI assistant's virtual machine image](../deferred/ai-assistant-vm-image.md)).
- Each suggestion is a row of its module's table: the holder, its place, the use it rests on and the steps; a holder
  whose steps are not known is not suggested.
- Its own entry in the sidebar, **Suggestions**, next to [Yours to decide](./yours-to-decide.md) (the user,
  2026-12-03).
- For 0.5.0 (the user, 2026-12-03): gather as many suggestions as can be checked, and merge what overlaps. The two
  sections of [Yours to decide](./yours-to-decide.md) that already advise without acting ("Described, not cleaned",
  Docker's cards, and "Measured, not for Fresher to remove", the big holders) move into Suggestions then, so no
  advice is in two places.

- What a module recognized but cannot offer goes here as information, never into a cleanup list (the user,
  2026-12-05): an item that cannot be removed has no place among the ones that can. First case: plan 053 showed an AI
  assistant's sessions it is working on now as "left out" lines under the card of old sessions, the card was tickable
  as a whole, and the lines read as if they would go too; since 2026-12-05 such sessions are not shown at all, and
  every other left-out line is under "Found, but left out" on Scan, never in a card or its details. Later,
  Suggestions may say "Claude Code is working in 2 projects; their sessions (12 MB) are kept", with nothing to tick,
  and take over the left-out lines by kind: an open app ("quit Xcode to free 4.3 GB") as advice, recent and not-yours
  as information, could-not-tell as a diagnostic.

Candidates to collect, each to be checked on a real install before it becomes a row:

- An app feature left unused with a big download: the assistant's machine image (above).
- The holders of the user's own data and the place to clean them: Photos ("Optimise Mac Storage"), Mail's
  attachments, Messages' "Keep messages", a messenger's media cache setting.
- The system's holders: a pending macOS update, swap in use, iCloud Drive's "Optimise Mac Storage".
- Tools with their own clean-up command to copy: Docker's prune commands, a package manager's own clean-up.
- Games and big apps not opened for a long time ([Unplayed games](./unplayed-games.md)).

Open questions:

- When the image is Fresher's to offer instead (a category of its own, the deferred item), does the suggestion step
  aside?
- Does [Yours to decide](./yours-to-decide.md) move into Suggestions whole (the user, 2026-12-03: maybe), one
  sidebar entry for everything Fresher does not tick, with its sections, instead of two?
