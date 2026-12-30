# More tools' caches

**Agreed:** 2026-12-03, by the agent under the user's delegation of 2026-12-03 (plan 055, the draft's call 1 and
calls 6, 7 and 13; to check) · **Due at:** when a tester's or the developer's Mac with the tool can be read, one row per
tool

## What is postponed

Plan [055](../plans/055-more-places/readme.md) added the rows of `modules/dev-caches/tools.toml` it could check on the
developer's Mac (Playwright, Puppeteer, node-gyp, TypeScript). The draft's other candidates were **not checked
on a real install**: none of them was on that Mac on 2026-12-03. Their places below are the tools' documented
defaults, not yet seen. uv left the list on 2026-12-16 (`dev-caches.uv`, checked with uv 0.12.13 and 0.13.15). Deno
left it on 2026-12-16 (`dev-caches.deno`, checked with Deno 2.9.8): only its three cache folders are offered, never its
scripts' saved data. Poetry left it on 2026-12-23 (`dev-caches.poetry`, its layout checked with Poetry 1.8.5 and 2.5.3
on Linux, its place on macOS with 2.5.3): only `cache` and `artifacts` are offered, never `virtualenvs`. Bun
left it on 2026-12-30 (`dev-caches.bun`, its layout checked with Bun 1.4.5 on Linux, its place on macOS from its
documentation): only `install/cache` is offered, never the program or the global packages.

| Tool     | Documented place                                                                                | What doing it needs                                                                                                                                                                                         |
| -------- | ----------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| pnpm     | `~/Library/pnpm/store`                                                                          | not a plain cache: its files are hard-linked into projects' `node_modules`, so removing it frees little while projects use it; only `pnpm store prune` knows what is unused. A design of its own, not a row |
| Composer | `~/Library/Caches/composer`, `~/.composer/cache`, `COMPOSER_CACHE_DIR`                          | a real install's place and sign ([idea](../ideas/developer-environment-cleaner.md))                                                                                                                         |
| Maven    | `~/.m2/repository`                                                                              | not a plain cache: it also holds what `mvn install` put there, which no download brings back. Stays a "never claimed" negative of plan 018's case file                                                      |
| NuGet    | `~/.nuget/packages`; the HTTP and plugins caches as `dotnet nuget locals all --list` names them | a real install's places; only the HTTP and plugins caches, never `packages` whole (plan 055, the draft's call 4; [idea](../ideas/dotnet-nuget-packages.md))                                                 |
| ESLint   | `.eslintcache` in a project                                                                     | a project's file, not a place under the home: with the project kinds ([idea](../ideas/more-project-kinds.md)), if at all                                                                                    |
| Bazel    | `~/Library/Caches/bazel` (9+); `/private/var/tmp/_bazel_<user>` (8 and older)                   | asked about by a user, 2026-12-28; see "Bazel" below                                                                                                                                                        |

**Bazel** (added 2026-12-28, approved by the user): a user named its C++ object files as what takes the most space on
their Mac. The places are from Bazel's documentation and source, not yet seen on a real install.
That user has Bazel 9 through bazelisk; their main problem is slow Time Machine backups
([idea](../ideas/time-machine-exclusion.md)).

- Start with Bazel 9 and newer, whose output is in the user's caches folder (`$XDG_CACHE_HOME/bazel` if that is set).
- Bazel 8 and older write to `/private/var/tmp`, which is protected and never walked
  ([deletion safety](../restrictions/deletion-safety.md)). Offering it needs a separate decision of the user.
- The output is built again, but a big C++ project can take hours: probably not Safe, and not offered while Bazel runs.
- To check on a real install: the layout and its sign, folder permissions, the move to the Trash and put back.

**The tools' own clean commands** (`pnpm store prune`, `uv cache clean`, `dotnet nuget locals all --clear`) are
postponed too (plan 055, call 7): `dev-caches` moves to the Trash, so put back works and a permanent delete stays the
user's choice. A row through `Removal::ToolCommand` would need the CLI's place (no app bundle), an access capability
for it, and a delete that cannot be put back.

## What doing it needs

For each tool: a read-only look at a real install (`ls`, `du`; nothing opened), the sign the tool writes, a row of
`tools.toml` with its comment of what was seen, its category and texts, fixture homes and case-file cases, as plan 055
did.
