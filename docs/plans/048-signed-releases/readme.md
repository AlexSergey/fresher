# 048 — Signed releases, and the app id getfresher.app

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-12-01 · **Modules:** app, app/tauri, core, engine, modules,
sandbox, store, scripts, ci, site, fixtures, docs

> Built and merged into `main` (`3fd91b94`); done after the first signed release, 0.2.0.

A one-file draft with the recommended decisions taken. It takes over plan 01 of
[013](../013-release/readme.md) ("Identity and signing", on hold until an Apple Developer account existed).

## Intent

The user, 2026-11-29 (translated): the Apple Developer Program enrollment (Individual) is approved; the Developer ID
Application certificate and the notarization key exist. "Change the app id to `app.getfresher.fresher` — not a
problem for the testers."

From 0.2.0 on, a downloaded Fresher opens without a Gatekeeper warning, a Full Disk Access grant survives an update,
and the app's identity is the project's own domain, not a GitHub account.

## Goals

1. **Signed and notarized releases.** The release workflow signs the universal app with the Developer ID (hardened
   runtime, no extra entitlements, a secure timestamp), notarizes it, staples the ticket, then signs, notarizes and
   staples the disk image. The app opens offline with no warning.
2. **The new app id.** `app.getfresher.fresher` for a release build, `app.getfresher.fresher.dev` for `npm run dev`.
   The data folder becomes `~/Library/Application Support/app.getfresher.fresher/`.
3. **The user's data carries over once.** On the first start of the new id, when its data folder does not exist yet
   and the old one does, the settings (`settings.json`) and the cleanup journal (`cleanups.jsonl`) are copied from
   `io.github.alexsergey.fresher/`. The scan cache is not copied: the next scan makes it again. The old folder is not
   touched.
4. **The old id becomes an ordinary app.** Only the current id is Fresher's own (`apps::list::OWN`, never listed for
   uninstall, never claimed). A 0.1.0 still installed is listed in Apps like any app and can be uninstalled with
   "Everything"; once it is gone, its folders (`io.github.alexsergey.fresher`) are shown by the uninstalled-app
   leftovers like any other app's, and go only on the user's confirmation. That module has no exclusion for Fresher
   today, so nothing changes there; the app-caches exclusion moves to the new id.
5. **The words follow.** The "Open Anyway" first-launch steps leave the README, the site and the release notes; the
   0.2.0 notes say once that Fresher has a new identity, so Full Disk Access is turned on again for "Fresher" (and the
   old line may be removed), and where the old data folder is.
6. **Local builds stay ad hoc.** `npm run build:release` on a Mac without the signing variables builds as today
   (`signingIdentity: "-"`); the Developer ID is used only when its variables are set.

## Steps

One file per step, one commit each, on `feat/048-signed-releases`. The design: [`00-design.md`](./00-design.md).

| #   | Step                                                   | Status         | What                                                                     |
| --- | ------------------------------------------------------ | -------------- | ------------------------------------------------------------------------ |
| 01  | [The new id and the carry-over](./01-ids-and-carry-over.md) | ✔️ done       | the configs, the own id, the fixtures, the one-time carry-over       |
| 02  | [Signing in CI and the bundle check](./02-signing-and-check.md) | ✔️ done       | the release workflow, the environment `release`, `check:bundle` |
| 03  | [The words and the docs](./03-words-and-docs.md)        | ✔️ done       | README, site, release notes, changelog, the docs that name the id        |

## Non-goals

- The Homebrew tap: its own plan right after this one (the cask's `zap` needs the final id, which this plan sets).
- Signing development builds (`npm run dev`).
- A separate "remove the old data folder" button: the uninstalled-app leftovers already offer it.
- The Mac App Store, automatic updates (unchanged from 013).

## Design, in short

- **Configs.** `tauri.conf.json` and `tauri.dev.conf.json` get the new identifiers; `signingIdentity` stays `"-"` in
  the file, and the release job sets `APPLE_SIGNING_IDENTITY`, which Tauri prefers over the file.
- **Own id in one place.** `fresher-engine`'s `apps::list::OWN`, the app-caches `exclude.toml` and the sandbox's
  `APP_IDENTIFIERS` name the new id. Tests show the old id is listed and its leftovers are found once no app has it.
- **The carry-over** lives in `app/tauri` next to `own_data.rs` (the app's own folder, tidied at start): it reads only
  the app's own two data folders, never the user's files, so it is not a scan: the app still reads none of the user's
  disk without a press. Copy to a temporary name, then rename; a
  failure is logged and the app starts empty. Tested on temporary folders.
- **CI secrets** in a GitHub Environment `release` (tags on `main` only, like `site`): `APPLE_CERTIFICATE` (the
  `.p12`, base64), `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`
  (`Developer ID Application: Serhii Aleksandrov (9825VTN94F)`), `APPLE_API_KEY` (Key ID), `APPLE_API_ISSUER`, and
  the `.p8` written to a temporary file for `APPLE_API_KEY_PATH`. Tauri imports the certificate into a temporary
  keychain and notarizes the `.app`; the job then signs, notarizes (`xcrun notarytool submit --wait`) and staples the
  image, and checks both with `spctl --assess` and `xcrun stapler validate`.
- **The build job holds the secrets.** Today the macOS build job has only a read token (013, agent's call 11); signing
  must happen where the code is built, so that job gets the `release` environment. The Linux job that makes the draft
  stays as it is. The dry run (by hand on `main`) signs and notarizes too, so the first tag is not the first try.
- **`check:bundle`** expects a Developer ID signature with the hardened runtime and the Team ID `9825VTN94F` for a
  release-signed build, and still accepts ad hoc for a local one (an explicit switch, not a guess).

## Files

`app/tauri/tauri.conf.json`, `app/tauri/tauri.dev.conf.json`, `app/tauri/src/identity.rs` (tests), a new
`app/tauri/src/former_data.rs`, `crates/engine/src/apps/list.rs` (+ tests), `crates/store/src/data_folder.rs`
(tests), `crates/sandbox/src/main.rs`, `modules/app-caches/exclude.toml` (+ tests), the fixtures and golden files that
name the id, `scripts/check-bundle.ts` (+ test), `.github/workflows/release.yml`, `README.md`, `site/index.html`,
`docs/releases/0.2.0.md`, `docs/changelog.md`, `docs/release.md` ("Signing", the app id), `docs/goal.md`,
`docs/architecture/README.md`, `docs/architecture/permissions.md`, `docs/testing.md`, `docs/manual-testing.md`,
`docs/dependencies.md` (the Xcode tools `notarytool`, `stapler`), plan 013's readme (01 moved here). Older plans keep
the old id as history.

## Finish

- The tests and `npm run pre-push`; `npm run dev:sandbox -- app-caches` and `-- app-leftovers` walked by hand (the
  new id is never claimed; the old one's leftovers are shown once no app has it).
- A dry run of the release workflow: the image downloaded in a browser opens with no warning; `spctl -a -vv` says
  "Notarized Developer ID"; the carry-over seen on a Mac that ran 0.1.0 (back up the old folder first).
- `tccutil reset All app.getfresher.fresher` before the Full Disk Access test case.

## Open questions

None: the money, the legal name and the id are the user's and are settled.

## Decisions

The user, 2026-11-29 (translated):

1. **Individual enrollment**: the app is signed by "Developer ID Application: Serhii Aleksandrov (9825VTN94F)".
2. **The app id becomes `app.getfresher.fresher`** in the same release as the signature, so testers turn Full Disk
   Access on again only once. This replaces 013's decision 3 ("the app id stays").

The user, 2026-11-30 (translated): build the drafts now, for release 0.2.0 today; the draft is approved as written,
the agent's calls included.

## Agent's calls (to check)

1. **The development id is `app.getfresher.fresher.dev`**, so the "release id + `.dev`" rule of `identity.rs` holds.
2. **Settings and the journal carry over; the scan cache does not**, and the old folder is left in place.
3. **The carry-over runs once at start**, without a press: it touches only Fresher's own data, like the tidy of
   stale temporary files that already runs there.
4. **The old id is not protected**: it is another app's id now, so an old copy and, later, its leftovers are offered
   like any app's, always behind the confirmation.
5. **Notarization uses the App Store Connect API key**, not an Apple ID with an app-specific password.
6. **The disk image is notarized and stapled as well as the app**, so a browser-downloaded image passes Gatekeeper
   offline.
7. **The Homebrew tap is the next plan (049)**, not part of this one.

## Conclusions

**Done on 2026-12-01, proven by the first signed release.** Fresher 0.2.0 was published on 2026-11-30 (tag `v0.2.0`
on `16bdde0c`), signed "Developer ID Application: Serhii Aleksandrov (9825VTN94F)", notarized and stapled, the app and
the disk image both. Every agent's call was taken as designed.

**What was checked:**

- `spctl`, `stapler validate`, the build attestation and the checksum on the published image.
- The user downloaded the image in a browser and installed it over 0.1.0: it opened with no warning.
- The carry-over on the user's Mac: on the first start of `app.getfresher.fresher` the cleanup journal was copied
  byte for byte from `io.github.alexsergey.fresher` and later cleanups were appended to it; the settings came over
  whole; the scan cache was made again by the next scan; the old folder was left in place.
- The user turned Full Disk Access on again for the new id, as the 0.2.0 notes say.

**Learned:**

- The first notarization with the new account was slow: the dry run on `main` took 1 h 9 min, most of it waiting for
  Apple. The tag's run took 25 min. The dry run before the tag was worth it: the tag was not the first try.
- The `site` environment allowed only `main`, so the release tag's site deploy was refused; it now allows the tags
  `v*.*.*` too (`05350571`). All three environments (`release`, `homebrew`, `site`) allow `main` and the release tags.
- The `release` environment has a required reviewer: each signing run waits for the user's approval in Actions.
- A release tag can never be moved or deleted (a ruleset): a broken release takes the next patch version.

