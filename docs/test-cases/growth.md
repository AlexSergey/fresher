# What grew since an earlier scan

What only a person can see of the growth (plan 010): the card on Clean up, the line on a tile and on an Apps row, what a
cleanup, a put back and an ignore do to them on the same screen, and whether the lines are true on a real home. The
autotests hold the comparison, the sandbox's growth and the screens with a mocked core; these cases run them in the real
window, with a real history.

## Setup

From the repository's root, the development build in sandbox mode, for GR-01 to GR-04:

```sh
rm -rf sandbox/growth && npm run dev:sandbox -- growth
```

The sandbox takes about 315 MB, since growth under 100 MB is not told. Its history already holds one scan, made eight
days before the sandbox on macOS 15.3; the sandbox runs 15.4. `EXPECTED.md` is its checklist and names that day, "the
earlier day" below (it is written in UTC, so near midnight the app may show the day beside it). The sandbox needs no
switch of **Settings → Permissions**: leave them as they are. GR-05 runs on the real home with `npm run dev`, where
every cleanup is a dry run.

Run GR-01 to GR-04 in this order, in one window.

## Cases

### GR-01 What grew in a sandbox

Before any press, look at **Clean up** and **Apps**: nothing says that something grew. Scan. Under the disk card and
above "What you can remove" stands a card, "What grew since <the earlier day>", with two rows: **Recorder** (App data)
and **Recordings** (Folder in your home), each "+103.9 MB" with a bar as long as the other's. Under them: "macOS was
updated to 15.4 in between, so some of it may come from the update." Nothing says "You cleaned". `Interviews` (read in
part by the earlier scan) and `Archive` (it shrank) are nowhere on the card.

The tile **App caches** says "Grew by 103.9 MB since <the earlier day>". **Open Apps** on the card opens Apps, where
Recorder's row says "Its data grew by 103.9 MB since <the earlier day>". Make the window as narrow as it goes: no size
is cut, and the tile's description wraps.

### GR-02 A cleanup on the same screen

From GR-01, with no new scan. Bring App caches to Review, tick Recorder's cache and move it to the Trash. Back on
**Clean up**: Recorder has left the card, Recordings stays, and the card says "You cleaned 104.9 MB with Fresher since
then." The tile App caches is gone, since nothing is left in it to remove. On Apps, Recorder's row no longer says that
its data grew.

Open **History**, that cleanup, and put the item back. On Clean up "You cleaned" is gone. Recorder's growth does not
come back until the next scan.

### GR-03 A second scan at once

After the put back, **Scan again**. The date is still the earlier day, not today, though the sandbox now has a scan of a
few minutes ago. The card, the tile and the Apps row say the same as in GR-01, and nothing new is said to have grown.

### GR-04 Ignore and restore

1. **Largest**, **Files**: choose **Ignore this item** from the ⚙ menu of `session.bin` (in `Recordings`). On Clean up,
   Recordings has left the card at once, with no scan; Recorder stays.
2. **Scan again**: Recordings is not on the card.
3. **Settings → Ignored**, **Items**: **Restore** it. Recordings does not come back to the card.
4. **Scan again**: it still does not come back. A scan was made while it was ignored, so its history starts again.

### GR-05 A real Mac

A real home with scans of 0.4.0 in its history, the newest at least a day old. The development build (`npm run dev`) has
a data folder of its own, so it is its own history that must hold such scans. Fresher must have Full Disk Access in all
of these scans: only with it may it read the data of other apps. Without it no app is ever named, on the card or on an
Apps row; run it once so too, and only folders and tiles may speak.

1. The first scan compares with a scan of 0.4.0, so the card can name **folders only**: no app, and no line on a tile or
   on an Apps row. No card at all is right when no folder grew by 100 MB.
2. Judge each line: did that folder really grow since that day, by about that much? Finder's Get Info helps. A line that
   is not true is a defect, whatever its size.
3. Judge the 100 MB: does the card name things you want to know, or noise?
4. Note the time from the end of the progress to the result: the growth must add no wait you can see.
5. Scan again a day later: apps and categories can speak too. Judge them in the same way. An app that was open in
   one scan and closed in the other must not be said to grow for that reason.
