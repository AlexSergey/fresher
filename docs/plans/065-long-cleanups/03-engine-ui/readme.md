# 065/03 — The engine and the screen

**Status:** 🔨 in progress · **Version:** 0.5.0 · **Date:** 2026-12-23 · **Modules:** engine, app/ui

| #   | Step                                                        | Status      | Modules |
| --- | ----------------------------------------------------------- | ----------- | ------- |
| 01  | [The engine](./01-engine.md)                                | ✔️ done     | engine  |
| 02  | [The progress card, the result and the history](./02-ui.md) | ✔️ done     | app/ui  |

02 needs only 01/02's types; it may run beside 01 and the cleaner's steps.

## Conclusions

Built; the plan is not done until the user has seen the result ([the walk](../04-finish/readme.md#the-walk)). Where the
build differs from the first design, [`../00-design.md`](../00-design.md) says what was built.

- A removed-in-part item is held back until the size it spoils is replaced: a finding until a scan begins, a row of
  Largest or an app's part until a scan commits, so a cancelled scan does not free it. After a panic of the cleaner the
  item in hand is held back too.
- An uninstall stays possible: such a part counts as zero and partial, and growth is told from the size before. It can
  remove more than it shows ([known issue](../../../known-issues/app-uninstall-after-a-stopped-clean-shows-too-little.md)).
- What holds a removed item keeps its scan size ([known
  issue](../../../known-issues/core-what-holds-a-removed-item-keeps-its-scan-size.md)).
- History rows are one cut line, so the two outcome texts are short and the row shows no size. A result with only a
  part removed has a plain stop mark, not the green check mark.
- "Part of it is not counted" now reads "Not all of it is counted, so the real size may be bigger.": true for an
  unreadable file and for a part removed earlier.
- The progress line keeps its height (one to three lines by the card's width), measured in WebKit; no automated test
  holds it.
- Left as it is: after a put back a partly moved item says "Put back where it was." even if a part whose place in the
  Trash is not known was not returned (very rare); "Could not be fully removed." is also shown when nothing went.
