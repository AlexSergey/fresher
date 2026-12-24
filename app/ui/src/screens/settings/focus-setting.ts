const CONTROL = 'input, select, button, [tabindex]:not([tabindex="-1"])';

// Moves the focus to the control of the setting `key` and scrolls its row into view. False when its row is not
// on the page.
export const focusSetting = (key: string): boolean => {
  const row = document.querySelector(`[data-setting="${CSS.escape(key)}"]`);

  if (row === null) {
    return false;
  }

  row.scrollIntoView({ block: 'center' });
  row.querySelector<HTMLElement>(CONTROL)?.focus();

  return true;
};
