import type { Sizes } from '../../ipc/bindings.generated';

import { addSizes, NO_SIZES } from '../../product/sum-sizes';

// At most this many lines of a section are in view for their size.
const AT_MOST = 5;

// The lines of a section in two parts, each the largest first: the ones in view and the ones behind the toggle.
export type Fold<Line extends SizedLine> = {
  // How many lines are behind the toggle, the large ones the core did not list too.
  readonly count: number;
  readonly folded: readonly Line[];
  // The size is a lower bound only because the core did not list every line: every listed one was read in full.
  readonly onlyUnlisted: boolean;
  readonly shown: readonly Line[];
  // What the folded lines take on the disk, a path counted once.
  readonly sizes: Sizes;
  // How many lines are under the smallest size: not listed, only counted.
  readonly small: number;
};

// A line with a size, as the fold judges it.
export type SizedLine = {
  // Where its bytes are, when it is about one path.
  readonly path: null | string;
  // In view whatever its size, and pushes no other line out: a row the user ticked.
  readonly pinned: boolean;
  readonly sizes: Sizes;
};

// Whether it takes nothing on the disk and that is known in full, as the core tells it (`Sizes::takes_nothing`): such
// a line is not counted and not drawn. An incomplete zero may hide something.
export const takesNothing = ({ allocated, completeness }: Sizes): boolean =>
  allocated === 0 && completeness === 'complete';

const isBelow = (path: string, outer: string): boolean => path.startsWith(outer.endsWith('/') ? outer : `${outer}/`);

// The folded lines' sizes added, but for a line whose path is at or below the path of another, in view or folded: that
// one's size holds its bytes. Of two folded lines about one path the first is added.
const sizesOf = (folded: readonly SizedLine[], shown: readonly SizedLine[]): Sizes => {
  const isHeld = ({ path }: SizedLine, index: number): boolean =>
    path !== null &&
    (shown.some((other) => other.path !== null && (other.path === path || isBelow(path, other.path))) ||
      folded.some(
        (other, at) => other.path !== null && (isBelow(path, other.path) || (other.path === path && at < index)),
      ));

  return folded.reduce((sum, line, index) => (isHeld(line, index) ? sum : addSizes(sum, line.sizes)), NO_SIZES);
};

// Splits a section's lines: in view are the five largest of at least `minSize` on the disk, pinned or not, and every
// pinned one past them, small ones too; the other large ones are folded, and the other small ones only counted. A line
// that takes nothing is in no part. `unlisted` is how many more large lines the core counted but did not list: they are
// in the number, and the size is then a lower bound.
export const foldLines = <Line extends SizedLine>(
  lines: readonly Line[],
  minSize: number,
  unlisted = 0,
): Fold<Line> => {
  const ordered = lines
    .filter(({ sizes }) => !takesNothing(sizes))
    .sort((a, b) => b.sizes.allocated - a.sizes.allocated);
  const isLarge = ({ sizes }: Line): boolean => sizes.allocated >= minSize;
  const largest = new Set(ordered.filter(isLarge).slice(0, AT_MOST));
  const inView = (line: Line): boolean => line.pinned || largest.has(line);
  const shown = ordered.filter(inView);
  const folded = ordered.filter((line) => isLarge(line) && !inView(line));
  const sizes = sizesOf(folded, shown);

  return {
    count: folded.length + unlisted,
    folded,
    onlyUnlisted: unlisted > 0 && sizes.completeness === 'complete',
    shown,
    sizes: unlisted > 0 ? addSizes(sizes, { ...NO_SIZES, completeness: 'partial' }) : sizes,
    small: ordered.length - shown.length - folded.length,
  };
};
