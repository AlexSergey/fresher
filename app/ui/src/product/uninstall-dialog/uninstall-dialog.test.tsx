import { fireEvent, render, screen, within } from '@testing-library/react';
import { type JSX, useState } from 'react';
import { afterEach, beforeEach, describe, expect, it, type Mock, vi } from 'vitest';

import type { AppDetail, CleanupPlanView, UninstallChoice } from '../../ipc/bindings.generated';

import { setCoreDictionary } from '../../i18n';
import { setMotion } from '../../test/animation';
import {
  TWIN_CARRIER_DETAIL,
  TWIN_OLDER_DETAIL,
  uninstallPlanOf,
  uninstallRefusedPlanOf,
  VIDEO_STUDIO_DETAIL,
} from '../../test/app-detail';
import { APPS_DICTIONARY } from '../../test/apps-list';
import { CLEANUP_DICTIONARY } from '../../test/cleanup-plan';
import { FINDING_DICTIONARY } from '../../test/finding-fixtures';
import { UninstallDialog } from './uninstall-dialog';

const HOME = '/Users/someone';

const AGENT = `${HOME}/Library/LaunchAgents/com.example.editor.helper.plist`;

const TRASH = 'Yes, move to the Trash';

type Callbacks = {
  readonly onCancel: Mock<() => void>;
  readonly onChoose: Mock<(choice: UninstallChoice) => void>;
  readonly onConfirm: Mock<(plan: CleanupPlanView, highRiskUnderstood: boolean) => void>;
};

const callbacks = (): Callbacks => ({ onCancel: vi.fn(), onChoose: vi.fn(), onConfirm: vi.fn() });

type Shown = { readonly chosen: UninstallChoice; readonly plan: CleanupPlanView | null };

// The dialog of `detail` showing `plan` for `chosen`.
const show = (
  detail: AppDetail,
  chosen: UninstallChoice,
  plan: CleanupPlanView | null,
  calls: Callbacks = callbacks(),
): Callbacks => {
  render(
    <UninstallDialog
      choices={detail.choices}
      chosen={chosen}
      home={HOME}
      onCancel={calls.onCancel}
      onChoose={calls.onChoose}
      onConfirm={calls.onConfirm}
      open
      plan={plan}
    />,
  );

  return calls;
};

// An owner that asks again on a switch, as `useUninstall` does: the list waits until `answer` is pressed.
const Owner = ({ calls, detail }: { readonly calls: Callbacks; readonly detail: AppDetail }): JSX.Element => {
  const [shown, setShown] = useState<Shown>(() => ({
    chosen: 'keep-data',
    plan: uninstallPlanOf(detail, 'keep-data', 1),
  }));

  return (
    <>
      <button
        onClick={() => {
          setShown({ chosen: shown.chosen, plan: uninstallPlanOf(detail, shown.chosen, 2) });
        }}
        type="button"
      >
        answer
      </button>
      <UninstallDialog
        choices={detail.choices}
        chosen={shown.chosen}
        onCancel={calls.onCancel}
        onChoose={(choice) => {
          calls.onChoose(choice);
          setShown({ chosen: choice, plan: null });
        }}
        onConfirm={calls.onConfirm}
        open
        plan={shown.plan}
      />
    </>
  );
};

const dialog = (): HTMLElement => screen.getByRole('dialog');

const trash = (): HTMLElement => within(dialog()).getByRole('button', { name: TRASH });

beforeEach(async () => {
  await setMotion('off');
  setCoreDictionary({ ...FINDING_DICTIONARY, ...CLEANUP_DICTIONARY, ...APPS_DICTIONARY });
});

afterEach(async () => {
  await setMotion(null);
});

describe('UninstallDialog', () => {
  describe('negative cases', () => {
    it('shows no choice control for one choice', () => {
      show(TWIN_OLDER_DETAIL, 'keep-data', uninstallPlanOf(TWIN_OLDER_DETAIL, 'keep-data'));

      expect(within(dialog()).queryByRole('radiogroup')).toBeNull();
      expect(within(dialog()).queryByRole('radio')).toBeNull();
      expect(within(dialog()).getByRole('heading', { name: 'Remove this copy' })).toBeVisible();
      expect(within(dialog()).getByText(/Moves only this copy to the Trash/u)).toBeVisible();
    });

    it('disables Confirm while the list is read', () => {
      const { onConfirm } = show(VIDEO_STUDIO_DETAIL, 'everything', null);

      expect(within(dialog()).getByRole('status')).toHaveTextContent('Reading the list.');
      expect(trash()).toBeDisabled();
      expect(within(dialog()).queryByRole('checkbox')).toBeNull();
      expect(within(dialog()).queryByRole('img')).toBeNull();
      fireEvent.click(trash());
      expect(onConfirm).not.toHaveBeenCalled();
    });

    it('sends nothing when cancelled', () => {
      const { onCancel, onChoose, onConfirm } = show(
        VIDEO_STUDIO_DETAIL,
        'keep-data',
        uninstallPlanOf(VIDEO_STUDIO_DETAIL, 'keep-data'),
      );

      fireEvent.click(within(dialog()).getByRole('button', { name: 'Cancel' }));

      expect(onCancel).toHaveBeenCalledOnce();
      expect(onConfirm).not.toHaveBeenCalled();
      expect(onChoose).not.toHaveBeenCalled();
    });

    it('never confirms a plan of another choice than the one shown', () => {
      const calls = callbacks();
      render(<Owner calls={calls} detail={VIDEO_STUDIO_DETAIL} />);

      fireEvent.click(within(dialog()).getByRole('radio', { name: /everything it left/u }));
      fireEvent.click(trash());
      expect(calls.onConfirm).not.toHaveBeenCalled();

      fireEvent.click(screen.getByRole('button', { hidden: true, name: 'answer' }));
      fireEvent.click(within(dialog()).getByRole('checkbox', { name: /only copy of my data/u }));
      fireEvent.click(trash());

      expect(calls.onConfirm.mock.calls).toStrictEqual([[uninstallPlanOf(VIDEO_STUDIO_DETAIL, 'everything', 2), true]]);
    });

    it('asks nothing again when the chosen choice is pressed', () => {
      const { onChoose } = show(VIDEO_STUDIO_DETAIL, 'keep-data', uninstallPlanOf(VIDEO_STUDIO_DETAIL, 'keep-data'));

      fireEvent.click(within(dialog()).getByRole('radio', { name: /keep its settings and data/u }));

      expect(onChoose).not.toHaveBeenCalled();
    });
  });

  describe('positive cases', () => {
    it('shows both choices with the High mark on everything', () => {
      show(VIDEO_STUDIO_DETAIL, 'keep-data', uninstallPlanOf(VIDEO_STUDIO_DETAIL, 'keep-data'));

      const keepData = within(dialog()).getByRole('radio', { name: /keep its settings and data/u });
      const everything = within(dialog()).getByRole('radio', { name: /everything it left/u });
      expect(within(dialog()).getByRole('heading', { name: 'Choose what goes, then confirm' })).toBeVisible();
      expect(keepData).toBeChecked();
      expect(everything).not.toBeChecked();
      expect(within(everything).getByText('High')).toBeVisible();
      expect(within(keepData).getByText('Medium')).toBeVisible();
    });

    it('lists the other copy among the files of everything', () => {
      show(TWIN_CARRIER_DETAIL, 'everything', uninstallPlanOf(TWIN_CARRIER_DETAIL, 'everything'));

      const files = within(dialog()).getByRole('list', { name: 'The other files that go with Editor' });
      const [first] = within(files).getAllByRole('listitem');
      expect(first).toHaveTextContent(`${HOME}/Applications/Editor.app`);
    });

    it('names the refused part of a left-out item', () => {
      show(TWIN_CARRIER_DETAIL, 'keep-data', uninstallRefusedPlanOf(TWIN_CARRIER_DETAIL, 'keep-data', AGENT));

      const leftOut = within(dialog()).getByRole('region', { name: 'These will not be removed' });
      expect(
        within(leftOut).getByText(
          /Only an administrator can remove this\..*\(~\/Library\/LaunchAgents\/com\.example\.editor\.helper\.plist\)$/u,
        ),
      ).toBeVisible();
    });

    it('prepares the other choice on a switch', () => {
      const { onChoose } = show(VIDEO_STUDIO_DETAIL, 'keep-data', uninstallPlanOf(VIDEO_STUDIO_DETAIL, 'keep-data'));

      fireEvent.click(within(dialog()).getByRole('radio', { name: /everything it left/u }));
      fireEvent.keyDown(within(dialog()).getByRole('radio', { name: /keep its settings and data/u }), {
        key: 'ArrowRight',
      });

      expect(onChoose.mock.calls).toStrictEqual([['everything'], ['everything']]);
    });

    it("draws the bar of the chosen choice's parts", () => {
      show(TWIN_CARRIER_DETAIL, 'everything', uninstallPlanOf(TWIN_CARRIER_DETAIL, 'everything'));

      const bar = within(dialog()).getByRole('img');
      expect(bar.getAttribute('aria-label')).toMatch(
        /^In all: Files it keeps for you .+, The app .+, Another copy of the app .+, Caches .+, .+, 4 more .+$/u,
      );
      const legend = within(dialog())
        .getAllByRole('list')
        .find((list) => list.contains(within(list).queryByText('4 more')));
      expect(legend).toBeDefined();
      expect(within(legend as HTMLElement).getAllByRole('listitem')).toHaveLength(6);
    });

    it('offers only Cancel when every item is left out', () => {
      show(TWIN_CARRIER_DETAIL, 'keep-data', uninstallRefusedPlanOf(TWIN_CARRIER_DETAIL, 'keep-data', AGENT));

      expect(within(dialog()).getByRole('heading', { name: 'Choose what goes, then confirm' })).toBeVisible();
      expect(within(dialog()).getAllByRole('radio')).toHaveLength(2);
      expect(within(dialog()).getByText('Nothing here can be removed')).toBeVisible();
      expect(within(dialog()).queryByRole('button', { name: TRASH })).toBeNull();
      expect(within(dialog()).queryByRole('button', { name: 'Back to Review' })).toBeNull();
      expect(within(dialog()).getByRole('button', { name: 'Cancel' })).toBeVisible();
    });
  });
});
