# Packages of old projects

**Danger level:** Low · **Rule:** none (the module's code, `modules/stale-projects`) · **Since:** 0.1.0

**Example:** `node_modules` of a project you have not changed in a year

## What it is

The packages a Node.js project installed into its `node_modules` folder, in projects you have not changed for a long time. Made by your package manager or test runner (npm, Yarn, Composer, Mix, tox, nox).

## Where it lives

Beside a project's marker file: `node_modules` of a project with a `package.json`; `vendor` of a PHP project with a `composer.lock`, only with Composer's `autoload.php` inside; `deps` of an Elixir project with a `mix.exs`; `.tox` and `.nox` of a Python project (`pyproject.toml`, `setup.py` or `requirements.txt`).

## What happens if you remove it

They go to the Trash. Your code stays; installing the project's packages again (`npm install`) brings them back. They come back only when you install the packages again.

## How the app decides

The module `stale-projects` (code with a data table, `modules/stale-projects/artifacts.toml`). It never runs git, cargo, npm or any tool and never follows a link. Projects in `~/Library`, the apps folders, an app bundle, a hidden folder of the home (`~/.cargo`, `~/.config`) and the home itself are not looked at. A project inside another (a monorepo) is decided with its outermost project, as one group named by the outermost: the group's last activity is the newest of its projects' own, so a commit in a nested repository keeps the whole group, and a project of it that could not be dated keeps the group from being offered. The last activity is the newest change time of the project's folders (its artifact folders and `.git` left out) and of its git branches' folder; it does not see a file edited in place, which changes no folder's time, and a project whose artifact was removed by hand looks active, because removing it changed the project's folder. A project that could not be read in full is left out, never offered, and so is an artifact that could not be read in full or dated. The time is asked last: a project that changed within the days of the setting `Offer projects unchanged for` (30 to 3650, 365 by default) is active and its artifacts are held back as recent, and so is an artifact of a stale project that itself changed within those days (a package installed into it last week). A held-back artifact is shown on Suggestions at High, in no total and in no plan of the whole category, and goes only when you tick it there; one whose time is in the future is only left out as recent. A project older than that is stale and its artifacts are **offered**, except one that is itself a project's folder, which is never claimed. The folders go to the Trash. A PHP project is known by its `composer.lock` only: a `composer.json` alone is not a project here, and a `vendor` without its `autoload.php` is not claimed. A folder holding a `.git` anywhere inside (a package cloned from its repository) is never claimed. Framework output such as `dist` or `.next`, and the Node tools' caches such as `.turbo` and `.parcel-cache`, are never offered (the user's decision of 2026-11-19).
