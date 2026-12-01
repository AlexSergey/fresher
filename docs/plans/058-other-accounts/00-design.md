# 058 — Other accounts on the Mac, named on the map: the design

**Status:** ✔️ done · **Version:** 0.3.0 · **Date:** 2026-12-01 · **Modules:** core, system, engine, testing,
app/tauri, app/ui, sandbox, e2e, docs

## Intent

The tester's report (plan [057](../057-analyzer/readme.md)): 143 of 437 GB unexplained, and the cause was another
account on the same Mac: its home about 140 GB, its `Library` alone 104 GB. Fresher cannot read another account's
home without root and never runs as administrator (plan [006](../006-permissions/readme.md)), so the space was only
part of "Your files and apps", with nothing saying why. The user (2026-12-01, translated): "we definitely need to say
that it is most likely another user's data."

## Goals

1. When the Mac has other accounts, the disk card says so in plain words, with their names: "This Mac has 2 other
   accounts: admin, anna. Their files are most likely a large part of the 140 GB Fresher could not measure."
2. It says what to do: "Log in as each and run Fresher there; System Settings → General → Storage shows the space they
   take."
3. Read without root and without a prompt, never from another account's files; no size per account is ever guessed.
4. The names stay in memory: never in the journal, the scan cache, the data folder, a log or a report.

## Non-goals

- Measuring, scanning or cleaning another account's home: the idea
  [Other users on the Mac](../../ideas/other-users-on-the-mac.md) keeps that; an administrator's scan conflicts with
  plan 006.
- A size per account or a split of the remainder by account: it cannot be read without root.
- The full name an account shows in the login window: reading it needs the directory service (call 7).

## What the code has today

- `fresher-core`, `crates/core/src/storage/map.rs`: `PartKind::Remainder { outside_scan, reasons }` with
  `RemainderReason` (`Unreadable { folders, needs }`, `SnapshotsAndBookkeeping`, `ChangedDuringScan`; `Copy`), each
  reason's key `core.storage.reason.<reason>` (`text_key`); the remainder's name and description keys are
  `core.storage.remainder.outside.*` or `core.storage.remainder.not-measured.*` (`PartKind::key`).
- A text with arguments is a `Text` (`crates/core/src/text.rs`): a key and named `TextArg`s (`Text`, `Count`, `Size`,
  …). A plural text is two keys, `<key>.one` and `<key>.other`; the UI's translator (`app/ui/src/i18n/translate.ts`)
  picks the form by the `count` argument (as `core.left-out.summary`). Where the UI shows a core text built from the
  map's own data (Free's purgeable note, `disk-legend.tsx`), it builds the `Text` from the serialized fields, and the
  core's `texts.rs` tests hold the same keys and arguments.
- The engine (`crates/engine/src/storage/volume.rs`, `reasons`) builds the remainder's reasons from the unread folders,
  then the snapshots and the changes, always; `query.rs`, `complete`, builds each volume's map from the committed
  state, the volumes read at the commit (`Results::keep_state`, `session.rs`, `commit`) and the access.
- **The UI does not show the remainder or its reasons today**: the disk card draws only the five summary parts
  (`SummaryKind`, plan 042); the remainder is inside "Your files and apps". The only visible note of the map is
  `core.storage.changed`, a line under the legend (`disk-card.tsx`).
- `core.storage.*` texts must not hold the word "Other" (`texts.rs`, `no_text_says_other`: there is no catch-all
  part), so the line cannot quote macOS's own "Other Users & Shared" label.

## The design

1. **The reason** (`fresher-core`). `RemainderReason::OtherAccounts { names: Vec<String> }`: the short names of the
   Mac's other accounts, sorted. `RemainderReason` loses `Copy` (`text_key(&self)`). Its key is
   `core.storage.reason.other-accounts`, a plural text:
   - lead `.one`: "This Mac has one other account: {names}." and `.other`: "This Mac has {count} other accounts:
     {names}."
   - advice `.advice.one`: "Its files are most likely a large part of the {size} Fresher could not measure. Log in
     as {names} and run Fresher there; System Settings → General → Storage shows the space it takes." and
     `.advice.other`: "Their files are most likely a large part of the {size} Fresher could not measure. Log in as
     each and run Fresher there; System Settings → General → Storage shows the space they take."

   Arguments: `count` (the number of names), `names` (joined with ", "), `size` (the remainder's allocated size). Both
   under the 240 characters of a text that is not a description (`scripts/check-texts.ts`).
2. **Nothing said twice.** When the remainder is outside the scanned folders and holds the reason,
   `PartKind::description_key` answers `core.storage.remainder.outside.without-others.description`: "Apps and the
   system's data, which the scan did not look at. Add the disk in Settings → Scan to see inside." Otherwise the
   description stays as it is.
3. **The port** (`fresher-core`, `crates/core/src/system/accounts.rs`): `trait Accounts { fn others(&self) ->
   Result<Vec<String>, SystemError>; }`, beside `RunningApps`. A fake `FakeAccounts` in `fresher-testing`.
4. **The macOS adapter** (`fresher-system`, `MacAccounts`): lists `/Users` and reads each entry's own metadata
   (`DirEntry::metadata`, which never follows a link): a folder owned by a user id of 501 or more that is not the
   current user's (`fresher_macos::current_user`, passed in by the composition), its name not starting with `.` or `_`
   and not `Shared` or `Guest`, one name per owner. The name is the home folder's, which macOS makes the account's
   short name. No program runs, nothing inside a home is opened, `/Users` is not a guarded place: no root, no prompt.
5. **The engine.** `Ports` gains `accounts: Arc<dyn Accounts>`. At a scan's commit (inside the scan the user started),
   `commit` reads the other accounts once (an error is logged without names and reads as none) and
   `Results::keep_state` keeps them with the state; `Committed.accounts` carries them to `complete`. `complete` gives
   them to the volume whose roots hold the home or lie inside it; `volume_map` adds the reason when the names are not
   empty and the remainder is at least `OTHER_ACCOUNTS_FROM` (1 GB, 1,000,000,000 bytes, as the UI writes sizes). The
   reason comes second: the unread folders, the other accounts, the snapshots, the changes. Both remainders ("Outside
   the scanned folders" and "Not measured") take it.
6. **The UI.** The disk card shows the line under its legend, after the disk-changed note, when the volume's remainder
   holds the reason: `otherAccountsNote(volume)` (`app/ui/src/product/disk-card/other-accounts-note.ts`) builds the
   `Text` from the reason's names and the remainder's size; the card renders it with `tText`. No threshold and no
   decision in the UI: it shows what the core sent.
7. **The sandbox.** A world states other accounts (`[[case.account]]` in a case file, `[[account]]` in `world.toml`);
   sandbox mode answers them through `FakeAccounts` and never reads the Mac's. A case file
   `fixtures/sandboxes/other-accounts.toml` names two.
8. **Privacy.** The names live in the engine's results and in `get_storage_map`'s answer, which the development run
   record never keeps (a read, `dev_runs/commands.rs`); nothing writes them. A rule in
   [`../../restrictions/privacy.md`](../../restrictions/privacy.md).

## Open questions

None.

## Decisions

The user, 2026-12-01 (translated):

1. **Say that the unexplained space is most likely another account's data.**
2. **The draft is approved with every agent's call as written** (calls 1 to 5 below).
3. 2026-12-01, after the user's sandbox walk: the line's lead (the count and the names) is shown in bold, the advice
   after it in the note's usual text, and the line starts with an attention icon (an amber "!" mark); the text is
   split into a lead and an advice.

## Agent's calls (to check)

1. **Names shown, not only a count**: the user sees which account to log into. The names stay on the Mac (no
   network) and are not written to the journal or to any report. *(Accepted with the draft, 2026-12-01.)*
2. **Shown when the remainder is at least 1 GB** and there is at least one other account; below that the line is
   noise. *(Accepted.)*
3. **Accounts read from the local directory without root** (the homes' owners), never from another account's files.
   *(Accepted.)*
4. **Point to Storage settings for the size**: macOS counts other accounts there with its own privileges; Fresher
   does not. *(Accepted.)*
5. **The "Outside the scanned folders" text loses "other users' files"** when the new line is shown, so nothing is
   said twice: a second description key (design 2). *(Accepted.)*
6. **The line is a note under the disk card's legend**, always visible, like the disk-changed note: the UI shows no
   remainder part and no reasons today, and behind an "i" the line would go unseen.
7. **The names are the home folders' names** under `/Users`, owned by an account of id 501 or more: no program runs
   and no directory service is asked. A home kept outside `/Users` is not named (no line rather than a wrong one).
8. **The line carries the remainder's size** ("a large part of the 140 GB Fresher could not measure"): the card shows
   no remainder of its own, so the size says which space is meant. It is the total, never a size per account.
9. **The words avoid macOS's "Other Users & Shared" label**: a `core.storage` text may not say "Other"; "System
   Settings → General → Storage shows the space they take" points to the same place.
10. **The "Not measured" remainder takes the reason too**: the engine adds it the same way for both; a scan of the
    whole disk leaves the other homes unread there.
11. **Only the home's volume** (the volume whose roots hold the home or lie inside it) takes the reason; another
    volume's card never does.
12. **The accounts are read at each scan's commit**, never at the app's start or on a query, so nothing is read
    without the user's press (no new read on a cleanup).
13. **No cap on the names**: a Mac with many accounts is rare among the app's users; a later change caps the list if
    one shows up.
14. **Built, two facts from the build:** `Snapshot::Complete` holds a `Box<Committed>` (clippy's
    `large_enum_variant`); a scan root given as `/System/Volumes/Data` does not match the home, which is matched by
    path, so it gets no accounts.
