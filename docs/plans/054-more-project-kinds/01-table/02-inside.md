# 054/01/02 — A file inside the folder

**Status:** 🔨 built, closes after the user's walk · **Version:** 0.3.0 · **Date:** 2026-12-03 · **Modules:** modules, testing, sandbox,
e2e

`table.rs`: `RawRow.inside: Option<String>` (`#[serde(default)]`), `Row.inside`, refused as
`ArtifactsError::BadInside { kind, folder }` when empty, not a single name, `.`, `..` or `CACHEDIR.TAG`.
`artifacts.toml`: `.venv` and `venv` get `inside = "pyvenv.cfg"`; the header names the field. `lib.rs`: after the
`FolderName` interests, one `MarkerFile` (`Claim::Item`) per distinct `inside` name of the table, sorted;
`on_match` hands `Gathered` the match with what the interest was. `gathered.rs`: the folders matched by name, and per
folder the inside names its listing holds. `decide_group`: an artifact is matched when its name was matched and, for
a row with `inside`, its folder holds that file.

Fixtures: every `.venv/x` of `fixtures/homes/stale-projects-*.toml`, `fixtures/homes/stale-projects-flow.toml` and
`fixtures/sandboxes/stale-projects.toml` is renamed `.venv/pyvenv.cfg` (same size: the golden reports stay).

Tests first, negative first: each bad `inside` is refused; a `.venv` matched by name without `pyvenv.cfg` is not
claimed; a `pyvenv.cfg` in a folder not named as a row is not claimed. Positive: the shipped table reads; the
interests are the names, then `pyvenv.cfg`; a `.venv` holding `pyvenv.cfg` of a stale project is offered at Medium.
Checks: `cargo nextest run -p fresher-module-stale-projects -p fresher-e2e --test stale_projects`,
`npm run sandbox:test`, clippy, fmt.

## As built

Commit `af6e6650`.

- The `inside` file is learned from one `MarkerFile` interest per distinct name; `Gathered` keeps, per folder matched by name, the inside names its listing holds.
- `.venv` and `venv` need `pyvenv.cfg`: fewer Python environments are offered than in 0.2.0, said in the changelog.

- Final review (2026-12-03, calls 23 and 24): PHP's `vendor` row requires `autoload.php`; a folder several of a project's kinds name is claimed only when every such row's file is inside it (`rows` replaces `row`; the first row gives the category and the command).
