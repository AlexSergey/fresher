# Other users on the Mac

**Since:** 2026-11-26 · From the first tester's feedback on 0.1.0

## Problem

Fresher scans the home folder of the user who runs it. A Mac shared by two or more accounts keeps the same kinds of
waste in every home (caches, old `node_modules`, logs, downloads), and the space they take counts against the one disk.

## Direction

- Today the simplest answer is to run Fresher in each account: say so where the storage map shows other homes' space.
- The storage map names the closed homes in its remainder, read without root: which accounts exist, which of their
  folders could not be read, and the step ("≈ 136 GB not measured: the closed folders of 3 other accounts. Log in as
  each and run Fresher there, or ask whoever manages this Mac"). Their sizes cannot be told without root, so the line
  never splits the remainder by account. A tester's report (2026-12-01, plan [057](../plans/057-analyzer/readme.md)):
  143 GB of 437 GB unexplained, all of it in other accounts' closed folders — the biggest part of the disk, invisible
  to the map today. Confirmed by the tester: the other account's home was about 140 GB, its `Library` 104 GB. The
  first step, naming the accounts, is built by plan [058](../plans/058-other-accounts/readme.md) for 0.3.0.
- The administrator's scan stays an idea, a later step: a scan of the other homes, each home a separate root with its
  own owner shown on every row. **It conflicts with plan [006](../plans/006-permissions/readme.md)**: the app never runs as administrator
  (no privileged helper, no password prompt); it would need the user's decision to revisit that.
- Removal in another user's home is a privilege boundary: the confirmation names the owner, items go to that user's
  Trash (never the admin's), and nothing of another home is ever pre-selected.

Open questions:

- Is reading other homes worth an admin password prompt, or is "run it in each account" enough?
- Files another user has open cannot be checked without root (see the known issue on other users' processes).
