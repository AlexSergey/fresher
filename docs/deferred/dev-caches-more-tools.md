# More tools' caches

**Agreed:** 2026-12-03, by the agent under the user's delegation of 2026-12-03 (plan 055, the draft's call 1 and
calls 6, 7 and 13; to check) · **Due at:** when a tester's or the developer's Mac with the tool can be read, one row per
tool

## What is postponed

Plan [055](../plans/055-more-places/readme.md) added the rows of `modules/dev-caches/tools.toml` it could check on the
developer's Mac (Playwright, Puppeteer, node-gyp, TypeScript). The draft's other candidates were **not checked
on a real install**: none of them was on that Mac on 2026-12-03. Their places below are the tools' documented
defaults, not yet seen.

| Tool     | Documented place                                                                                | What doing it needs                                                                                                                                                                                         |
| -------- | ----------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| pnpm     | `~/Library/pnpm/store`                                                                          | not a plain cache: its files are hard-linked into projects' `node_modules`, so removing it frees little while projects use it; only `pnpm store prune` knows what is unused. A design of its own, not a row |
| Bun      | `~/.bun/install/cache`                                                                          | a real install's layout and sign                                                                                                                                                                            |
| uv       | `~/.cache/uv` (or `~/Library/Caches/uv`)                                                        | which place a real install uses on macOS, its sign (`CACHEDIR.TAG`?)                                                                                                                                        |
| Poetry   | `~/Library/Caches/pypoetry`                                                                     | a real install's layout; its `virtualenvs/` are environments, never a cache, and must stay out                                                                                                              |
| Composer | `~/Library/Caches/composer`, `~/.composer/cache`, `COMPOSER_CACHE_DIR`                          | a real install's place and sign ([idea](../ideas/developer-environment-cleaner.md))                                                                                                                         |
| Maven    | `~/.m2/repository`                                                                              | not a plain cache: it also holds what `mvn install` put there, which no download brings back. Stays a "never claimed" negative of plan 018's case file                                                      |
| NuGet    | `~/.nuget/packages`; the HTTP and plugins caches as `dotnet nuget locals all --list` names them | a real install's places; only the HTTP and plugins caches, never `packages` whole (plan 055, the draft's call 4; [idea](../ideas/dotnet-nuget-packages.md))                                                 |
| Deno     | `~/Library/Caches/deno` (`DENO_DIR`), `~/.deno`                                                 | seen, not built: `DENO_DIR` also holds `location_data/` (scripts' localStorage) and maybe a KV store, user data; needs a "must not hold" sign                                                               |
| ESLint   | `.eslintcache` in a project                                                                     | a project's file, not a place under the home: with the project kinds ([idea](../ideas/more-project-kinds.md)), if at all                                                                                    |

**The tools' own clean commands** (`pnpm store prune`, `uv cache clean`, `dotnet nuget locals all --clear`) are
postponed too (plan 055, call 7): `dev-caches` moves to the Trash, so put back works and a permanent delete stays the
user's choice. A row through `Removal::ToolCommand` would need the CLI's place (no app bundle), an access capability
for it, and a delete that cannot be put back.

## What doing it needs

For each tool: a read-only look at a real install (`ls`, `du`; nothing opened), the sign the tool writes, a row of
`tools.toml` with its comment of what was seen, its category and texts, fixture homes and case-file cases, as plan 055
did.
