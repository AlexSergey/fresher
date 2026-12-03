# 055/01/01 — The read of the Mac

**Status:** ✔️ done · **Version:** 0.3.0 · **Date:** 2026-12-03 · **Modules:** docs

For every candidate of the draft's table: `ls -la` and `du -sh` of its documented default places, `which` of its
command, and for a found place a listing one or two levels down (names, sizes, times; no file opened, nothing changed,
no tool's command run, no container's content listed). For an app: `/Applications` and `~/Applications`, its id from
`Info.plist` when installed, otherwise from the names its install left in `Caches`, `Preferences` and
`Saved Application State`.

Result: the tables of [`../00-design.md`](../00-design.md), "What was found on a real Mac". Checks: none (no code).
