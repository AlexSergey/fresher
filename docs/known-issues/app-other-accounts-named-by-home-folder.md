# The map names other accounts by the home folders under /Users

**Status:** open · **Updated:** 2026-12-01

## Symptom

The storage map's line about the Mac's other accounts can name an account wrongly in two cases:

- When one owner has two folders in `/Users`, the first by byte order is named, so an uppercase folder such as
  `Projects` owned by the account can be shown instead of its home's name. Rare: folders made in `/Users` are normally
  owned by root and skipped.
- A home folder left behind by a deleted account (macOS can keep it, owned by the old uid) is named as an account, and
  "log in as ..." cannot be done there. The space is real; only the advice is wrong.

## Cause

Plan [058](../plans/058-other-accounts/00-design.md), design call 7: the accounts are read from the folders under
`/Users` and their owners, with no program run and no directory lookup (`crates/system/src/accounts.rs`). A folder
name and an owner are all there is to tell an account from a leftover.

## What was tried

Nothing beyond the design: the owner-based read was chosen for its safety and its lack of root.

## Options left

- Look up each uid in the directory (`getpwuid`) to drop owners with no account; it would also give the full name. It
  crosses design call 7 and needs the user's decision.
