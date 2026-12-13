# When the signing certificate is revoked

**Since:** 2026-12-13

## Problem

If Apple revokes the Developer ID certificate, macOS can block Fresher as malware, both new downloads and copies already
installed. For a cleaner that asks for trust this is the worst message, and the app has no network to warn anyone.

## Direction

A short runbook in [`../release.md`](../release.md), written before it is needed:

- how to confirm it: `codesign --verify` and `spctl` on the published dmg and the app in it;
- find out why it was revoked before signing anything again;
- take the blocked download off the site, the release and the Homebrew tap;
- a new certificate, the release secrets replaced, a patch version signed and notarized, checked on another Mac;
- a notice on the site, the release page and a pinned issue: what happened, which versions, what to do.

Open questions:

- A check after each release and from time to time that the published dmg still passes: by hand, or a scheduled CI job?
