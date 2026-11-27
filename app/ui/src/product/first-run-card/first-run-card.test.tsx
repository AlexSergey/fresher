import { fireEvent, render, screen, within } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';

import { FirstRunCard, type FirstRunCardProps, type FirstRunState } from './first-run-card';

type Callbacks = Omit<FirstRunCardProps, 'state'>;

const callbacks = (): Callbacks => ({
  onCheckAgain: vi.fn(),
  onContinue: vi.fn(),
  onOpenSettings: vi.fn(),
  onReopen: vi.fn(),
  onSkip: vi.fn(),
});

const showCard = (state: FirstRunState, given: Callbacks = callbacks()): Callbacks => {
  render(<FirstRunCard state={state} {...given} />);

  return given;
};

const press = (name: string): void => {
  fireEvent.click(screen.getByRole('button', { name }));
};

const buttonNames = (): readonly string[] => screen.getAllByRole('button').map((button) => button.textContent);

const STEPS = [
  'Find Fresher under Full Disk Access.',
  'Turn it on. If macOS offers to quit and reopen Fresher, let it.',
  'Come back and press Check again.',
];

const STATES: readonly FirstRunState[] = ['asking', 'waiting', 'not-yet', 'on'];

describe('FirstRunCard', () => {
  describe('negative cases', () => {
    it('Asking has no Check again and no Reopen Fresher', () => {
      showCard('asking');

      expect(screen.queryByRole('button', { name: 'Check again' })).toBeNull();
      expect(screen.queryByRole('button', { name: 'Reopen Fresher' })).toBeNull();
    });

    it('Waiting has no Reopen Fresher', () => {
      showCard('waiting');

      expect(screen.queryByRole('button', { name: 'Reopen Fresher' })).toBeNull();
      expect(screen.queryByRole('status')).toBeNull();
    });

    it('On has no Skip for now', () => {
      showCard('on');

      expect(screen.queryByRole('button', { name: 'Skip for now' })).toBeNull();
      expect(screen.queryByRole('button', { name: 'Open System Settings' })).toBeNull();
    });

    it('no action is the default', () => {
      for (const state of STATES) {
        const { unmount } = render(<FirstRunCard state={state} {...callbacks()} />);

        for (const button of screen.getAllByRole('button')) {
          expect(button).toHaveAttribute('type', 'button');
          expect(button).not.toHaveAttribute('autofocus');
        }
        expect(document.body).toHaveFocus();
        unmount();
      }
    });
  });

  describe('positive cases', () => {
    it('Asking shows its heading, its lead, the line about later and its two actions', () => {
      showCard('asking');

      expect(screen.getByRole('heading', { level: 1, name: 'Give Fresher Full Disk Access' })).toBeInTheDocument();
      expect(
        screen.getByText(
          'Fresher reads your disk only when you press Scan. To see every folder, even the ones macOS protects, ' +
            'turn on Full Disk Access.',
        ),
      ).toBeInTheDocument();
      expect(screen.getByText('You can turn it on later in Settings, Permissions.')).toBeInTheDocument();
      expect(buttonNames()).toStrictEqual(['Open System Settings', 'Skip for now']);
    });

    it('Asking lists the three promises as tiles', () => {
      showCard('asking');

      const tiles = within(screen.getByRole('list')).getAllByRole('listitem');

      expect(tiles.map((tile) => tile.textContent)).toStrictEqual([
        'Only names and sizesIt never reads what is inside your files.',
        'Nothing leaves your MacNo account, no upload, no background work.',
        'Nothing goes without youIt removes only what you confirm.',
      ]);
    });

    it('Waiting shows the steps in order and its three actions', () => {
      showCard('waiting');

      expect(screen.getByRole('heading', { level: 1, name: 'Turn on Fresher in the list' })).toBeInTheDocument();
      expect(
        within(screen.getByRole('list'))
          .getAllByRole('listitem')
          .map((step) => step.textContent),
      ).toStrictEqual(STEPS.map((step, index) => `${String(index + 1)}${step}`));
      expect(buttonNames()).toStrictEqual(['Check again', 'Open System Settings', 'Skip for now']);
    });

    it('Not yet shows the steps, says it is not on yet and offers Reopen Fresher first', () => {
      showCard('not-yet');

      expect(screen.getByRole('heading', { level: 1, name: 'Turn on Fresher in the list' })).toBeInTheDocument();
      expect(within(screen.getByRole('list')).getAllByRole('listitem')).toHaveLength(3);
      expect(
        screen.getByText('Not on yet. If you turned it on, Fresher sees it after it reopens.'),
      ).toBeInTheDocument();
      // The screen speaks the note through the app's live region: a region mounted with its text is not announced.
      expect(screen.queryByRole('status')).toBeNull();
      expect(buttonNames()).toStrictEqual(['Reopen Fresher', 'Check again', 'Skip for now']);
    });

    it('On says the permission is on and offers Continue only', () => {
      showCard('on');

      expect(screen.getByRole('heading', { level: 1, name: 'Full Disk Access is on' })).toBeInTheDocument();
      expect(
        screen.getByText('Fresher can see every folder. Nothing is read until you press Scan.'),
      ).toBeInTheDocument();
      expect(screen.queryByRole('list')).toBeNull();
      expect(buttonNames()).toStrictEqual(['Continue']);
    });

    it('the heading can take the focus', () => {
      showCard('asking');

      const heading = screen.getByRole('heading', { level: 1 });
      heading.focus();

      expect(heading).toHaveFocus();
    });

    it("Asking's buttons call their callbacks once", () => {
      const calls = showCard('asking');

      press('Open System Settings');
      press('Skip for now');

      expect(calls.onOpenSettings).toHaveBeenCalledOnce();
      expect(calls.onSkip).toHaveBeenCalledOnce();
      expect(calls.onContinue).not.toHaveBeenCalled();
    });

    it("Not yet's buttons call their callbacks once", () => {
      const calls = showCard('not-yet');

      press('Reopen Fresher');
      press('Check again');
      press('Skip for now');

      expect(calls.onReopen).toHaveBeenCalledOnce();
      expect(calls.onCheckAgain).toHaveBeenCalledOnce();
      expect(calls.onSkip).toHaveBeenCalledOnce();
      expect(calls.onOpenSettings).not.toHaveBeenCalled();
    });

    it("On's Continue calls its callback once", () => {
      const calls = showCard('on');

      press('Continue');

      expect(calls.onContinue).toHaveBeenCalledOnce();
      expect(calls.onSkip).not.toHaveBeenCalled();
    });
  });
});
