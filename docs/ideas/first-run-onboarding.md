# A first-run onboarding

**Since:** 2026-11-27 · From the second tester's feedback on 0.1.0 · **Plan:**
[047](../plans/047-first-run-onboarding/readme.md): taken by plan 047, for 0.2.0 (one screen, shown once, before the
first scan; the user, 2026-11-27)

## Problem

A tester opened Fresher, scanned, and only then saw that many folders were not scanned: Full Disk Access was off. To
scan everything they had to turn it on, reopen the app and scan again. They want the permission asked at once, with a
way to skip: "a very minimal onboarding".

## Direction

- One screen on the first run, before the first scan: "Fresher reads your disk only when you press Scan. To see
  every folder, give it Full Disk Access." with [Open System Settings] and [Skip for now]; then the Scan screen.
- The app does nothing without the user: the screen scans nothing and starts nothing in the background. Access is
  probed only on a press (Open System Settings, or a check after the user comes back), never on its own at start.
- Skipping is a full answer: the scan works as today, and the existing access notice ("Some folders were not
  scanned", with Open System Settings and Reopen Fresher) stays for those who skip.
- Shown once. Whether it can be reached again later: no (plan 047); Settings → Permissions and the access notice
  offer the same buttons.
- Built for 0.2.0 by plan 047.
