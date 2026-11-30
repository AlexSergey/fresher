# 049 — The Homebrew tap

**Status:** 🔨 in progress · **Version:** 0.2.0 · **Date:** 2026-11-30 · **Modules:** scripts, ci, site, docs

> Built and merged into `main` (`456a8284`); closes after the tap's first run (step 04).

Install Fresher with `brew install --cask alexsergey/tap/fresher`, and remove every trace of it with
`brew uninstall --zap --cask fresher`. The tap updates itself when a release is published. The design, its decisions
and the agent's calls: [`00-design.md`](./00-design.md). Built after [048](../048-signed-releases/readme.md) (a
signed, notarized image and the app id `app.getfresher.fresher`). Branch `feat/049-homebrew-tap`, squash-merged into
`main` once, when the steps are done.

## Steps

| #   | Step                                         | Status         | What                                                                                     |
| --- | -------------------------------------------- | -------------- | ---------------------------------------------------------------------------------------- |
| 01  | [The cask script](./01-cask-script.md)       | ✔️ done        | `scripts/homebrew-cask.ts` and its test, pinning the whole cask                          |
| 02  | [The workflow](./02-workflow.md)             | ✔️ done        | `.github/workflows/homebrew.yml`: check, write, `brew style` and `audit`, push to the tap |
| 03  | [The words](./03-words.md)                   | ✔️ done        | the README, the site, `release.md`, `quality.md`, `dependencies.md`, the deferred row    |
| 04  | [The tap and the check](./04-tap-and-check.md) | 🔨 in progress | by the user: the tap repository, the deploy key, the environment; a clean Mac's run      |

## Conclusions

Written when step 04 is done.
