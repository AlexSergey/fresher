# Cleanup Guardian

**Since:** 2026-11-15 · **Plan:** [010](../plans/010-history/readme.md), for 0.5.0 (the user, 2026-12-04)

**Built** (plan 010, growth): how much the user cleaned since an earlier scan, in all and per category, beside what grew
("even after you cleaned 4 GB"). What was cleaned between two chosen scans is told on History's comparison (plan 010,
charts). **Built** (plan 010, analyzers): History names a category that was cleaned with Fresher and takes more room again, with
what was cleaned and when and how fast it grows; it only tells. **Still the idea**: everything below that acts on it, a
maintenance list, a suggestion on the next visit.

## Problem

The user cleaned 5 GB and two weeks later it is all back.

## Direction

- Remember which categories were cleaned, which apps produce junk again, how soon the problem returns, and which
  folders grow systematically.
- Then suggest personal maintenance rules: "Xcode has accumulated 4 GB of DerivedData again. Check whether it can be
  cleaned?"
- Shown **when the user opens the app or scans** — never as a notification from the background
  ([`../goal.md`](../goal.md), section 8); a suggestion, never an automatic cleanup.
- Built on the cleanup journal ([plan 008](../plans/008-safe-removal/readme.md)) and watch mode
  ([`storage-history.md`](./storage-history.md)); close to [`storage-leak-detector.md`](./storage-leak-detector.md).

Open questions:

- A "maintenance list" the user builds once (categories to review on every visit)?
