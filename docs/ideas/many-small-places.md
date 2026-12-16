# Many small places that add up

**Since:** 2026-11-26 · From the first tester's feedback on 0.1.0

**Plan:** [055](../plans/055-more-places/readme.md), for 0.3.0 (the user, 2026-11-30); built, waiting for the user's walk.

**Taken in part by plan [055](../plans/055-more-places/readme.md)** (built, 2026-12-03): four tools' rows, checked on the
developer's Mac: Playwright's and Puppeteer's browsers, node-gyp's headers and TypeScript's types, and Cursor's
caches. The rest is [deferred](../deferred/dev-caches-more-tools.md). Deno's caches were added on 2026-12-16
(`dev-caches.deno`: its three cache folders, never its scripts' data). Seen on the Mac and not built: Prisma's engines
(`~/.cache/prisma`, 132 MB) and RubyGems' cache (`~/.cache/gem`, 21 MB).

## Problem

Beyond the big categories, a developer's Mac has many small caches and leftovers, each a few hundred megabytes, that
add up to gigabytes: package managers' and tools' caches Fresher does not know yet. The tester expects them found.

## Direction

- Keep a list of candidate places, each checked on a real install before it becomes a row of a module's table, as
  the installed apps' caches do (plan 034's table): one row = one tool, its place, its kind, its danger level.
- Each row goes through the same bar as any category: a proven owner, regenerable, no "Other".
- Feedback from testers adds rows; a row nobody can check stays here.
- Candidates to check (2026-12-10): the caches of more AI code editors built on the same editor as Cursor
  (Windsurf, VS Code's own caches), as rows of the installed apps' cache table.
