import type { Sizes } from '../ipc/bindings.generated';

// The largest byte count the UI holds exactly (2^53 - 1 bytes, 9 PB): a sum past it stays there, as the core's sums
// stay at their largest size.
export const LARGEST_SIZE = Number.MAX_SAFE_INTEGER;

// No byte, known in full: what a sum starts from.
export const NO_SIZES: Sizes = { allocated: 0, completeness: 'complete', logical: 0, reclaimable: 0 };

// From the strongest to the weakest, as the core orders them.
const COMPLETENESS_ORDER: readonly Sizes['completeness'][] = ['complete', 'partial', 'unknown'];

const weakest = (a: Sizes['completeness'], b: Sizes['completeness']): Sizes['completeness'] =>
  COMPLETENESS_ORDER.indexOf(a) >= COMPLETENESS_ORDER.indexOf(b) ? a : b;

// The core's rule: the bytes add up and stay at the largest size; the weakest completeness wins.
export const addSizes = (a: Sizes, b: Sizes): Sizes => ({
  allocated: Math.min(a.allocated + b.allocated, LARGEST_SIZE),
  completeness: weakest(a.completeness, b.completeness),
  logical: Math.min(a.logical + b.logical, LARGEST_SIZE),
  reclaimable: Math.min(a.reclaimable + b.reclaimable, LARGEST_SIZE),
});
