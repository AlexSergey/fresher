# 064 — Design: a lighter Suggestions

**Status:** 🔨 in progress · **Version:** 0.5.0 · **Date:** 2026-12-14 · **Modules:** core, engine, app/tauri, app/ui, sandbox, e2e, docs

The intent, the goals and the non-goals are in [`readme.md`](./readme.md), approved on 2026-12-13. This file settles
what the draft left open.

## The numbers (core and engine)

- **The setting** `core.suggestions.min-size`, "Smallest suggestion to show", on the settings page of the scan beside Largest's: the
  choices of `core.largest.min-size` (10 MB, 50 MB, 100 MB, 500 MB, 1 GB), 100 MB by default, effect `Now`.
- **A zero line** is one whose sizes are `allocated == 0` and `complete`. An incomplete zero is unknown, not zero: it
  stays. Zero lines are dropped, before counting, from: needs-a-step counts, recent counts, held findings and the
  reasons of Only you (a reason's sum). Tools and holders are never dropped. A coverage step has no size by nature and
  is never a zero line.
- **A notable line** is one worth a look:

  | Section     | Notable                                                                  |
  | ----------- | ------------------------------------------------------------------------ |
  | `step`      | a count of at least the threshold (allocated), and every coverage step   |
  | `held-back` | a held finding or a recent count of at least the threshold (its own size)|
  | the others  | every line                                                               |

- `SuggestionTotal` and `SuggestionsTotal` gain `notable: u32`; `lines` and `sizes` keep their meaning (every line that
  is not a zero line, the small ones included). `Overview` gains `suggestions_min_size: ByteSize`, the threshold the
  engine used, so the interface splits its lines at the same figure and never reads the setting itself.
- `get_findings` with `set: held-back` leaves zero lines out, so its `total` agrees with the section.
- The scan's events and the left-out lines in a category's details do not change.

## The screen

- The sidebar's badge, the summary's title, the Clean up tile's title and the counts on the tabs show `notable`, so they
  agree with each other. The sizes stay the sums of everything. When lines are left but none is notable: no badge, and the
  summary and the tile say "Only small things" in place of a count.
- **Tabs** under "What you can do", one per section with a line, in the core's order, labelled "Needs a step", "Your
  tools", "Held back", "Only you", "Your data", with the count. The panel holds the section as it is drawn today, its full
  title, sentence and size included. One section alone has no tabs. The tab shown first is open, and stays open
  when an earlier section appears during a scan; coming back from a tool's Details opens "Your tools". When the open tab's
  section goes away, the first one opens. A new scan clears every section, so the first one it shows is then open, unless
  the tab the user opened comes back.
- **A new scan** forgets the last one's suggestions at once: no count, no summary and no tabs until its own come, and
  "Nothing else to do" only once the overview of that scan arrived.
- **The legend** of the summary: each row is a button that opens its tab and carries the tab's short name ("Held back",
  not "Held back for now"), so no title is cut in the narrowest window. It keeps the highlight on hover, and gets it on
  focus.
- **The fold** (Needs a step, Held back). Lines sorted by allocated size, the largest first. In view: the notable ones,
  five at most. Under them one toggle, "Show 12 more · 340 MB", that unfolds the rest in the same shape; unfolded it
  reads "Show less". No toggle when nothing is folded. When no line is in view: "Nothing here takes 100 MB or more."
  above the toggle.
  - Coverage steps come first, are never folded and do not count among the five.
  - A held row the user ticked is never folded, and does not push another out of view: the five places go by size alone,
    ticks ignored, and a ticked row outside them is added in view.
  - Held findings and recent counts share the five places, drawn as today: rows first, then the counts.
  - The size on the toggle is the sum of the folded lines, a path inside another folded or visible one counted once; it
    can exceed the section's size when an offered item lies inside a held folder, since the section leaves that item's
    bytes out. When the
    core holds more held findings than the page lists, the number counts them all and the size is marked incomplete ("+"); it does not say that files could not be read
    when every listed one was read in full.
- **An ignored category's lines** are not drawn, as the core does not count them, though the user has not opened Settings:
  the screen asks for the settings itself when a category is ignored, and draws no left-out line until they come.

## Open questions

None.

## Decisions

- 2026-12-14, the user: build it autonomously with the recommended decisions. So the tabs are taken without a separate
  round of mockups; the user judges the built screen in the walk.
- 2026-12-24, the user, in the walk of the sandbox (the tab said 6, the list showed 5 and "Show 4 more"): only the lines
  from the threshold on are listed, so the tab's count is the rows listed, and "Show more" holds only the large ones past
  the fifth. The small ones are not listed and add nothing to a size; a last line says how many there are and leads to
  the setting. A ticked row stays listed at any threshold. This replaces "The fold" above for the small lines.

## Agent's calls (to check)

The calls 1 to 5 of [`readme.md`](./readme.md), and:

6. One figure everywhere is the number of notable lines, not of all lines.
7. The interface compares a line's size with `Overview.suggestions_min_size`: the lines come from the scan's events and the
   threshold may change after the scan.
8. A zero line is judged by the size on the disk, and only when the size is complete.
9. The open tab is not remembered after leaving the screen, except on the way back from a tool's Details.
10. The legend's rows carry the tabs' short names; the full titles are in the panels. Full titles did not fit at 900 px.
11. The five places go by size alone, ticks ignored; a ticked row outside them is added in view. Ticking therefore
    never changes which other rows show.
12. Check again's asking state lives with the screen, not with the tab, so it survives a switch of tab; it ends when the
    user leaves the screen.
13. The toggle's size is the sum of the folded lines and can exceed the section's size when an offered item lies inside
    a held folder (the section leaves that item's bytes out). Rare, and kept as the design says.
14. The open tab stays when an earlier section appears, so nothing moves under the reader; a tab the user opened himself
    opens again when a new scan finds its section.
