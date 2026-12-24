import type { KeyboardEvent } from 'react';

// Up and Down move the focus to the item before or after the focused one, stopping at the ends; they open nothing, and
// Tab still reaches every item. The items are the `data-nav-item` elements inside the element that handles the key.
export const moveFocusWithArrows = (event: KeyboardEvent<HTMLElement>): void => {
  const step = event.key === 'ArrowDown' ? 1 : event.key === 'ArrowUp' ? -1 : 0;

  if (step === 0 || event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) {
    return;
  }

  const items = [...event.currentTarget.querySelectorAll<HTMLElement>('[data-nav-item]')];
  const focused = items.findIndex((item) => item === event.target);

  if (focused === -1) {
    return;
  }

  // The list does not scroll under the focus, at its ends too.
  event.preventDefault();
  items[focused + step]?.focus();
};
