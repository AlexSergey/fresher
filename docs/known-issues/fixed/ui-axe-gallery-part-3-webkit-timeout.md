# The accessibility gallery test times out at times in WebKit

**Status:** fixed (the virtual list never takes more height than the window shows) · **Updated:** 2026-12-15

## Symptom

`npm run test:e2e:ui` at times fails one test, only in the `webkit` project: `e2e/axe.spec.ts`, "every story of the
gallery, part 3", on its timeout, under load (the whole e2e run at once). It passes alone. Raising the timeout from 40
seconds to 4 minutes did not help: on CI (2026-12-14) the test still ran out of time, waiting for the story
`VirtualList/hundred-thousand-middle` to show.

## Cause

A defect of the virtual list, not of the test. The list's viewport takes `height: 100%` of its frame; when the list
mounts before the stylesheet applies (WebKit may run the module script first, more often under load), the frame has no
height yet and the viewport grows as tall as its spacer: 100,000 rows of 44 px. The list measured that height and
rendered every row, and the WebKit page spun at full CPU, its memory growing by gigabytes, until the test timed out.
Delaying the stylesheet by two seconds made the hang happen every time; a list of ten rows never hung.

## What was tried

The list takes the measured height only up to `window.innerHeight` (`shownHeight` in `virtual-list.tsx`): no viewport
shows more rows than the window does. A unit test renders a viewport as tall as every row and expects only the rows the
window shows. After the change, the story with its stylesheet delayed and 40 parallel runs of both 100,000-row stories
passed in WebKit; before it, 32 of the 40 hung.

## Options left

None needed.
