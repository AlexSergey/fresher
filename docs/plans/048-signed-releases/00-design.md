# 048 — Signed releases, and the app id getfresher.app: design

**Status:** 🔨 in progress · **Version:** 0.2.0 · **Date:** 2026-11-30 · **Modules:** app, app/tauri, core, engine,
modules, sandbox, store, scripts, ci, site, fixtures, docs

The plan was drafted as one file and approved as written (the user, 2026-11-30): its intent, goals, non-goals,
design, open questions, decisions and agent's calls are in [`readme.md`](./readme.md) and are not repeated here.

What the steps add to that design:

- **The carry-over's moment.** The app notes whether the new data folder exists before it opens it; only when it did
  not, and only for the release id (`app.getfresher.fresher`), does it copy the two files once the single-instance
  lock is held, so two starting copies never both carry over. The development id has no carry-over: its data is
  throwaway.
- **The bundle check's switch** is the variable `FRESHER_SIGNING`: unset or `adhoc` expects an ad hoc signature,
  `developer-id` expects the Developer ID of Team `9825VTN94F` with the hardened runtime and a secure timestamp, and
  a Gatekeeper assessment (`spctl`) and a stapled ticket on the app. Any other value is refused. The release
  workflow sets it next to the signing variables; nothing guesses from the signature found.
- **The keychain is the workflow's, not Tauri's.** The readme has Tauri import the certificate (`APPLE_CERTIFICATE`
  handed to it); but Tauri's temporary keychain is gone when the build ends, and the disk image is signed in the next
  step. So the job imports the `.p12` into a keychain of the run itself and Tauri finds the identity there by
  `APPLE_SIGNING_IDENTITY`; the secrets are the same. The `.p8` notarization key is the secret `APPLE_API_KEY_P8`,
  written to a file of the run for `APPLE_API_KEY_PATH`.
