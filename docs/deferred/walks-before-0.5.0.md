# The walks of 0.5.0's plans

**Agreed:** 2026-12-15, the user (translated): "merge into main, mark the check as deferred, I will look at everything
later". **Due at:** before the 0.5.0 release, in one sitting.

Five parts of 0.5.0 were merged into `main` before the user walked them. Each stays 🔨 in progress until it is walked:

| Plan                                                                   | Merged     | The walk                                                                          |
| ---------------------------------------------------------------------- | ---------- | --------------------------------------------------------------------------------- |
| [064, a lighter Suggestions](../plans/064-lighter-suggestions/readme.md#the-walk) | 2026-12-14 | SU-01, 02, 03, 07; the agent's calls 1 to 14                                      |
| [010 part 01, growth](../plans/010-history/readme.md#the-walk-of-growth)          | 2026-12-14 | GR-01 to GR-05; the 100 MB threshold; the agent's calls of `00-design.md`         |
| [010 part 02, the charts](../plans/010-history/readme.md#the-walk-of-the-charts)  | 2026-12-15 | HI-01 to HI-05; the gap of 14 days, 12 tiles; the agent's calls 1 to 21           |
| [010 part 03, the analyzers](../plans/010-history/readme.md#the-walk-of-the-analyzers) | 2026-12-15 | HI-06 to HI-08; 3 scans, 3 days, 100 MB, 6 findings; the agent's calls 1 to 21    |
| [065, long cleanups](../plans/065-long-cleanups/04-finish/readme.md#the-walk) | 2026-12-23 | SC-10, SC-11, SC-13 to SC-15; the agent's calls 1 to 16 |

The walk of 065 in full: SC-13 to SC-15, SC-10 and SC-11 again; and the agent's calls 1 to 16. (The WebKit
keyboard specs passed on 2026-12-23.) The user, 2026-12-23 (translated): "merge into main, I will check before the release".

**Walked on 2026-12-24, by the user:** every case above in its sandbox (SU-01, 02, 03, 07; GR-01 to GR-04; HI-01 to HI-04,
HI-06, HI-07; SC-10, SC-11, SC-13 to SC-15); what the walk found is fixed on `main`. The
same day, on a copy of the user's own history of six scans of 0.4: HI-05 passed, and so did GR-05 up to step 4 (the chart,
the comparison and what grew are true to the data). **Left:** GR-05's step 5 and HI-08, after three scans of 0.5.0 over
three days (the first was on 2026-12-24), and the agent's calls of each plan.

**What it needs:** each sandbox from `main` (`rm -rf sandbox/<name> && npm run dev:sandbox -- <name>`), and real scans a
day or more apart for GR-05, HI-05 and HI-08. A finding becomes a fix on `main`; then the plan's conclusions get the walk's
results and the plan is closed. When all of them are walked, this file and its row are removed.
