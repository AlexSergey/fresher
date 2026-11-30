# 049/01 — The cask script

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-30 · **Modules:** scripts

## Files

- `scripts/homebrew-cask.ts` — `caskText(version, sha256)` (the whole cask), `imageChecksum(sums, version)` (the
  image's line of `SHA256SUMS`), and the command `node scripts/homebrew-cask.ts <version> <SHA256SUMS>`, which prints
  the cask or fails with what is wrong.
- `scripts/homebrew-cask.test.ts` — negative cases first (a bad version, a bad checksum, no line or two lines for the
  image), then the whole cask text pinned.

## Done when

`node --test scripts/homebrew-cask.test.ts`, `npm run lint:ts` and `npm run lint:code` pass.
