# 045 — Uninstall everything, and two copies of one app

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-11-27 · **Modules:** core, macos,
system, cleaner, scanner, engine, testing, sandbox, e2e, app/tauri, app/ui, docs

Asked by the user on 2026-11-26 after finding two copies of one app on the Apps screen; written as a one-file draft
that day with the recommended decisions taken; turned into plans and steps on 2026-11-27 from a read-only research of
the causes (`feat/043-build-flags`) and the user's delegation of the decisions. The design, with its open questions
and agent's calls: [`00-design.md`](./00-design.md). Builds on plan [036](../036-uninstall/readme.md) and needs
[043](../043-build-flags/readme.md) (High offered again). Branch `feat/045-uninstall-everything`, squash-merged into
`main` once, when plan 04 is done.

## Intent

The user's task (translated, 2026-11-26): "can we add an Uninstall button to our Apps that really removes everything?
As a separate plan, with the fix of the same size shown twice." Two rows of one app (one bundle id): 26.3 in
`/Applications` and an older 26.2 in `~/Applications`, both "takes 1.4 GB" (the shared data counted on each), and the
newer copy said "Removing this app needs an administrator" although its bundle is the user's and `/Applications` is
writable by the `admin` group the user is in.

## Goals

1. **Uninstall in sight**: an offered app's row has an **Uninstall…** button; the choice (keep the settings, or
   everything with its High mark and its list of files) is made in the confirmation.
2. **"Everything" really is everything Fresher can prove**: the bundle and every part proved by the app's id or its
   bundle path, small files among them, one item moved to the Trash and put back together; what cannot be proved
   stays out, deferred.
3. **Two copies, counted once**: the copy macOS opens carries the shared data; the other row shows only its own and
   says "An older copy of {app} {version}. Its settings are shared and stay.", offering only "Remove this copy".
4. **The right reason**: a user-owned bundle in `/Applications` is offered and its rehearsal agrees; a part that
   cannot go is named.

## Plans

| #   | Plan                                                                   | Status   | Depends on | What                                                                                                   |
| --- | ---------------------------------------------------------------------- | -------- | ---------- | ------------------------------------------------------------------------------------------------------ |
| 01  | [The causes, reproduced](./01-findings/readme.md)                      | ✔️ done     | —          | the findings in the design; one red test per cause, ignored until its fix                              |
| 02  | [The core and the engine](./02-core-and-engine/readme.md)              | ✔️ done     | 01         | the shared access rule, the groups in the cleaner, the part named, the carrier, twins, small files, places, sandbox |
| 03  | [The Apps screen and the confirmation](./03-ui/readme.md)              | ✔️ done     | 02         | the mockup, the uninstall dialog, the row's button, the older copy; e2e, axe, visual                    |
| 04  | [Docs, test cases and the walk](./04-docs-and-walk/readme.md)          | ✔️ done     | 03         | architecture, categories, restrictions, deferred; EV-01 to EV-06; the walk with the two copies         |

### Order

```
01/01 ─ 02/01 ─ 02/02 ─ 02/03 ─ 02/04 ─ 02/05 ─ 02/06 ─ 02/07 ─ 02/08 ─ 02/09 ─ 03/01 ─ 03/02 ─ 03/03 ─ 03/04 ─ 04/01 ─ 04/02
```

Every step is one commit and leaves the workspace green (`cargo nextest`, clippy, fmt, `npm run lint:ts`, the unit
tests and the e2e specs it touches): 01/01's tests are committed `#[ignore = "red until 045/02/NN"]`, run red by hand
with `--run-ignored only`, and each fixing step removes its `ignore`. The steps run one at a time: 02/03 to 03/04
share the bindings, and `Cargo.lock`, `package-lock.json` and `bindings.generated.ts` are never merged by hand. 03/02
builds from 03/01's mockup, approved by the user on 2026-11-27. 02/07 measures the scan before and after.

## Conclusions

**Done on 2026-11-30, after the user's walk** (2026-11-27 to 2026-11-30, the sandbox, a development run on the real
home and a local release build with the two real copies). The user's word (translated): "everything works well, let's
release".

**What was built** (squash-merged as `2ea5c7db`): an offered app's row has **Uninstall…**, and the choice, keep the
settings or everything with its High mark and its list of files, is made in the dialog; "everything" takes the bundle
and every part proved by the app's id or bundle path, small Library files and launch agents among them, as one item
moved to the Trash and put back together; of two copies of one app, the copy macOS opens carries the shared data and
the other row counts only its own bundle and offers "Remove this copy"; a user-owned bundle in `/Applications` is
offered (the user's groups read once, the parent's `sunlnk` no longer a lock), and a part that cannot go is named. The
changes from the design and the calls are in the conclusions of plans [02](./02-core-and-engine/readme.md) and
[03](./03-ui/readme.md).

**The scan's budget** (02/07): a full scan of `LARGE` 23.80 s before and 23.16 s after, within noise; the peak memory
swings with the load on a busy machine, above the 200 MB bar before and after; the quiet-machine run stays plan 004's.

**What the walk changed**:

- The copies of an app stay together on the Apps list, the copy macOS opens first, saying how many copies are listed
  ("2 copies"); another copy is set in under it and marked "Maybe an old version" or "Another copy" (`40d94769`,
  `78d616e7`).
- An "Added {date}" line on the app's row was tried and taken back: Spotlight's added date is rewritten by a system
  update (`8324d839`, reverted by `6a4fd1a5`; [postmortem](../../postmortem/app-added-date.md)).

**Left**: the [known issue](../../known-issues/app-older-copy-counts-a-part-kept-for-another-reason.md) of a part kept
for another reason counted on the older copy's row; the rest of the uninstall stays
[deferred](../../deferred/uninstall-system-files.md) (system-wide files, names, `<id>.<more>` variants, the per-user
cache folder, `ProgramArguments` agents).
