# Suggestions

What only a person can see of the Suggestions screen (plan 061): its five sections on a real scan and in a sandbox,
Docker's Check again with the runtime running and stopped, a held-back item ticked, moved to the Trash and put back,
and a Mac without Full Disk Access. The autotests hold the core, the screen and the flows with a mocked core; these
cases run them with the system's Trash, the real process table and the real window.

## Setup

From the repository's root, the development build in sandbox mode, for SU-01 to SU-03:

```sh
rm -rf sandbox/suggestions && npm run dev:sandbox -- suggestions    # SU-01, SU-02, SU-03
```

SU-04 needs Docker Desktop or OrbStack installed. SU-05 and SU-06 need the developer's Mac (`npm run dev`, or a release
build for SU-06 with Full Disk Access turned off in System Settings → Privacy & Security). Quit the window before
starting the next one. The sandbox's `EXPECTED.md` is its checklist, negatives first.

## Cases

### SU-01 The sections in a sandbox

`suggestions`. Before any press, open **Suggestions**: "Not scanned yet" and nothing else; nothing was read. Scan, then
open it. A summary card shows a ring by section, "N things Fresher found but does not tick" and "<size> yours to
decide" in the centre, and the sidebar's count is the same N. Under "What you can do" come, in this order, "Needs a
step from you" (an open app to quit, with the size it frees), "Your tools" (the Docker card), "Held back for now",
"Only you can remove" and "Your data and the system" (swap in use, a waiting macOS update). Nothing in any section but
"Held back for now" has a checkbox. Walk `EXPECTED.md`. Clean up shows none of these lines: only a tile "N suggestions"
with **Open Suggestions**, and "can be freed" does not count them.

### SU-02 A held-back item to the Trash and back

`suggestions`, from SU-01. Tick one row of "Held back for now" (a download or a log changed lately): the selection bar
says it is to check in Review. Review opens with that one item ticked, at High, and the confirmation names High and asks
for its tick. Confirm to the Trash: the item is in the sandbox's `home/.Trash`; the row leaves Suggestions after the
scan that follows. Then History, **Put back**: the item is in its place again, byte for byte. Variant: write to the item
(append a line to it) after the scan and before confirming: it is left alone and reported as changed.

### SU-03 What cannot be ticked

`suggestions`. Try the keyboard and the pointer on a step, a tool card, an "Only you can remove" row and a holder:
none can be selected or brought to Review, and the pointer shows no checkbox on them. A step with Show in Finder
reveals the real folder in Finder. After a scan that follows quitting the open app, its step is gone.

### SU-04 Docker's Check again, running and stopped

With the runtime running, scan, open Suggestions, "Your tools": the card shows its figures and **Check again**. In a
terminal run one of the card's commands yourself (a build-cache prune), then press **Check again**: the figures dim,
"Asking <runtime>…" shows, and the new figures replace them, smaller by what the command freed. Nothing else on the
screen changes, and no runtime is asked until the press. Quit the runtime, press **Check again**: the card says the
runtime is not running, so Fresher cannot see what is inside (never an empty or zero card), and Fresher starts no
runtime.

### SU-05 A real scan

A real home, `npm run dev`, a dry run (nothing is confirmed). Scan. Compare each section with the Mac: the swap the
Activity Monitor shows, the update System Settings says is waiting, the size of the Photos library in Finder (Get Info),
of `~/Library/Mail` and `~/Library/Messages/Attachments` when each is 1 GiB or more, and the apps the steps ask to quit.
Photos, Mail and Messages say where to free the space in their own app and have no checkbox. Several Photos libraries
are one line. A download or a log changed in the last days is under "Held back for now", never in a Clean up tile.

### SU-06 A Mac without Full Disk Access

A release build with Full Disk Access off for Fresher. Scan: Clean up says "Some folders were not scanned. Suggestions
says how to open them." with **Open Suggestions**; Suggestions shows "Turn on Full Disk Access" under "Needs a step
from you", and no Photos, Mail or Messages line (a place not read in full is not described). Turn it on, quit and
reopen Fresher, scan: the step is gone and the holders that are 1 GiB or more show.
