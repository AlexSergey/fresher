# 010/01/09 — The docs and the test cases

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-14 · **Modules:** docs

Design: [`../00-design.md`](../00-design.md). Read the code as built, not the design, where they differ, and say so in
the conclusions. English only, plain words ([`../../../writing.md`](../../../writing.md)), lines of about 120.

## What

- `docs/architecture/README.md`:
  - "Data", "Scan points": the new fields, that the file's version stays 1 and why, `ScanPoints::past` and when it is
    read; "at a scan's end" with the new order (point, history, comparison, journal, `ScanFinished`, append).
  - a section "### Growth" after "### Suggestions": the reference, what is compared, `by_status`, the cleaned
    sums, what a cleanup, a put back and an ignore do to a result on screen, `Overview.growth` and `AppSummary.grew`.
  - "UI": the card, the tile's line, the row's line, the action that marks the overview stale after a put back.
  - "The cleanup journal": `since`.
- `docs/restrictions/privacy.md`: read the rule of `points.jsonl` as a whole and make it one clear rule with steps 01
  and 03's additions; the history is read only at the end of a scan the user pressed.
- `docs/goal.md`, section 5: one sentence: the app shows what grew since an earlier scan on Clean up and Apps, and says
  nothing where it cannot tell.
- `docs/changelog.md`, Unreleased, a part "### What grew" for the people who use the app: the card, the tiles, Apps,
  what was cleaned, that it needs an earlier scan made the day before or longer ago, that categories speak from the
  second such scan, and that Fresher says nothing where the two scans cannot be compared.
- `docs/test-cases/growth.md`, with its row in `docs/test-cases/README.md` and its cases in the results table (`—` for the
  past releases):
  - **GR-01 What grew in a sandbox**: `rm -rf sandbox/growth && npm run dev:sandbox -- growth`; before the scan nothing
    is said; scan; the card with Recorder and Recordings, the macOS line, the tile of App caches, the Apps row;
    `Interviews` and `Archive` are not there.
  - **GR-02 A cleanup on the same screen**: clean Recorder's cache to the Trash; its growth leaves the card and the tile,
    "You cleaned" appears; put it back in History; the line goes.
  - **GR-03 A second scan at once**: scan again; "since" is the same date and nothing new is said.
  - **GR-04 Ignore and restore**: ignore Recordings' file on Largest; its row leaves the card. Scan again, restore the file in
    Settings, Scan again: the row does not come back, its history starts again.
  - **GR-05 A real Mac**: a scan on a home with points of 0.4.0: folders only; judge whether each line is
    true, and the 100 MB; note the time of the scan's end. Again a day later: apps and categories speak too.
- `docs/ideas/storage-history.md`, `storage-leak-detector.md`, `cleanup-guardian.md`: what is built, what is still the
  idea.
- `docs/plans/010-history/`: the statuses, `01-growth/readme.md`'s conclusions (built, measured: the point's size and
  build time, the history's reading time; found; left for the walk), the walk in `readme.md`.

## Checks

`npx prettier --check` on the touched files, `npm run check:readme`, `npm run check:typos`, `npm run check:texts`; every link
resolves; no product is named as an inspiration.

Commit: `docs(docs): what grew since the last scan`
