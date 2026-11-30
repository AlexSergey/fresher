# 048/02 — Signing in CI and the bundle check

**Status:** 🔨 built, awaiting the user's look · **Version:** 0.2.0 · **Date:** 2026-11-30 · **Modules:** ci, scripts

- `.github/workflows/release.yml`: the macOS build job runs in the environment `release`; Tauri signs the app with
  the Developer ID from the environment's secrets and notarizes and staples it; the job then signs, notarizes and
  staples the disk image and checks both (`spctl --assess`, `xcrun stapler validate`). The dry run signs too.
- `scripts/check-bundle.ts`: the explicit switch `FRESHER_SIGNING` (`adhoc`, the default, or `developer-id`), tested
  in `scripts/check-bundle.test.ts`. Local builds stay ad hoc.

**Done when** `npm run test:scripts` passes. The signed build itself is proved by the dry run, which only the user
starts.
