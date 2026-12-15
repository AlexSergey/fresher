import { render, screen, within } from '@testing-library/react';
import { beforeEach, describe, expect, it } from 'vitest';

import { setCoreDictionary } from '../../i18n';
import { setMotion } from '../../test/animation';
import { HISTORY, HISTORY_DICTIONARY } from '../../test/history';
import { Findings } from './findings';

beforeEach(async () => {
  setCoreDictionary(HISTORY_DICTIONARY);
  await setMotion('off');
});

describe('Findings', () => {
  describe('negative cases', () => {
    it('shows nothing, not even the heading, without a finding', () => {
      const { container } = render(<Findings findings={[]} />);

      expect(container).toBeEmptyDOMElement();
      expect(screen.queryByText('Look at what keeps growing')).toBeNull();
    });
  });

  describe('positive cases', () => {
    it("lists each finding in the core's order under its heading and line", () => {
      render(<Findings findings={HISTORY.findings} />);
      const section = screen.getByRole('region', { name: 'Look at what keeps growing' });

      expect(
        within(section).getByText('Fresher found these in your scans. It only tells you: nothing is removed.'),
      ).toBeInTheDocument();
      expect(within(section).getAllByRole('article')).toHaveLength(3);
      expect(
        within(within(section).getByRole('list'))
          .getAllByRole('heading', { level: 3 })
          .map(({ textContent }) => textContent),
      ).toEqual(['Example caches', 'Recorder', 'Example mail']);
    });
  });
});
