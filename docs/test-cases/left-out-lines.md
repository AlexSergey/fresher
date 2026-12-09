# Left-out lines on a real Mac

Where the lines of what the modules leave out show: on Suggestions, under "Needs a step from you" (an item waiting for a
step, such as an open app) and "Held back for now" (an item kept out by time), folded, never in a card or in the details
of a category that offers something; Clean up holds none of them; and no "0 bytes / 0 items" when nothing is offered.
The autotests hold the screens with a mocked core; these cases check them with a real scan, where a long list of
left-out items is common.

## Setup

A release or development build (not sandbox mode) on a Mac with:

- Xcode installed, at least one project built (its build data is in `~/Library/Developer/Xcode/DerivedData`), and
  Xcode open for the whole run;
- several projects with `node_modules` changed within the days set in Settings for old projects (a fresh
  `npm install` in each is enough), and at least one project older than those days.

## Cases

### LO-01 Many left-out items are folded on Suggestions

Scan. The old projects' packages have a card on Clean up, which has no left-out line; open **Suggestions**. "Needs a
step from you" and "Held back for now" show a tile for them, with one line per reason, for example
"12 items left out (3.4 GB): It or its project changed within the days set in Settings, so it is kept. …", with a
chevron, and no item under it. Pressing the bar, or Tab to it then Enter, opens its items (name, path from `~`, size,
then "And N more items" past the largest ten) and turns the chevron; pressing again folds them. In "Held back for now"
each item has a checkbox, unticked; elsewhere nothing on the lines can be selected. Open the card's Details on Clean up:
only the offered items, no left-out line. Leaving the screen and coming back shows the lines folded again.

### LO-02 A category whose items are all left out shows no zeros

With Xcode open, scan. Xcode's build data has no card on Clean up; its line is on Suggestions under "Needs a step from
you", naming Xcode as the app to quit, folded, and its items open from it. Open its category's details from there: the
header shows the name and the group, with no size and no "0 items"; a title says "Nothing to clean here now", the text
under it says "Everything found here was left out. The lines below say why.", and the folded line is below it.

### LO-03 What Fresher cannot remove is under "Only you can remove"

`rm -rf sandbox/cannot-remove && npm run dev:sandbox -- cannot-remove` (the Debug group is hidden there: only the
sandbox's files show). Scan, then open Suggestions. "Only you can remove" is one card in the attention colour, a row per
reason: "Needs an administrator" with a key icon and "Fresher works with your account's rights …", "1 item", opens to
`root-owned`'s `node_modules`; "Locked" with a lock icon and "You locked these in Finder …" to `locked`'s; Show in
Finder
on each shows the real folder in Finder. Nothing in the card can be ticked, Clean up no longer shows it, no card counts
them and "can be freed" leaves them out.
Select everything and clean: only `ordinary`'s `node_modules` goes to the Trash, with no "Nothing here can be removed".
On a real Mac, an item of the system's or another user's in a scanned place shows the same way, and its category's own
tile no longer has the "Some of it belongs to macOS or another user" line.
