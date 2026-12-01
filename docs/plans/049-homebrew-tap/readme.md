# 049 — The Homebrew tap

**Status:** ✔️ done · **Version:** 0.2.0 · **Date:** 2026-12-01 · **Modules:** scripts, ci, site, docs

> Built and merged into `main` (`456a8284`); closed on 2026-12-01 after the user's check on a clean account.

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
| 04  | [The tap and the check](./04-tap-and-check.md) | ✔️ done        | by the user: the tap repository, the deploy key, the environment; a clean Mac's run      |

## Conclusions

**Done on 2026-12-01, proven by the user's check.** The tap `AlexSergey/homebrew-tap` got `Casks/fresher.rb` for
0.2.0 from the workflow, with the checksum of the published image. Every agent's call was taken as designed.

**What was checked:**

- On a clean Mac account, `brew install --cask alexsergey/tap/fresher` installed the signed app and it opened with no
  warning.
- `brew uninstall --zap --cask fresher` left no folder of Fresher under `~/Library`.

**Learned:**

- Homebrew 7 calls the cask "unavailable" in a plain `brew info alexsergey/tap/fresher` until the tap is tapped; an
  install by the full name taps and trusts it.
- `brew upgrade` is proven with the next release; nothing in the plan waits on it.
