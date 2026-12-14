# 064/02 — The screen

**Status:** ✔️ done · **Version:** 0.5.0 · **Date:** 2026-12-14 · **Modules:** app/ui

| #   | Step                                                   | Status      | Modules |
| --- | ------------------------------------------------------ | ----------- | ------- |
| 01  | [The tabs, the legend and the counts](./01-tabs.md)    | ✔️ done | app/ui  |
| 02  | [The fold](./02-fold.md)                               | ✔️ done | app/ui  |

02 after 01 (same screen).

## Conclusions

**Built on 2026-12-14** on `feat/064-lighter-suggestions` (merged before the walk; the user has not walked it yet).

- Tabs (`design/layout/tabs`, Largest's component) hold the sections, each with the count of its notable lines; one
  section alone has no tabs. The legend's rows are buttons that open their tab and carry the tabs' short names; a row
  highlights its arc on hover and on focus. The sidebar's badge, the summary, the Clean up tile and the tabs read
  `notable`. When lines are left and none is notable, the summary and the Clean up tile say "Only small things"; the
  sidebar shows no badge, and a tab its name alone.
- The fold (`fold.ts`, `fold-toggle.tsx`) for Needs a step and Held back: the five largest lines at or over
  `Overview.suggestionsMinSize` in view, the rest under "Show 12 more · 340 MB". Coverage steps come first and are never
  folded. The five places go by size alone, ticks ignored; a ticked row outside them is added in view, so ticking moves
  no other row. Findings and recent counts share the five places.
- Check again's asking state lives with the screen, so a switch of tab does not lose it. The held list stays through an
  overview change, with its rows and its fold, until the newer list arrives.
- Found in review and fixed: the legend cut its titles at 900 px (short names, tighter columns); the "asking" state was
  lost on a tab switch; the held section unmounted on any overview change.
- Found in the final review and fixed: the last scan's numbers stayed beside an empty panel after Scan again, and
  "Nothing else to do" could flash when a scan ended; an ignored category's lines showed until Settings were opened; the
  open tab jumped when an earlier section appeared; the "+" of lines that were only not listed said that files could not
  be read.
- The toggle's size is the sum of the folded lines, so it can exceed the section's size when an offered item lies inside a
  held folder (the section leaves that item's bytes out). Accepted, as the design says; it is rare.
- Left for the walk: how the five tabs, the legend and the fold look and feel on real data.
