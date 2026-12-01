# 058/02/02 — The disk card's line

**Status:** ✔️ done · **Version:** 0.3.0 · **Date:** 2026-12-01 · **Modules:** app/ui

`otherAccountsNote(volume)` (`app/ui/src/product/disk-card/other-accounts-note.ts`) builds the line's `Text` from the
remainder's reason and size; `DiskCard` shows it under the legend after the disk-changed note (design 6); the test
dictionary (`app/ui/src/test/storage-map.ts`) and a story `other-accounts` with its gallery baseline. Tests first,
negative first: no line without the reason, none on a failed scan; one account in the singular, two in the plural
with their names and the size. Checks: `npx vitest run` of the changed tests, `npm run lint:ts`, the gallery's
baseline of the story.
