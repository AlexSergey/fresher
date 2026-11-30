# 049/04 — The tap and the check

**Status:** 🔨 in progress · **Version:** 0.2.0 · **Date:** 2026-11-30 · **Modules:** ci, docs

By the user, once, after 048's first signed release; the commands are in [`../../release.md`](../../release.md),
"Homebrew".

1. The public repository `AlexSergey/homebrew-tap` with its README and licence (the files prepared outside the
   repository).
2. An ed25519 deploy key with write access to it; its private half the secret `HOMEBREW_TAP_KEY` of the environment
   `homebrew`, limited to `main` and the tags `v*.*.*`. Done 2026-11-30 (repository, key, environment, secret).
3. Actions → Homebrew → "Run workflow" on `main` with the published version: the tap gets `Casks/fresher.rb`.
4. On a clean Mac account: `brew install --cask alexsergey/tap/fresher` → the app opens with no warning;
   `brew uninstall --zap --cask fresher` → no folder of Fresher is left under `~/Library`; `brew upgrade` after the
   next release.

## Done when

The four are done and the plan's conclusions are written.
