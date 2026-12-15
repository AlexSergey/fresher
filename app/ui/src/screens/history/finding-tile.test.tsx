import { render, screen, within } from '@testing-library/react';
import { beforeEach, describe, expect, it } from 'vitest';

import type { HistoryFinding } from '../../ipc/bindings.generated';

import { setCoreDictionary } from '../../i18n';
import { setMotion } from '../../test/animation';
import { HISTORY, HISTORY_DICTIONARY } from '../../test/history';
import { FindingTile } from './finding-tile';

const findingAt = (index: number): HistoryFinding => {
  const found = HISTORY.findings[index];

  if (found === undefined) {
    throw new Error(`The sample history has no finding ${String(index)}`);
  }

  return found;
};

const caches = findingAt(0);
const recorder = findingAt(1);
const mail = findingAt(2);
const folder: HistoryFinding = { ...recorder, subject: { kind: 'folder', name: 'Renders' } };

const tile = (finding: HistoryFinding): HTMLElement => {
  render(<FindingTile finding={finding} />);

  return screen.getByRole('article');
};

beforeEach(async () => {
  setCoreDictionary(HISTORY_DICTIONARY);
  await setMotion('off');
});

describe('FindingTile', () => {
  describe('negative cases', () => {
    it('has no cleaned line for a run that keeps growing', () => {
      tile(caches);

      expect(screen.queryByText(/You cleaned/u)).toBeNull();
    });

    it('has no kind line for a category', () => {
      tile(caches);

      expect(screen.queryByText('App data')).toBeNull();
      expect(screen.queryByText('Folder in your home')).toBeNull();
    });

    it('is not a button and has no link', () => {
      tile(mail);

      expect(screen.queryByRole('button')).toBeNull();
      expect(screen.queryByRole('link')).toBeNull();
    });
  });

  describe('positive cases', () => {
    it("names a category by the dictionary in its danger level's tone", () => {
      const article = tile(caches);

      expect(screen.getByRole('article', { name: 'Example caches' })).toBe(article);
      expect(article).toHaveAttribute('data-level', 'safe');
    });

    it('names an app and a folder with their kind', () => {
      render(
        <>
          <FindingTile finding={recorder} />
          <FindingTile finding={folder} />
        </>,
      );
      const app = screen.getByRole('article', { name: 'Recorder' });
      const home = screen.getByRole('article', { name: 'Renders' });

      expect(within(app).getByText('App data')).toBeInTheDocument();
      expect(within(home).getByText('Folder in your home')).toBeInTheDocument();
      expect(app).not.toHaveAttribute('data-level');
      expect(home).not.toHaveAttribute('data-level');
    });

    it('says how many scans it grew at', () => {
      tile(caches);

      expect(screen.getByText('Grew at each of your last 6 scans')).toBeInTheDocument();
    });

    it('says what was cleaned and when for a category that came back', () => {
      tile(mail);

      expect(screen.getByText('Growing again after a cleanup')).toBeInTheDocument();
      expect(screen.getByText('You cleaned 2.5 GB of it on Feb 9, 2025.')).toBeInTheDocument();
      expect(screen.queryByText(/Grew at each/u)).toBeNull();
    });

    it('says how much more since when and about how much a day', () => {
      tile(caches);

      expect(screen.getByText('4.2 GB more since Jan 1, 2025')).toBeInTheDocument();
      expect(screen.getByText('About 93.3 MB a day')).toBeInTheDocument();
    });
  });
});
