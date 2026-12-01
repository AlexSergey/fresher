# 058 — Other accounts on the Mac, named on the map

**Status:** 📝 draft · **Version:** 0.3.0 · **Date:** 2026-12-01 · **Modules:** core, system, engine, app/ui, sandbox,
e2e, docs

A one-file draft: the design in short, with the recommended decisions taken as agent's calls. Plans, steps and
`00-design.md` are written when the draft is approved.

## Intent

The tester's report (plan [057](../057-analyzer/readme.md)): 143 of 437 GB unexplained, and the cause was another
account on the same Mac — its home about 140 GB, its `Library` alone 104 GB. Fresher cannot read another account's
home without root and never runs as administrator (plan [006](../006-permissions/readme.md)), so its map showed the
space only as "Outside the scanned folders" with a general line. The user (2026-12-01): "we definitely need to say
that it is most likely another user's data."

## Goals

1. When the Mac has other accounts, the map's remainder says so in plain words: "This Mac has 2 other accounts
   (anna, admin). Their files are most likely a large part of this space."
2. It says what to do: "Log in as each and run Fresher there. System Settings → General → Storage shows their total
   under Other Users & Shared."
3. Read without root and without a prompt; no size per account is ever guessed.

## Non-goals

- Measuring, scanning or cleaning another account's home: the idea
  [Other users on the Mac](../../ideas/other-users-on-the-mac.md) keeps that; an administrator's scan conflicts with
  plan 006.
- A size per account or a split of the remainder by account: it cannot be read without root.

## Design

- `fresher-core`: a new `RemainderReason::OtherAccounts { names: Vec<String> }` (or a count with the names), with its
  text key `core.storage.reason.other-accounts`; shown under the remainder like the other reasons, never a category,
  never a finding.
- `fresher-system`: an `Accounts` port and its macOS adapter list the local user accounts (uid ≥ 501, a real home
  folder, not the current user, not hidden system accounts), read without root; a fake for tests.
- `fresher-engine`: adds the reason when the list is not empty and the remainder is above a threshold.
- The UI renders the reason's line with the names; the text says "most likely", never "is".
- Sandbox: a world with two other accounts; e2e on the map's line; the gallery shows it.

## Plans (after approval)

| #   | Plan           | What                                                                  |
| --- | -------------- | --------------------------------------------------------------------- |
| 01  | The accounts   | `Accounts` port, macOS adapter, fake, the reason in core and its text |
| 02  | The map's line | the engine adds the reason, the UI renders it, sandbox, e2e, gallery  |
| 03  | Docs and walk  | architecture, the privacy restriction (account names), test cases     |

## Ideas this touches

[Other users on the Mac](../../ideas/other-users-on-the-mac.md) (its first step),
[Storage explainer](../../ideas/storage-explainer.md), [System Data Analyzer](../../ideas/system-data-analyzer.md).

## Decisions

1. **Say that the unexplained space is most likely another account's data** (the user, 2026-12-01).

## Agent's calls (to check)

1. **Names shown, not only a count**: the user sees which account to log into. The names stay on the Mac (no
   network) and are not written to the journal or to any report.
2. **Shown when the remainder is at least 1 GB** and there is at least one other account; below that the line is
   noise.
3. **Accounts read from the local directory without root** (Directory Services or the homes' owners), never from
   another account's files.
4. **Point to Storage settings for the size**: macOS counts other accounts there with its own privileges; Fresher
   does not.
5. **The "Outside the scanned folders" text loses "other users' files"** when the new line is shown, so nothing is
   said twice.

## Conclusions

Not written yet.
