# The disk over time, two scans compared and what keeps growing

What only a person can see of History (plan 010, parts 02 and 03): the chart of the used space, the dots, the lines and
the dashed line, the tiles of the categories, two scans compared, what keeps growing and what came back after a
cleanup, and whether all of it is true on a real home. The
autotests hold the timeline, the comparison and the screens with a mocked core, and the end-to-end tests hold them with
the real scanner and a real points file; these cases run them in the real window.

## Setup

From the repository's root, the development build in sandbox mode, for HI-01 to HI-04, HI-06 and HI-07:

```sh
rm -rf sandbox/history && npm run dev:sandbox -- history
```

The sandbox already has four earlier scans in its history. `EXPECTED.md` names their dates, the scan that was not read
in full, the mark of macOS 15.4 and the folders each case must tell about. It needs no switch of **Settings →
Permissions**: leave them as they are. HI-05 and HI-08 run on the real home with `npm run dev`, where every cleanup is a dry run.

Run HI-01 to HI-04 in this order, in one window. HI-06 starts a fresh sandbox and window (HI-03's cleanup removes what
came back), and HI-07 follows it in that window. The sandbox's cleanup journal is written only when the sandbox is new,
so start each walk with the `rm -rf` above.

## Cases

### HI-01 The disk over time in a sandbox

Open **History** before scanning. It opens on **Disk over time**: the card "Your disk over time" holds four dots, a
dashed line between the first two (sixteen days apart), then a solid line through the rest. The mark "macOS 15.4" is
where the system changed, and the legend says Used space, macOS updated and No scan for more than two weeks. Scan. Open
History again: five dots, and under the card the tile of **App caches**, which says how much more it takes since the
oldest scan. No dot is hollow: the scan that was not read in full still read the used space and App caches in full; only
its choice under Compare two scans says "not read in full". Make the window as narrow as it goes: no size or date is
cut.

### HI-02 Two scans compared

Under **Compare two scans**, the default pair is the newest scan (**To**) and the scan Clean up counts "since" (**From**).
Choose the oldest scan as **From**: **Recordings** grew, **Archive** shrank, **App caches** grew. **Drafts** and
**Interviews** are not there. Under the lists a line says "You cleaned 2 GB with Fresher between these scans": the
sandbox's journal holds a cleanup of that size from 20 days ago. A note says that macOS was updated in between. Choose the scan that was not read in full
as **To**: a note says that at least one of the two scans could not read everything. **From** offers only scans earlier than
**To**, and **To** only scans later than **From**.

Under the lists a line says that some places are not listed, so the lines may not add up to the used space.

### HI-03 The cleanups tab

On **Clean up**, clean **App caches** first, so History has a cleanup besides the one the sandbox already has (the
older one is of 20 days ago, 2 GB, and cannot be put back). On History switch to **Cleanups**: it lists two. Open the
cleanup you made, and go back with the link: the **Cleanups** tab is shown, not Disk over time. Click a tab, then switch
tabs with the left and right arrow keys: the focus stays on the tabs.

### HI-04 Ignore and restore

Ignore the folder **Archive**: on **Largest**, the **Browse** tab, **Ignore this item** from its ⚙ menu. Open
**History**: Archive is not in the comparison. Restore it in **Settings → Ignored**, and open History again: it is back.

### HI-05 A real Mac

A real home with scans of 0.4.0 and 0.5.0 in its history (the development build has a data folder of its own, so its
own history must hold such scans). Open **History**.

1. Judge each dot and each line: is the used space at that date what you remember, and does a solid line join only scans
   that you would compare? A line that is not true is a defect.
2. The comparison of a week ago: does it say what you remember doing, and what you cleaned in between?
3. Is 14 days the right gap for a dashed line, and are 12 tiles enough?
4. A scan of 0.4.0 gives the used space and the folders only: does the note say so?
5. Note the time to open History and to choose another pair: you must not see a wait.

### HI-06 What keeps growing, in a sandbox

Start the sandbox anew in a new window (`rm -rf sandbox/history && npm run dev:sandbox -- history`). Open **History**
before scanning:
there is no section "Look at what keeps growing", and no empty box where it would be. Scan, and open History again.
Between the disk card and **Categories over time** there is the section, with the line "Fresher found these in your
scans. It only tells you: nothing is removed." and two tiles, the folder first.

1. **Renders**: "Folder in your home", "Grew at each of your last 4 scans", "156.3 MB more since" the date of the scan
   24 days before today, "About 6.5 MB a day".
2. **App caches**: "Growing again after a cleanup", "You cleaned 2 GB of it on" the date 20 days before today,
   "103.9 MB more since" the date of the scan 12 days before today, "About 8.7 MB a day".

**Recordings**, **Drafts**, **Interviews** and **Archive** are not there. Nothing in the section is a button: a click
does nothing. Make the window 900 pixels wide, then as narrow as it goes: no number is cut, the pattern wraps under its
icon.

### HI-07 Ignore and restore a finding

Ignore the folder **Renders**: on **Largest**, the **Browse** tab, **Ignore this item** from its ⚙ menu (the Folders
tab lists only large folders left alone, and Renders is neither). Open **History**: the section has no Renders
tile. Ignore the category **App caches** on **Clean up**: its tile is gone too, and with no tile the section is gone.
Restore both in **Settings → Ignored**, and open History again: both tiles are back, with the same numbers.

### HI-08 A real Mac, the findings

A real home with at least three scans of 0.5.0, a few days apart. Open **History**.

1. Is each finding true of what you know of your Mac? An app, a folder or a category that you know did not grow is a
   defect.
2. A category you cleaned with Fresher and that takes room again: is it told as growing again, from the first scan after
   the cleanup, with what you cleaned and when?
3. Are 3 scans, 3 days and 100 MB the right thresholds, and are 6 findings enough?
4. Note the time to open History: you must not see a wait.
