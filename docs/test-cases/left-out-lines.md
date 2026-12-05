# Left-out lines on a real Mac

Where the lines of what the modules leave out show: under "Found, but left out" on Scan, folded, never in a card or in
the details of a category that offers something; and no "0 bytes / 0 items" when nothing is offered. The autotests hold the screens with a mocked core; these cases check them
with a real scan, where a long list of left-out items is common.

## Setup

A release or development build (not sandbox mode) on a Mac with:

- Xcode installed, at least one project built (its build data is in `~/Library/Developer/Xcode/DerivedData`), and
  Xcode open for the whole run;
- several projects with `node_modules` changed within the days set in Settings for old projects (a fresh
  `npm install` in each is enough), and at least one project older than those days.

## Cases

### LO-01 Many left-out items are folded under Found, but left out

Scan. The old projects' packages have a card, and also a tile under "Found, but left out", after the groups, with one
line per reason, for example
"12 items left out (3.4 GB): It or its project changed within the days set in Settings, so it is kept. …", with a
chevron, and no item under it. Pressing the bar, or Tab to it then Enter, opens its items (name, path from `~`, size,
then "And N more items" past the largest ten) and turns the chevron; pressing again folds them. Nothing on the lines
can be selected. Open the card's Details: only the offered items, no left-out line. Leaving the screen and coming back
shows the lines folded again.

### LO-02 A category whose items are all left out shows no zeros

With Xcode open, scan. Xcode's build data has no card; it is under "Found, but left out" with its line folded, and its
items open from it. Open its Details: the header shows the name and the group, with no size and no "0 items"; a title
says "Nothing to clean here now", the text under it says "Everything found here was left out. The lines below say
why.", and the folded line is below it.

### LO-03 What Fresher cannot remove is in its own block

`rm -rf sandbox/cannot-remove && npm run dev:sandbox -- cannot-remove` (the Debug group is hidden there: only the
sandbox's files show). Scan. "Found, but left out" starts with the block "Fresher cannot remove these", in the
attention colour with a key icon. Its line "1 item (…): Fresher works with your account's rights …" opens to
`root-owned`'s `node_modules`, and "1 item (…): You locked these in Finder …" to `locked`'s; Show in Finder on each shows
the real folder in Finder. Nothing in the block can be ticked, no card counts them and "can be freed" leaves them out.
Select everything and clean: only `ordinary`'s `node_modules` goes to the Trash, with no "Nothing here can be removed".
On a real Mac, an item of the system's or another user's in a scanned place shows the same way, and its category's own
tile no longer has the "Some of it belongs to macOS or another user" line.
