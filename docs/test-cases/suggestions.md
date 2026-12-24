# Suggestions

What only a person can see of the Suggestions screen (plans 061 and 064): its five sections, each on a tab, on a real scan and in a sandbox,
Docker's Check again with the runtime running and stopped, a held-back item ticked, moved to the Trash and put back,
and a Mac without Full Disk Access. The autotests hold the core, the screen and the flows with a mocked core; these
cases run them with the system's Trash, the real process table and the real window.

## Setup

From the repository's root, the development build in sandbox mode, for SU-01 to SU-03 and SU-07:

```sh
rm -rf sandbox/suggestions && npm run dev:sandbox -- suggestions    # SU-01, SU-02, SU-03, SU-07
```

SU-04 needs Docker Desktop or OrbStack installed. SU-05 and SU-06 need the developer's Mac (`npm run dev`, or a release
build for SU-06 with Full Disk Access turned off in System Settings → Privacy & Security). Quit the window before
starting the next one. The sandbox's `EXPECTED.md` is its checklist, negatives first.

**The two switches.** A sandbox starts with every switch of **Settings → Permissions** off, and SU-01, SU-02, SU-03 and
SU-07 expect two of them on: "Let Fresher look in Downloads" and "Let Fresher look at other apps' data". Turn both on
before the first scan; the sandbox allows both, so macOS asks nothing. With them off the scan reads neither place:
"Needs a step" opens with two more steps, one for each, so its count and the total are 2 higher; the running download is not seen at
all, so SU-07 does not prove that it is hidden; and OrbStack's card has no size on the disk. On the real Mac (SU-04 and
SU-05) Full Disk Access, or the same two switches, does the same: without either, a download is not listed and the
tool's card may lack its size on the disk. SU-06 needs neither: each switch left off is one more step there.

## Cases

### SU-01 The sections in a sandbox

`suggestions`. Before any press, open **Suggestions**: "Not scanned yet" and nothing else; nothing was read. Turn on the
two switches (Setup), scan, then open it. A summary card shows a ring by section, "N things Fresher found but does not tick" (N counts the lines worth a look) and "<size> yours to decide" in the centre,
and the sidebar's count is the same N, 13 here. Under it, a legend with a row per section (the tabs' short names and sizes);
pressing a row opens that section's tab. Under "What you can do" come the tabs, in this order, each with the number of
its lines worth a look: "Needs a step", "Your tools", "Held back", "Only you" and "Your data"; the first is open. Walk
each tab: "Needs a step from you" (an open app to quit, with the size it frees), "Your tools" (the Docker card),
"Held back for now", "Only you can remove" and "Your data and the system" (swap in use, a waiting macOS update). The
arrow keys, Home and End move between the tabs. Nothing in any section but "Held back for now" has a checkbox. Walk
`EXPECTED.md`. Clean up shows none of these lines: only a tile "N suggestions" with **Open Suggestions**, and "can be
freed" does not count them. Last, open "Held back" and press **Scan again**: the count, the summary and the tabs go at
once, "Nothing else to do" never shows, and when the lines are back "Held back" is the open tab again.

### SU-02 A held-back item to the Trash and back

`suggestions`, from SU-01. Open the "Held back" tab and tick one row in view: here they are temporary files changed
yesterday, such as `suggestions-yesterday.tmp`. The selection bar
says it is to check in Review. Review opens with that one item ticked, at High, and the confirmation names High and asks
for its tick. Confirm to the Trash: the item is in the sandbox's `home/.Trash`; the row leaves Suggestions after the
scan that follows. Then History, **Put back**: the item is in its place again, byte for byte. Variant: write to the item
(append a line to it) after the scan and before confirming: it is left alone and reported as changed.

### SU-03 What cannot be ticked

`suggestions`. Try the keyboard and the pointer on a step, a tool card, an "Only you can remove" row and a holder:
none can be selected or brought to Review, and the pointer shows no checkbox on them. No step, tool or holder has Show
in Finder. A row of "Held back" has it, and it reveals the real file in Finder. Under "Only you" an item has it only when
it is a finding that needs an administrator or is locked; the two logs of this sandbox are left-out items, so they have
none. The sandbox's open apps are only stated, so they cannot be quit: on a real scan (SU-05), quit the app a step names
and scan again, and its step is gone.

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

### SU-07 The small lines, the fold and the threshold

`suggestions` (the sandbox sets the threshold to 10 MB). Start in **Settings → Permissions**: the two switches, "Let
Fresher look in Downloads" and "Let Fresher look at other apps' data", must be on, then scan. Without the first the scan
does not read Downloads, and the next check would pass for the wrong reason; without either, "Needs a step" has more lines
than said here.

1. The download running in Chrome takes nothing on the disk yet: it shows nowhere, and is in no count.
2. "Held back · 6": the five largest temporary files are in view, the largest first, and under them one row "Show 1 more ·
   12.6 MB" (the sixth). Press it: the sixth shows under it and the row reads "Show less"; press again, it folds. The two
   small temporary files and the small log are not listed; the last line says "3 smaller than 10 MB are not listed." The
   High badges stand in one column.
3. Unfold, tick `suggestions-large-6.tmp` and fold: it stays in view after the five others, which are the same, and the
   "Show more" row is gone. Leave it ticked.
4. "Needs a step · 1": the step to quit Courier is in view, and the one to quit Telegraph is not: "1 smaller than 10 MB is
   not listed." "Only you", "Your tools" and "Your data" have no such line.
5. Press **Change in Settings** there: Settings opens on the page Scan with "Smallest suggestion to show" focused. Pick
   500 MB. With no new scan the sidebar's count and the summary's title go from 13 to 6, and the tabs "Needs a step" and
   "Held back" lose their counts. "Needs a step" says "Nothing here takes 500 MB or more. 2 smaller than 500 MB are not
   listed." "Held back" still lists the ticked file, with "8 smaller than 500 MB are not listed."; untick it, and it goes
   too. The other tabs do not change. Put it back to 10 MB.
6. The same on a real scan (SU-05): with the default 100 MB, is the screen light, and is nothing you would
   want to see left out? The default is a guess until this is judged.
