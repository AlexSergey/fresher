# The demo recording's last frames show the desktop

**Status:** open · **Updated:** 2026-11-30

## Symptom

`npm run demo:record -- cleanup` of 2026-11-30 wrote `assets/demo/cleanup.gif` whose last 2 to 6 frames (of 182) show
what is behind the app's window once it closes: an editor with the repository's tree, the path of the checkout and the
names of folders under `NO_COMMIT/`. The same happened to earlier GIFs (`f28fbd5d`).

## Cause

Not found yet. The crop ends at the moment `demo-result.json` says the result is seen, but the capture keeps frames
past the window's close; the trim of the tail (`08b73c88`) does not cover all of them.

## What was tried

The GIF of 2026-11-30 was cut by hand: `magick cleanup.gif -coalesce -delete 176--1 -layers OptimizeTransparency`
(176 frames left), and every frame was looked at before the commit.

## Options left

- Stop the capture before the app's window closes (keep the app open until `ffmpeg` has ended).
- Cut a fixed margin (half a second) before the result's moment, and fail the recording when a frame past the window's
  last frame differs from it.
- Until then: look at the last frames of every recorded GIF before it is committed.
