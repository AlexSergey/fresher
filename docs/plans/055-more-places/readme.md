# 055 — More places: tools' caches, apps' caches, toolchains, runtimes

**Status:** 🔨 in progress (built and merged; closes after the user's walk) · **Version:** 0.3.0 · **Date:**
2026-12-03 · **Modules:** modules, testing, sandbox, app/ui, docs

Drafted on 2026-11-30; approved by the user on 2026-12-03 with every agent's call of the draft taken as recommended.
Designed on 2026-12-03 from a read of the code on `feat/055-more-places` and a read-only look at the developer's Mac
(plan 01). The design, the places found, the decisions and the agent's calls: [`00-design.md`](./00-design.md).

## Intent

Testers expect the many small places of a developer's Mac found ([many small places](../../ideas/many-small-places.md),
[.NET and NuGet](../../ideas/dotnet-nuget-packages.md)), and five deferred items are due after 0.2.0. Most of the work
is new rows in existing tables; no new module.

## Goal

Every candidate place checked on a real install becomes a row of an existing table, pinned in fixtures and a case file:
**Playwright's and Puppeteer's browsers** (one new category, "Browsers for automated tests"), **node-gyp's Node
headers** and **TypeScript's type downloads** (one finding per version), in `dev-caches`, all Low and
moved to the Trash; **Cursor's web-engine caches** in `app-caches`, emptied while Cursor is closed. Every candidate the
developer's Mac does not have stays deferred with the reason "not checked on a real install". Branch
`feat/055-more-places`, squash-merged into `main` once, when plan 05 is done ([`../../workflow.md`](../../workflow.md)).

## Plans

| #   | Plan                                                       | Status     | Depends on | What                                                                                      |
| --- | ---------------------------------------------------------- | ---------- | ---------- | ----------------------------------------------------------------------------------------- |
| 01  | [The places, checked](./01-places-checked/readme.md)       | ✔️ done    | —          | each candidate read on the developer's Mac; six found, the rest deferred                  |
| 02  | [Tools' caches](./02-tools-caches/readme.md)               | 🔨 built    | 01         | the `version` shape, the `install` way back, five `dev-caches` rows, fixtures, case files |
| 03  | [Apps' caches](./03-apps-caches/readme.md)                 | 🔨 built    | 01         | Cursor's row in `app-caches`, fixtures, case file                                         |
| 04  | [Toolchains, runtimes](./04-toolchains-runtimes/readme.md) | 🔒 closed   | 01         | nothing to build: none of pyenv, asdf, mise, volta, Colima, Podman on the Mac             |
| 05  | [Docs and walk](./05-docs-and-walk/readme.md)              | 🔨 built    | 02, 03     | the catalogue, deferred files, ideas, test cases, the sandbox walks                       |

02 and 03 are independent and can run in parallel; 05 last.

## Finish

The affected tests (`fresher-module-dev-caches`, `fresher-module-app-caches`, the sandbox autotest, the UI unit tests),
`npm run check:texts`, `npm run pre-push`; `npm run dev:sandbox -- dev-caches`, `-- dev-caches-unsigned` and
`-- app-caches-browsers`, walking each `EXPECTED.md`; `npm run dev` on the developer's Mac (a dry run): Playwright's,
Puppeteer's, node-gyp's and TypeScript's caches offered with their sizes and titles.

## Ideas and deferred items this touches

[Many small places](../../ideas/many-small-places.md), [.NET and NuGet](../../ideas/dotnet-nuget-packages.md) (caches
only), [unused toolchain versions](../../ideas/unused-toolchain-versions.md), [caches of installed
apps](../../ideas/installed-app-caches.md), [Developer Environment Cleaner](../../ideas/developer-environment-cleaner.md)
(Composer's cache); deferred [other toolchains](../../deferred/other-toolchain-versions.md),
[more places of apps' caches](../../deferred/installed-app-caches-more-places.md),
[Docker's other runtimes](../../deferred/docker-other-runtimes.md),
[more places of logs](../../deferred/logs-more-places.md) (unchanged, call 5); new deferred
[more tools' caches](../../deferred/dev-caches-more-tools.md).

## Decisions

The user, 2026-12-03 (translated): **work autonomously and take the recommended decisions** — the draft is approved
with every agent's call (1 to 5 below) as written.

## Agent's calls (to check)

The draft's, accepted with it:

1. **Only rows checked on a real install are built**; the rest stay deferred with their reason.
2. **Web-engine apps' caches only while the app is closed**, like the browsers'.
3. **pyenv, asdf, mise and volta at Medium**; SDKMAN, fnm, JDKs and the Android SDK stay deferred.
4. **`~/.nuget/packages` is not offered whole**: it is every project's restore source; only NuGet's caches.
5. **The logs' deferred parts wait**: an installed app's logs under its id need a change in `app-leftovers`' claim.

New, with the reasons in [`00-design.md`](./00-design.md), "Agent's calls":

6. Five rows are built, what the developer's Mac has (Puppeteer added: found beside Playwright).
7. No tool's own clean command; the Trash, as plan 018 chose.
8. Playwright and Puppeteer share "Browsers for automated tests", Low, whole, with a new way back `install`.
9. node-gyp and TypeScript offered one version folder per finding (a new name shape `version`).
10. Deno's sign was `dep_analysis_cache_v2`; superseded by call 17.
11. Cursor's row from a real install since removed; a wrong id only keeps; `CachedData` stays deferred.
12. Plan 04 closed: no toolchain manager or runtime of the draft on the Mac.
13. pnpm's store and Maven's repository stay never claimed: they need more than a row.
14. No new core e2e flow, no UI change but the test icon table.
15. Microsoft Teams stays out: a sandboxed app, its caches in its container.
16. All new categories Low, none Safe.
17. Deno is not built: its folder holds user data (`location_data/`, a KV store); deferred.

Differed from the design when built: two categories' names were shortened by `npm run check:texts` ("Headers for native
packages", "Types for your editor"); the reason text `dev-caches.finding.reason-install` came with the `install` way
back, in the shape's commit; Cursor's "not installed" negative is a separate test.

## Conclusions

**Built on 2026-12-03, autonomously with subagents, in parallel with plan 054; merged before the user's walk (the
user's word).** Six tasks, a whole-branch review and one fix wave; the pre-push checks pass.

**Waiting on the user:** the walk of MP-01 to MP-04 (`docs/test-cases/more-places.md`; the sandboxes `dev-caches`
and `app-caches-browsers`). Then the plan is closed here.

**Learned so far:**

- Only places present on the developer's Mac were built (call 1): most candidates of the draft were not installed
  there and stay deferred, named in their files.
- The final review found that Deno's folder holds scripts' data beside its caches; its row was dropped before the
  merge (call 17). A cache folder of a tool is offered whole only when nothing but the cache lives there.
