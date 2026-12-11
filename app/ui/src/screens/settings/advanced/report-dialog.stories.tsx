import type { JSX } from 'react';

import { stories as storiesOf } from '../../../gallery/story';
import { ReportDialogView } from './report-dialog';

const ignore = (): void => undefined;

const LEFT_OUT = `# Fresher report

## This Mac
- Fresher 0.4.0 (release)
- macOS 15.2, Apple silicon

## The last scan
- Found 12.4 GB in 9 categories
- Folders left out: 0

## Recent problems
- module-failed (demo)`;

const IN_HOME = `${LEFT_OUT}

## Folders
- ~/Projects/app/node_modules
- ~/Library/Caches/com.example.app`;

const shown = (inHome: boolean): (() => JSX.Element) =>
  function Story(): JSX.Element {
    return (
      <ReportDialogView
        error={null}
        onClose={ignore}
        onPaths={ignore}
        onSave={ignore}
        open
        paths={inHome ? 'in-home' : 'left-out'}
        preview={{ fileName: 'fresher-report.txt', id: 1, text: inHome ? IN_HOME : LEFT_OUT }}
        saving={false}
      />
    );
  };

export const stories = storiesOf('ReportDialog', {
  'paths-in': { render: shown(true), width: 1052 },
  'paths-left-out': { render: shown(false), width: 1052 },
});
