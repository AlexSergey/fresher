# Mockups

The approved mockups of the app's screens, one folder per release they are drawn for: `docs/mockups/<version>/`. A
plan that changes a screen links the mockup it builds from; a mockup changes only with the user's approval, and the
plan that approved it is named below.

The files are Design Component pages (`*.dc.html`): plain HTML with inline styles, drawn on a design canvas. They load
the canvas's `support.js`, so opened from the repository they show their markup but not every style; read them as the
reference for layout, colours, texts and sizes. The data in them is made up: names, paths and sizes are examples.

## 0.1.0

Approved on 2026-11-24 for [plan 042](../plans/042-plain-interface/readme.md) (the third round; the feedback that
shaped it: [`manual-testing/2026-11-24-feedback.md`](../manual-testing/2026-11-24-feedback.md)).

| File                                                           | Screen                                                                |
| -------------------------------------------------------------- | --------------------------------------------------------------------- |
| [`scan.dc.html`](./0.1.0/scan.dc.html)                         | Scan: the disk card with its ring, the separator, the tiles by group  |
| [`scanning.dc.html`](./0.1.0/scanning.dc.html)                 | Scan while scanning: the progress fills the logo's swoosh             |
| [`review.dc.html`](./0.1.0/review.dc.html)                     | Review: the summary card, one tile per category with its items        |
| [`category-details.dc.html`](./0.1.0/category-details.dc.html) | A category's details: three answers, the left-out line, the items     |
| [`settings.dc.html`](./0.1.0/settings.dc.html)                 | Settings: its own sidebar and tree, a module's page, the slider       |
| [`settings-search.dc.html`](./0.1.0/settings-search.dc.html)   | Settings: the search's results                                        |
| [`row-menu.dc.html`](./0.1.0/row-menu.dc.html)                 | A row's menu: the pointed item filled with the accent colour          |
| [`logo.dc.html`](./0.1.0/logo.dc.html)                         | The logo's three colour variants; A (graphite and iris) was chosen    |
| [`logo.svg`](./0.1.0/logo.svg)                                 | The chosen logo, the vector source of `assets/logo.png` and the icons |

## 0.2.0

`largest.dc.html` was approved on 2026-11-26 for [plan 044](../plans/044-largest-folders/readme.md), step
[03/01](../plans/044-largest-folders/03-ui/01-mockup.md). `apps-uninstall.dc.html` was drawn on 2026-11-27 for
[plan 045](../plans/045-uninstall-everything/readme.md), step
[03/01](../plans/045-uninstall-everything/03-ui/01-mockup.md), approved by the user on 2026-11-27. Each frame is drawn
in the app's dark theme, which binds, and, as a sketch, in a light one (the app has no light theme yet).

| File                                                       | Screen                                                                                                                                                                                                                                                                                    |
| ---------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`largest.dc.html`](./0.2.0/largest.dc.html)               | Largest: Files as today; Folders with its bar, tiles and rows; Browse, read-only                                                                                                                                                                                                          |
| [`apps-uninstall.dc.html`](./0.2.0/apps-uninstall.dc.html) | Apps: Uninstall… on a row, the two copies; the uninstall's confirmation with its choice and bar                                                                                                                                                                                           |
| File                                                       | Screen                                                                                                                                                                                                                                                                                    |
| --------------------------------------------               | --------------------------------------------------------------------------------                                                                                                                                                                                                          |
| [`largest.dc.html`](./0.2.0/largest.dc.html)               | Largest: Files as today; Folders with its bar, tiles and rows; Browse, read-only                                                                                                                                                                                                          |
| [`first-run.dc.html`](./0.2.0/first-run.dc.html)           | First run: Asking with tiles and text only, Waiting, Not yet, On; approved by the user on 2026-11-27 for [plan 047](../plans/047-first-run-onboarding/readme.md), step [02/01](../plans/047-first-run-onboarding/02-ui/01-mockup.md): the tiles form is built (text only stays a drawing) |
