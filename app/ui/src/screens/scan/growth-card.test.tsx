import { fireEvent, render, screen, within } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import type { Growth } from '../../ipc/bindings.generated';

import { createNavigation, type Navigation, NavigationContext } from '../../state/navigation';
import { GROWTH, GROWTH_OF_A_FOLDER, GROWTH_OF_AN_APP_NOT_LISTED, ONLY_CLEANED } from '../../test/growth';
import { GrowthCard } from './growth-card';

const renderCard = (growth: Growth | null): { readonly container: HTMLElement; readonly navigation: Navigation } => {
  const navigation = createNavigation();
  const { container } = render(
    <NavigationContext value={navigation}>
      <GrowthCard growth={growth} />
    </NavigationContext>,
  );

  return { container, navigation };
};

const card = (): HTMLElement => screen.getByRole('region', { name: 'What grew since Dec 24, 2024' });

const bars = (): readonly HTMLElement[] => [
  // eslint-disable-next-line testing-library/no-node-access -- the bars are decoration, the number beside each says it
  ...card().querySelectorAll<HTMLElement>('[aria-hidden="true"] > [data-bar]'),
];

describe('GrowthCard', () => {
  describe('negative cases', () => {
    it('draws nothing without a growth', () => {
      const { container } = renderCard(null);

      expect(container).toBeEmptyDOMElement();
    });

    it('draws nothing when only a category grew', () => {
      const { container } = renderCard({ ...GROWTH, cleaned: 0, largest: [], macos: null, more: 0 });

      expect(container).toBeEmptyDOMElement();
    });

    it('draws one line and no card when something was only cleaned', () => {
      renderCard(ONLY_CLEANED);

      expect(screen.getByText('You cleaned 4 GB with Fresher since Dec 24, 2024.')).toBeInTheDocument();
      expect(screen.queryByRole('region')).toBeNull();
      expect(screen.queryByRole('list')).toBeNull();
    });

    it('offers no Open Apps when only folders grew', () => {
      renderCard(GROWTH_OF_A_FOLDER);

      expect(within(card()).getByText('Recordings')).toBeInTheDocument();
      expect(screen.queryByRole('button', { name: 'Open Apps' })).toBeNull();
    });

    it('offers no Open Apps when Apps has no row of the apps that grew', () => {
      renderCard(GROWTH_OF_AN_APP_NOT_LISTED);

      expect(within(card()).getByText('Photos')).toBeInTheDocument();
      expect(screen.queryByRole('button', { name: 'Open Apps' })).toBeNull();
    });

    it('says nothing of macOS when it was not updated', () => {
      renderCard({ ...GROWTH, macos: null });

      expect(card()).not.toHaveTextContent('macOS');
    });

    it('says nothing of more or of a cleanup when there is none', () => {
      renderCard(GROWTH_OF_A_FOLDER);

      expect(card()).not.toHaveTextContent(/and \d+ more/);
      expect(card()).not.toHaveTextContent('You cleaned');
    });
  });

  describe('positive cases', () => {
    it('names each app and folder with its growth, the largest first', () => {
      renderCard(GROWTH);

      const rows = within(card()).getAllByRole('listitem');

      expect(rows.map(({ textContent }) => textContent)).toStrictEqual([
        'RecorderApp data+3.1 GB',
        'RecordingsFolder in your home+1.7 GB',
        'Video StudioApp data+940 MB',
        'Interviews with every guest of the second season, uncut and unsortedFolder in your home+412 MB',
        'ChatApp data+120 MB',
      ]);
    });

    it("draws each growth against the largest one's, hidden from assistive technology", () => {
      renderCard({
        ...GROWTH,
        largest: [
          { by: 10_000_000_000, kind: 'app', listed: true, name: 'Recorder' },
          { by: 5_000_000_000, kind: 'folder', listed: false, name: 'Recordings' },
          { by: 100_000_000, kind: 'app', listed: true, name: 'Chat' },
        ],
      });

      expect(bars().map(({ style }) => style.width)).toStrictEqual(['100%', '50%', '2%']);
      expect(within(card()).queryByRole('progressbar')).toBeNull();
    });

    it('its rows are a list to assistive technology though they are drawn without markers', () => {
      renderCard(GROWTH);

      // WebKit drops the list's role with `list-style: none`, unless it is written.
      expect(within(card()).getByRole('list')).toHaveAttribute('role', 'list');
    });

    it('a name that may be cut has its full text as its title', () => {
      renderCard(GROWTH);

      const name = 'Interviews with every guest of the second season, uncut and unsorted';

      expect(screen.getByText(name)).toHaveAttribute('title', name);
    });

    it('counts the ones past five', () => {
      renderCard(GROWTH);

      expect(within(card()).getByText('and 2 more')).toBeInTheDocument();
    });

    it('names the macOS update', () => {
      renderCard(GROWTH);

      expect(
        within(card()).getByText('macOS was updated to 27.2 in between, so some of it may come from the update.'),
      ).toBeInTheDocument();
    });

    it('says what was cleaned', () => {
      renderCard(GROWTH);

      expect(within(card()).getByText('You cleaned 4 GB with Fresher since then.')).toBeInTheDocument();
    });

    it('Open Apps opens Apps', () => {
      const { navigation } = renderCard(GROWTH);

      fireEvent.click(within(card()).getByRole('button', { name: 'Open Apps' }));

      expect(navigation.getScreen()).toStrictEqual({ kind: 'apps' });
    });

    it('offers Open Apps when one of the apps that grew has a row there', () => {
      renderCard({ ...GROWTH, largest: [...GROWTH_OF_AN_APP_NOT_LISTED.largest, ...GROWTH.largest] });

      expect(within(card()).getByRole('button', { name: 'Open Apps' })).toBeInTheDocument();
    });
  });
});
