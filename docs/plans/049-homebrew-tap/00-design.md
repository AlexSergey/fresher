# 049 — The Homebrew tap: design

**Status:** ✅ approved · **Version:** 0.2.0 · **Date:** 2026-11-29 · **Modules:** scripts, ci, site, docs

Approved on 2026-11-30 as a one-file draft; this is that draft's design, unchanged, with the build's details under
"How it is built".

## Intent

The user, 2026-11-26 and 2026-11-29 (translated): install Fresher with Homebrew from the project's own tap; removing
it with `brew uninstall --zap` takes its data too, so nothing of Fresher is left. A separate "remove Fresher" button
in the app is not wanted for now.

## Goals

1. **The tap.** A public repository `AlexSergey/homebrew-tap` with one file, `Casks/fresher.rb`. Install:
   `brew install --cask alexsergey/tap/fresher`; update: `brew upgrade --cask fresher`.
2. **The cask** names the version, the image's SHA-256 and its address on GitHub Releases
   (`Fresher_<version>_universal.dmg`), `name "Fresher"`, a one-line `desc`, `homepage "https://getfresher.app"`,
   `depends_on macos: ">= :ventura"` (macOS 13, the app's minimum), `app "Fresher.app"`, and a `livecheck` on the
   latest GitHub release.
3. **`zap` removes everything Fresher writes**: `~/Library/Application Support/app.getfresher.fresher`, and the
   folders macOS may make for the app (`Caches`, `WebKit`, `Saved Application State`, `Preferences`, `HTTPStorages`
   under the same id). It also takes the 0.1.0 id's folders (`io.github.alexsergey.fresher`), so a tester who came
   from 0.1.0 is left with nothing. A plain `brew uninstall` removes only the app, as Homebrew expects.
4. **The release updates the tap by itself.** When a release is **published** (not when the draft is made: a person
   checks the draft first), a workflow job writes the cask from the release's version and the image's checksum (read
   from the release's `SHA256SUMS`, never computed from a second download) and commits it to the tap. Nothing is
   edited by hand at a release.
5. **The words.** The README's Install block gets the brew line (closes
   [`deferred/readme-at-release.md`](../../deferred/readme-at-release.md)); the site's install section shows it next
   to the download button; `docs/release.md` says what the job does and how to fix the tap by hand if it fails.

## Non-goals

- The official `homebrew/cask` repository: it asks for a known, used app; asked for later, when Fresher has an
  audience.
- A formula (build from source): Fresher is an app, a cask is the right kind.
- `--no-quarantine` is never suggested, anywhere (the same rule as removing the quarantine attribute).
- A "remove Fresher" button in the app.

## Design, in short

- **The cask is made by a script** in `scripts/` (TypeScript, tested): it takes the version and the checksum and
  prints the cask. Its test pins the whole text, so a change to the cask is a reviewed change in this repository. The
  tap repository holds only the output.
- **Write access to the tap** is a deploy key with write access to that one repository (no expiry, no access to
  anything else), its private half a secret `HOMEBREW_TAP_KEY` in a GitHub Environment `homebrew` limited to `main` and the tags `v*.*.*` (a published release runs on its tag),
  like `site`.
- **The job** (`release: published`, Linux): checks the tag is on `main`, reads `SHA256SUMS` from the published
  release, makes the cask, runs `brew style` and `brew audit --cask --online` on it in a macOS runner step before the
  commit, then pushes one commit `fresher <version>` to the tap. A run by hand (`workflow_dispatch` with a version)
  repeats it for a release that already exists.
- **The tap's first commit** (its README, its licence, the cask for the current version) is made by hand once, with
  the user, after 048's first signed release.

## How it is built

- **`scripts/homebrew-cask.ts`**: `node scripts/homebrew-cask.ts <version> <SHA256SUMS>` prints the cask. It reads
  the image's line from the release's `SHA256SUMS` (`shasum -a 256` output) and refuses a version that is not
  `MAJOR.MINOR.PATCH`, a file without exactly one line for `Fresher_<version>_universal.dmg`, or a checksum that is
  not 64 hex digits. The `url` interpolates `#{version}` and carries `verified:` (its host is not the homepage's), the
  `zap` list is sorted, as `brew style` wants. The minimum macOS is written `depends_on macos: :ventura`: current
  Homebrew means "Ventura or later" by it and refuses the older `">= :ventura"` form.
- **`.github/workflows/homebrew.yml`**, two jobs, so the macOS job never holds the key:
  - `cask` (macOS, `contents: read`): checks out `main` with its history, reads the version (the release's tag, or
    the run's input), checks the tag is on `main`, that the release is published and not a pre-release, downloads its
    `SHA256SUMS` with `gh`, runs the script's tests, writes the cask, then `brew style` and `brew audit --cask
    --online` on it inside a throwaway local tap (`brew tap-new --no-git`, trusted by name where Homebrew asks for trust); the
    cask is kept as an artifact.
  - `publish` (Linux, environment `homebrew`, no token): clones the tap over SSH with the deploy key, GitHub's host
    key pinned, writes `Casks/fresher.rb`, and pushes one commit `fresher <version>`; nothing to commit is a success.
- **Homebrew** is the macOS runner's own, unpinned, like `lftp` on the site's runner: it only checks the text.

## Files

`scripts/homebrew-cask.ts` (+ test), `.github/workflows/homebrew.yml`, `README.md`, `site/index.html`,
`docs/release.md` ("Homebrew"), `docs/dependencies.md` (Homebrew in CI), `docs/deferred/readme-at-release.md`
(removed) and its row, `docs/architecture/` if it lists the workflows. In the tap: `Casks/fresher.rb`, `README.md`,
`LICENSE`.

## Finish

- The script's tests; `npm run pre-push`.
- On a clean Mac account: `brew install --cask alexsergey/tap/fresher` → the app opens with no warning; `brew upgrade`
  after the next release; `brew uninstall --zap --cask fresher` → no folder of Fresher is left under `~/Library`.

## Open questions

None.

## Decisions

The user, 2026-11-29 (translated): **do the Homebrew `zap`** for a complete removal; drop the "how to remove Fresher
completely" section; no in-app removal button for now.

The user, 2026-11-30 (translated): build the drafts now, for release 0.2.0 today; the draft is approved as written,
the agent's calls included.

## Agent's calls (to check)

1. **A tap of our own now, the official `homebrew/cask` later.**
2. **The tap updates on a published release, not on the tag**, so a draft that fails its check never reaches brew.
3. **A deploy key, not a personal access token**: write access to one repository and nothing else, and no expiry to
   forget.
4. **`zap` also takes the 0.1.0 id's folders.**
5. **The cask text is generated and pinned by a test here**, not edited in the tap.
