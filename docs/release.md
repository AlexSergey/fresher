# Releases

How Fresher is released: what a release is, where it is published, how versions grow, and the steps to cut one. Every
release follows this document. The design and its decisions: plan [013](./plans/013-release/readme.md).

## Principles

- **One official place to download**: the repository's GitHub Releases page. No mirrors, no installers hosted
  elsewhere. The website's `https://getfresher.app/download` is a link to it, not a copy: it sends the browser on to
  the latest release's disk image on GitHub ("The website" below). The one package manager is Homebrew, through the
  project's own tap `AlexSergey/homebrew-tap`, whose cask installs that same image, checked against its checksum
  ("Homebrew" below).
- **A person publishes.** CI builds, checks and drafts the release; the user checks the draft and publishes it. Nothing
  reaches users without the user's look (rule 10, [`rules.md`](./rules.md)).
- **No update check, no network.** The app never asks the internet whether a new version exists; users download new
  versions themselves ([`restrictions/privacy.md`](./restrictions/privacy.md)).
- **A release can be verified**: built from a tagged commit on `main` with locked dependencies and no build caches,
  with published SHA-256 checksums and a build provenance attestation.
- **A published release is never replaced.** A broken published release is fixed by the next patch version.

## Versions

- **Semantic versioning**, `MAJOR.MINOR.PATCH`, tags `vMAJOR.MINOR.PATCH`.
- **0.x is for testers.** The first release is 0.1.0; 1.0.0 comes only after real testing on people's Macs (the
  user's decision of 2026-11-25).
- While in 0.x: a release with new features or changed behaviour raises MINOR (0.2.0); a release with fixes only
  raises PATCH (0.1.1).
- **One version everywhere**: the workspace `Cargo.toml`, both `package.json`, `app/tauri/tauri.conf.json` and the
  lock files. `npm run check:version` (pre-push and CI) fails when they differ; `npm run release:version -- X.Y.Z`
  writes a new one into all of them.
- The version is changed only when a release is cut, never by plans.

## What a release holds

- **`Fresher_X.Y.Z_universal.dmg`**: one disk image for Apple silicon and Intel, macOS 13 or later
  (`npm run build:release`, checked by `npm run check:bundle -- --release`). It opens on a fixed 660 × 400 pt window
  (`bundle.macOS.dmg` in `app/tauri/tauri.conf.json`; the window's height of 428 counts Finder's title bar) with the
  app at (170, 205), the Applications link at (490, 205) and a drawn background: the app's dark ground, "Drag Fresher
  to Applications" and an arrow between the two icons. The background is `app/tauri/dmg/background.svg`, rendered by
  hand to `background.png` at 1320 × 800 px marked 144 dpi, so Finder draws it sharp on Retina at its size in points
  (`rsvg-convert -w 1320 -h 800 background.svg -o background.png && sips -s dpiWidth 144 -s dpiHeight 144
background.png`); the bundler takes only a PNG, JPEG or GIF, not a multi-resolution TIFF. Finder draws the icons'
  names black in light mode and white in dark mode on the same picture, so each name sits on an iris plate both
  colours read on; the plates follow the icons' places and the 16 pt names. The user chose this look on 2026-11-26
  from three drafts, and checked a test image in Finder. Finder lays the window out through an AppleScript the
  bundler skips when `CI` is set, so `build:release` sets `TAURI_BUNDLER_DMG_IGNORE_CI=true` (locally and in the
  release workflow); the terminal, or the runner, needs Automation access to Finder. `check:bundle -- --release`
  refuses an image without the window's `.DS_Store` or its `.background/background.png`.
- **`SHA256SUMS`** of the image, and a **build provenance attestation** (`gh attestation verify`).
- **The release's text**: [`releases/X.Y.Z.md`](./releases/) (what it is, supported Macs, install, first launch, Full
  Disk Access, how to check the download, no warranty, where to report), followed by the version's section of
  [`changelog.md`](./changelog.md) under "What's new in X.Y.Z", and ending with "This build": the flags of
  [`flags.toml`](../flags.toml)'s release column the build ships with, one line each.
  `node scripts/release-version.ts notes X.Y.Z` prints it.
- The draft is not marked as a pre-release, so GitHub's "latest release" (the README's download link and badge) points
  at it.

## Signing

From 0.2.0 (plan [048](./plans/048-signed-releases/readme.md)) a release is signed with the Developer ID and
notarized, so a downloaded copy opens with no warning, offline too, and Full Disk Access survives an update. 0.1.0 was
signed ad hoc and its users were told to use "Open Anyway"; **users are never told to remove the quarantine
attribute.**

- **The app id** is `app.getfresher.fresher` (`app.getfresher.fresher.dev` for `npm run dev`); 0.1.0's was
  `io.github.alexsergey.fresher`. On the first start of the new id the app copies 0.1.0's settings and cleanup
  journal into its new data folder, once, and leaves the old folder as it is
  ([`architecture/README.md`](./architecture/README.md), "Data").
- **The signature**: "Developer ID Application: Serhii Aleksandrov (9825VTN94F)", with the hardened runtime, no
  entitlements and a secure timestamp. `signingIdentity` stays `"-"` in `app/tauri/tauri.conf.json`: the release
  job sets `APPLE_SIGNING_IDENTITY`, which Tauri prefers over the file, so **a local build stays ad hoc**.
- **The release job** (`.github/workflows/release.yml`, the macOS `build` job, run in the environment `release`)
  imports the certificate into a keychain of that run only and writes the notarization key to a file of that run
  only. Tauri signs the universal app, sends it to Apple's notary service (`notarytool`, with the App Store Connect
  API key), waits and staples the ticket; `npm run build:release` then checks it with
  `FRESHER_SIGNING=developer-id` (the Team ID, the hardened runtime, the timestamp, `spctl --assess` says
  "Notarized Developer ID", `xcrun stapler validate`). The job then signs the disk image, notarizes it, staples it
  and checks it (`xcrun stapler validate`, `spctl --assess --type open`). The dry run does all of it too, so a tag is
  never the first signed build.
- **`npm run check:bundle`**'s switch is `FRESHER_SIGNING`: unset or `adhoc` expects an ad hoc signature (a local
  build), `developer-id` the Developer ID; any other value is refused.

The environment `release` holds the signing secrets and lets only `main` (the dry run) and the version tags use
them. Set it up once:

1. Settings → Environments → New environment, named `release`.
2. Deployment branches and tags: "Selected branches and tags" → add the branch rule `main` and the tag rule `v*.*.*`.
3. Required reviewers: the maintainer, self-review allowed. Every signing run waits until the maintainer approves it
   in Actions ("Review deployments"), so a tag pushed with a leaked token signs nothing on its own.
4. Add the environment secrets below.

The repository's rulesets (Settings → Rules → Rulesets, made 2026-11-30) keep the release refs as they were made:

- **release tags are never changed**: a tag `v*` is never updated, moved or deleted, with no bypass. A broken release
  is not re-tagged: the next patch version is.
- **release tags only by the admin**: only the repository's admin creates a tag `v*`.
- **main is never rewritten or deleted**: no force push to `main`, and it is never deleted.

| Name                         | Value                                                                                                     |
| ---------------------------- | --------------------------------------------------------------------------------------------------------- |
| `APPLE_CERTIFICATE`          | the Developer ID Application certificate with its private key, exported as a `.p12`, base64 on one line (`base64 -i certificate.p12`) |
| `APPLE_CERTIFICATE_PASSWORD` | the password the `.p12` was exported with                                                                  |
| `APPLE_SIGNING_IDENTITY`     | `Developer ID Application: Serhii Aleksandrov (9825VTN94F)`                                                |
| `APPLE_API_KEY`              | the App Store Connect API key's Key ID                                                                     |
| `APPLE_API_ISSUER`           | the key's Issuer ID                                                                                        |
| `APPLE_API_KEY_P8`           | the whole text of the key's `AuthKey_<Key ID>.p8` file, with its BEGIN and END lines                       |

## The changelog

- [`changelog.md`](./changelog.md) is written for the people who use the app, in plain English, grouped by what they
  notice; it is not a list of commits. Its top section is "Unreleased".
- When a release is cut, the changes since the last tag (Conventional Commits: `git log vPREV..main`) are read and
  written into "Unreleased", which then becomes `## [X.Y.Z] - YYYY-MM-DD` with the day of the tag. Only what is on
  `main` and reachable in the app is listed.

## Cutting a release

1. **Version.** On `main`, `npm run release:version -- X.Y.Z` writes the version into every place and refreshes the
   lock files (nothing to do when the version already is X.Y.Z, as for 0.1.0). `flags.toml`'s release column is what
   the release must ship; a tag never builds with `FRESHER_FLAGS` (a local build or the dry run may).
2. **Changelog.** "Unreleased" becomes `## [X.Y.Z] - YYYY-MM-DD` with the day of the tag; the links at the bottom get
   the new version.
3. **Release notes.** `docs/releases/X.Y.Z.md`, from the previous one. `.github/SECURITY.md` names the supported
   versions.
4. **Check and commit.** `npm run check:version -- X.Y.Z` passes; the change is one commit on `main`
   (`chore(repo): release X.Y.Z`) through the hooks.
5. **Test cases by hand.** Every case of [`test-cases/`](./test-cases/README.md) is run on the release's commit and
   its result written in the column of the new version. A failed case is fixed (with an autotest where one can hold
   it) and run again before the tag; a case that fails because of a known issue is marked ⚠️ and the issue named.
6. **The demo video.** The README and the website show `assets/demo/cleanup.gif`, so it is recorded again for every
   release that changes a screen it shows, the sidebar included; when nothing in it changed, say so and go on:
   - the user runs `npm run demo:record -- cleanup` in a terminal that has the Screen Recording permission, with no
     other development window open and nothing over the app's window ([`testing.md`](./testing.md), "Demo recordings");
   - every frame is looked at, the last ones above all: the bar fills, the texts are the new version's, and only the
     app's window is seen;
   - `site/cleanup-still.png`, shown where animations are off, is replaced by the GIF's last frame (800 × 524):
     `magick assets/demo/cleanup.gif -coalesce -delete 0--2 site/cleanup-still.png`;
   - other screenshots in use (`promotion/media/`, outside git) are made again from the same recording;
   - the GIF and the still are committed with the release; their push to `main` deploys the website.
7. **Dry run (needed while a signing change is new, else optional).** Actions → Release → "Run workflow" on `main` builds the same files without a release and
   keeps them as the `release` artifact for 14 days.
8. **Push and wait.** `git push origin main`; CI passes on that commit (a tag is never the first build of its tree).
9. **Tag.** `git tag -a vX.Y.Z -m "Fresher X.Y.Z"` on that commit, then `git push origin vX.Y.Z`. The workflow
   (`.github/workflows/release.yml`) refuses a tag that is not on `main` or that differs from the version in any
   place, builds the image, writes `SHA256SUMS`, attests the provenance and makes the **draft** release.
10. **Check the draft.** On the Releases page: the image, `SHA256SUMS` and the text are there; download the image, run
   `shasum -a 256 -c SHA256SUMS` and `gh attestation verify <image> --repo AlexSergey/fresher`; install it as the
   notes say and open it on the oldest supported macOS (13) and the newest, on Apple silicon and on Intel where a Mac
   is at hand: the first launch (no warning), About's version, a scan. From the second release on, open the new version over the
   data folder of the previous one (its settings, ignore list and cleanups are kept).
11. **Publish** the draft.

Publishing the release starts the website's deploy (`.github/workflows/site.yml`), which writes
`https://getfresher.app/download` for the new disk image; check that a click on Download gets
`Fresher_X.Y.Z_universal.dmg`. It also starts the tap's update (`.github/workflows/homebrew.yml`); check that
`brew upgrade --cask fresher` (or `brew info --cask alexsergey/tap/fresher`) shows X.Y.Z. Look at the README on GitHub
and at the website: the demo is the new version's.

A broken draft is deleted, fixed on `main` and released as the next patch version: a tag `v*` is never moved or
deleted (the rulesets of "Signing"). Both the dry run and the tag wait for the maintainer's approval of the
environment `release` in Actions ("Review deployments") before anything is signed.

### A fix release without main's new work

When `main` already holds work of the next version that is not ready, a fix release is cut from the last tag (first
used for 0.4.1, 2026-12-23):

1. `git worktree add ../fresher-X.Y.Z -b release/X.Y.Z vPREV`; the fix, then steps 1 to 4 above, are committed there.
2. Push the branch; CI runs on `release/**`, so the release's own commit passes CI before its tag.
3. Merge the branch into `main` with a merge commit (`git merge --no-ff release/X.Y.Z`), never a squash: the tag must be
   on a commit `main` holds. Push `main`.
4. Tag the release's commit, not the merge, and go on from step 9. Of the test cases by hand, those the fix touches are
   run, on the draft's image.

## The website

`https://getfresher.app` is built from `site/` by `npm run site:build` (`scripts/site.ts`; plan
[046](./plans/046-website/readme.md)) and uploaded by `.github/workflows/site.yml`: on a push to `main` that changes
what the site is built from, when a full release is published (a pre-release is skipped), and by hand from `main`
(Actions → Site → "Run workflow"). A release run builds from `main`, not from the tag. The build reads the latest
published release from GitHub's API and refuses one without exactly one `Fresher_<version>_universal.dmg` on its tag;
its `/download` page counts the visit and sends the browser on to that image, and the landing page shows its version
and the day it was published (`published_at`, "1 December 2026") under both download buttons, the number the app's
Settings → Updates is compared with (plan [050](./plans/050-updates-by-hand/readme.md)); a release without a well-formed
date is refused.
Each guide, `site/guides/<name>.html`, is published at `/guides/<name>/` with the counter: a how-to page for one
narrow question, in the order question, short answer, steps by hand, what not to delete, and Fresher only at the end.
Nothing on the site is edited by hand at a release.

- **Preview:** `npm run site:build` (it asks GitHub for the latest release; `-- --release <file.json>` reads a saved
  answer instead), then serve `dist/site/` (`python3 -m http.server -d dist/site`).
- **The counter:** GoatCounter, site code `getfresher`, set in `site/config.json`; the repository variable
  `GOATCOUNTER_CODE`, when set, stands in for it. The placeholder `GOATCOUNTER_CODE` in the file leaves the counter out.
- **The upload:** `lftp` (from `apt`) mirrors `dist/site/` into the site's folder over FTPS (the default: explicit
  TLS, the certificate checked against the system's CA list and the host name) or SFTP (the host key checked against
  `SITE_HOST_KEY`). Plain FTP is never used. It deletes in that folder what the site no longer has, so **a file put
  into the web root by hand is deleted by the next deploy**; only the hosting's `.htaccess`, `.user.ini`,
  `.well-known/` and `cgi-bin/` are left alone. Nothing outside the folder is touched.
- **The environment:** the job runs in the GitHub Environment `site`, which holds the hosting's secrets and lets only
  `main` and the release tags deploy (a published release runs on its tag). Set it up once:
  1. Settings → Environments → New environment, named `site`.
  2. Deployment branches and tags: "Selected branches and tags" → add the branch rule `main` and the tag rule
     `v*.*.*`: without the tag rule the deploy of a published release is refused before it starts (0.2.0's was).
  3. Add the environment secrets `SITE_HOST`, `SITE_USER` and `SITE_PASSWORD` there (and the optional settings below,
     as environment variables or secrets).
  4. Delete any repository-level secrets of the same names (Settings → Secrets and variables → Actions).

| Name               | Kind                 | Value                                                                                                                                   |
| ------------------ | -------------------- | --------------------------------------------------------------------------------------------------------------------------------------- |
| `SITE_HOST`        | secret               | the FTP or SFTP host; for FTPS exactly the name its certificate is issued for (such as `gooddev.ftp.tools`), or the TLS check fails     |
| `SITE_USER`        | secret               | the upload user, locked to the site's folder                                                                                            |
| `SITE_PASSWORD`    | secret               | its password (handed to lftp in the environment, never on a command line)                                                               |
| `SITE_PROTOCOL`    | variable (or secret) | optional: `ftps` (the default) or `sftp`                                                                                                |
| `SITE_PORT`        | variable (or secret) | optional: 21 for FTPS and 22 for SFTP by default                                                                                        |
| `SITE_PATH`        | variable (or secret) | optional: the site's folder as the upload user sees it, absolute; `/` by default                                                        |
| `SITE_HOST_KEY`    | secret               | SFTP only: the host key as a `known_hosts` line (`ssh-keyscan -p <port> <host>`, checked against the fingerprint the hosting publishes) |
| `GOATCOUNTER_CODE` | variable             | optional: stands in for `site/config.json`'s code                                                                                       |

## Homebrew

`brew install --cask alexsergey/tap/fresher` installs Fresher from the tap `AlexSergey/homebrew-tap` (plan
[049](./plans/049-homebrew-tap/readme.md)), a public repository with one cask, `Casks/fresher.rb`, its README and
its licence. `brew upgrade --cask fresher` takes a new version; `brew uninstall --cask fresher` removes the app, and
`brew uninstall --zap --cask fresher` also every folder Fresher or macOS keeps for it under `~/Library`, for the app
id and for 0.1.0's `io.github.alexsergey.fresher`. Nobody is ever told to install with `--no-quarantine`.

- **The cask is made here**, by `scripts/homebrew-cask.ts` from the version and the release's `SHA256SUMS`; its test
  pins the whole text, so a change to the cask is a change in this repository. The tap is never edited by hand except
  to repair it (below).
- **The job:** `.github/workflows/homebrew.yml` runs when a full release is published (a pre-release is skipped), and
  by hand from `main` (Actions → Homebrew → "Run workflow", with the version) for a release already published. Its
  `cask` job (macOS) checks that the tag is on `main` and that the release is published, downloads `SHA256SUMS`,
  writes the cask and runs `brew style` and `brew audit --cask --online` on it; its `publish` job pushes one commit
  `fresher X.Y.Z` to the tap. A tap that already holds the version is left alone.
- **The environment:** `publish` runs in the GitHub Environment `homebrew`, which holds the tap's deploy key and lets
  only `main` and the release tags deploy. Set it up once:
  1. Create the public repository `AlexSergey/homebrew-tap` with its README and licence.
  2. Make a key pair for it alone: `ssh-keygen -t ed25519 -N '' -C 'fresher release -> homebrew-tap' -f
     homebrew-tap-key`.
  3. In the tap: Settings → Deploy keys → Add deploy key, the public half `homebrew-tap-key.pub`, with "Allow write
     access".
  4. Here: Settings → Environments → New environment `homebrew`; deployment branches and tags: "Selected branches
     and tags" → the branch `main` and the tag pattern `v*.*.*` (a published release runs on its tag); the environment secret `HOMEBREW_TAP_KEY`, the whole private half `homebrew-tap-key`. Then
     delete both files from the disk.
  5. Actions → Homebrew → "Run workflow" on `main` with the published version.
- **When the job fails:** read its log. A failed check (the tag, the release, `brew style`, `brew audit`) is fixed
  here and the job run again by hand with the version. When the push itself fails, or the tap must be repaired by
  hand, write the cask locally from the release's own checksums and push it as the job would:

  ```bash
  gh release download vX.Y.Z --repo AlexSergey/fresher --pattern SHA256SUMS --dir /tmp/fresher-X.Y.Z
  git clone git@github.com:AlexSergey/homebrew-tap.git /tmp/homebrew-tap
  node scripts/homebrew-cask.ts X.Y.Z /tmp/fresher-X.Y.Z/SHA256SUMS > /tmp/homebrew-tap/Casks/fresher.rb
  cd /tmp/homebrew-tap && git commit -am "fresher X.Y.Z" && git push
  ```

  A lost or leaked deploy key is deleted from the tap's deploy keys and replaced as in steps 2 to 4.
