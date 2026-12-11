import type { ScanStats } from '../ipc/bindings.generated';

/** The numbers of a scan whose timings do not matter to the test. */
export const noStats: ScanStats = {
  entries: 0,
  fallback: null,
  findings: 0,
  notScanned: 0,
  phases: { access: 0, commit: 0, modules: 0, total: 0, walk: 0 },
  unreadable: 0,
};
