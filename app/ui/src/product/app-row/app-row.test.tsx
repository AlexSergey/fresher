import { fireEvent, render, screen } from '@testing-library/react';
import { beforeEach, describe, expect, it, vi } from 'vitest';

import { setCoreDictionary } from '../../i18n';
import { APPS_DICTIONARY, MANAGED, TWIN_CARRIER, TWIN_OLDER, VIDEO_STUDIO } from '../../test/apps-list';
import { GROWN_APP } from '../../test/growth';
import { AppRow } from './app-row';

beforeEach(() => {
  setCoreDictionary(APPS_DICTIONARY);
});

describe('AppRow', () => {
  describe('negative cases', () => {
    it('shows no breakdown until it is opened', () => {
      render(<AppRow onOpen={vi.fn()} summary={VIDEO_STUDIO} />);

      expect(screen.getByRole('button', { name: 'What it takes' })).toHaveAttribute('aria-expanded', 'false');
      expect(screen.queryByText('Caches')).not.toBeInTheDocument();
    });

    it('shows the reason of a not-offered app', () => {
      render(<AppRow onOpen={vi.fn()} summary={MANAGED} />);

      expect(screen.getByText(/Homebrew installed this app/u)).toBeVisible();
    });

    it('has no growth line without one', () => {
      render(<AppRow onOpen={vi.fn()} summary={VIDEO_STUDIO} />);

      expect(screen.queryByText(/grew/u)).not.toBeInTheDocument();
    });

    it('an app listed once has no mark', () => {
      render(<AppRow onOpen={vi.fn()} summary={VIDEO_STUDIO} />);

      expect(screen.getByRole('listitem')).not.toHaveAttribute('data-copy');
      expect(screen.queryByText(/copies|old version|Another copy/u)).not.toBeInTheDocument();
    });

    it('says nothing of a reason for an offered app', () => {
      render(<AppRow onOpen={vi.fn()} summary={VIDEO_STUDIO} />);

      expect(screen.queryByText(/installed this app/u)).not.toBeInTheDocument();
    });

    it('opening the breakdown does not open the page', () => {
      const onOpen = vi.fn();
      render(<AppRow onOpen={onOpen} summary={VIDEO_STUDIO} />);

      fireEvent.click(screen.getByRole('button', { name: 'What it takes' }));

      expect(onOpen).not.toHaveBeenCalled();
    });

    it('a not-offered row has no Uninstall button', () => {
      render(<AppRow onOpen={vi.fn()} onUninstall={vi.fn()} summary={MANAGED} />);

      expect(screen.queryByRole('button', { name: /^Uninstall/u })).not.toBeInTheDocument();
    });

    it("pressing Uninstall does not open the app's page", () => {
      const onOpen = vi.fn();
      const onUninstall = vi.fn();
      render(<AppRow onOpen={onOpen} onUninstall={onUninstall} summary={VIDEO_STUDIO} />);

      fireEvent.click(screen.getByRole('button', { name: 'Uninstall Video Studio…' }));

      expect(onUninstall).toHaveBeenCalledOnce();
      expect(onOpen).not.toHaveBeenCalled();
    });
  });

  describe('positive cases', () => {
    it('says by how much its data grew', () => {
      render(<AppRow onOpen={vi.fn()} summary={GROWN_APP} />);

      const line = screen.getByText('Its data grew by 940 MB since Dec 24, 2024');
      expect(screen.getByRole('button', { name: /^Video Studio/u })).toContainElement(line);
    });

    it('an older copy is marked as maybe an old version, in the warning tone, set in', () => {
      render(<AppRow onOpen={vi.fn()} summary={TWIN_OLDER} />);

      expect(screen.getByText('Maybe an old version')).toHaveAttribute('data-tone', 'warning');
      expect(screen.getByRole('listitem')).toHaveAttribute('data-copy', 'true');
    });

    it('the copy macOS opens says how many copies there are, quietly', () => {
      render(<AppRow onOpen={vi.fn()} summary={TWIN_CARRIER} />);

      expect(screen.getByText('2 copies')).toHaveAttribute('data-tone', 'neutral');
      expect(screen.getByRole('listitem')).not.toHaveAttribute('data-copy');
    });

    it("shows the size and the core's sentence", () => {
      render(<AppRow onOpen={vi.fn()} summary={VIDEO_STUDIO} />);

      expect(screen.getByText('Video Studio')).toBeVisible();
      expect(screen.getByText('Video Studio takes 4 GB.')).toBeVisible();
      expect(screen.getAllByText('4 GB').length).toBeGreaterThan(0);
    });

    it('lists the parts by kind when it is opened', () => {
      render(<AppRow onOpen={vi.fn()} summary={VIDEO_STUDIO} />);

      fireEvent.click(screen.getByRole('button', { name: 'What it takes' }));

      expect(screen.getByText('Caches')).toBeVisible();
      expect(screen.getByText('Files it keeps for you')).toBeVisible();
    });

    it('opens the page on a click of its name, lines and size', () => {
      const onOpen = vi.fn();
      render(<AppRow onOpen={onOpen} summary={VIDEO_STUDIO} />);

      fireEvent.click(screen.getByRole('button', { name: /^Video Studio/u }));

      expect(onOpen).toHaveBeenCalledOnce();
    });

    it('an offered row has an Uninstall button that names the app', () => {
      render(<AppRow onOpen={vi.fn()} onUninstall={vi.fn()} summary={VIDEO_STUDIO} />);

      const button = screen.getByRole('button', { name: 'Uninstall Video Studio…' });
      expect(button).toHaveTextContent('Uninstall…');
      expect(screen.getByRole('button', { name: /^Video Studio/u })).not.toContainElement(button);
    });

    it("an older copy shows the core's line and its own size", () => {
      render(<AppRow onOpen={vi.fn()} onUninstall={vi.fn()} summary={TWIN_OLDER} />);

      expect(screen.getByText('An older copy of Editor 26.2. Its settings are shared and stay.')).toBeVisible();
      expect(screen.getAllByText('1.1 GB').length).toBeGreaterThan(0);
      expect(screen.getByRole('button', { name: 'Uninstall Editor…' })).toBeVisible();
    });
  });
});
