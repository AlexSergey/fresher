import type { Diagnostics, LastScan } from '../ipc/bindings.generated';

import { accessStatus, FULL_COVERAGE } from './demo-scan';

// What `get_diagnostics` answers: shared by the unit tests and the stories of the Advanced page.

export const SCANNED: LastScan = {
  coverage: FULL_COVERAGE,
  finished: 1_735_689_600,
  kind: { kind: 'full' },
  outcome: { kind: 'completed' },
  scan: 1,
  settingsChanged: false,
  stats: {
    entries: 1_204_332,
    fallback: { 'journal-gap': 'wrapped' },
    findings: 41,
    notScanned: 3,
    phases: { access: 120, commit: 380, modules: 1_500, total: 11_500, walk: 9_400 },
    unreadable: 12,
  },
};

// A session before any scan: no problem, the log off.
export const BEFORE_A_SCAN: Diagnostics = {
  access: accessStatus([
    [{ kind: 'all-files' }, 'granted'],
    [{ kind: 'folder', value: 'desktop' }, 'not-asked'],
  ]),
  chip: 'apple-silicon',
  lastScan: null,
  log: { dropped: 0, lines: 0, recording: false },
  macos: '15.2',
  previousExit: { kind: 'clean' },
  problems: { dropped: 0, problems: [] },
};

// After a scan, with two problems, older ones dropped and the log on.
export const WITH_PROBLEMS: Diagnostics = {
  ...BEFORE_A_SCAN,
  lastScan: SCANNED,
  log: { dropped: 0, lines: 218, recording: true },
  previousExit: { kind: 'unexpected', recordedLog: false },
  problems: {
    dropped: 2,
    problems: [
      {
        at: 1_735_689_000,
        kind: { kind: 'module-failed', module: 'demo' },
        text: { args: { detail: { kind: 'text', value: 'exit status 1' } }, key: 'core.problem.module-failed' },
      },
      {
        at: 1_735_689_300,
        kind: { kind: 'scan-stopped' },
        text: { args: {}, key: 'core.problem.scan-stopped' },
      },
    ],
  },
};
