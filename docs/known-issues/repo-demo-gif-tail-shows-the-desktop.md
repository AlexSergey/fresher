# The demo recording's last frames show the desktop

**Status:** open until a recording confirms the fix of 2026-12-13 · **Updated:** 2026-12-13

## Symptom

`npm run demo:record -- cleanup` of 2026-11-30 wrote `assets/demo/cleanup.gif` whose last 2 to 6 frames (of 182) show
what is behind the app's window once it closes: an editor with the repository's tree, the path of the checkout and the
names of folders under `NO_COMMIT/`. The same happened to earlier GIFs (`f28fbd5d`) and to both recordings of
2026-12-13.

## Cause

The cut was counted from the moment `ffmpeg` was started, but its first frame comes about 0.8 s later (measured on
the capture of 2026-12-13), so every cut landed that much too late, after the window had closed. The script also kept
0.2 s past the result on purpose.

## What was tried

- The GIFs of 2026-11-30 and 2026-12-13 were cut by hand, with every frame looked at before the commit: `magick
  cleanup.gif -coalesce -delete <first>--1 -layers OptimizeTransparency`.
- Cutting 0.7 s before the result, still counted from the start: one frame of the desktop was left.

## The fix to confirm

The cut is counted back from the capture's end, whose length `ffprobe` tells, and lands 0.7 s before the result
(`keepSeconds` in `scripts/demo-record.ts`). It is unit tested; no recording has been made with it yet. When the next
one ends on the app's window, this issue is fixed. Until then: look at the last frames of every recorded GIF before it
is committed ([`release.md`](../release.md), "Cutting a release", step 6).
