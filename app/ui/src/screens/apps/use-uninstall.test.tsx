import { renderHook } from '@testing-library/react';
import { type JSX, type ReactNode } from 'react';
import { describe, expect, it, vi } from 'vitest';

import { mockCore, sampleAgreementAnswers } from '../../ipc/mock';
import { createNavigation, type Navigation, NavigationContext } from '../../state/navigation';
import { CoreContext, type CoreStore, createCoreStore } from '../../state/store';
import { uninstallPlanOf, VIDEO_STUDIO_DETAIL } from '../../test/app-detail';
import { type Uninstall, useUninstall } from './use-uninstall';

const APP = VIDEO_STUDIO_DETAIL.summary.app;

// The store showing the keep-data plan numbered `plan` for the app.
const showing = (plan: number): CoreStore => {
  const store = createCoreStore();
  store.dispatch({ app: APP, choice: 'keep-data', origin: 'uninstall', request: 7, type: 'cleanup-preparing' });
  store.dispatch({
    plan: uninstallPlanOf(VIDEO_STUDIO_DETAIL, 'keep-data', plan),
    request: 7,
    type: 'cleanup-prepared',
  });

  return store;
};

const renderUninstall = (store: CoreStore, navigation: Navigation): Uninstall => {
  const wrapper = ({ children }: { readonly children: ReactNode }): JSX.Element => (
    <CoreContext value={store}>
      <NavigationContext value={navigation}>{children}</NavigationContext>
    </CoreContext>
  );

  return renderHook(() => useUninstall(APP), { wrapper }).result.current;
};

describe('useUninstall', () => {
  describe('negative cases', () => {
    it('confirms nothing when the plan passed is not the one the store shows', () => {
      const confirmCleanup = vi.fn(() => 1);
      mockCore({ ...sampleAgreementAnswers, confirmCleanup });
      const store = showing(2);
      const navigation = createNavigation();

      renderUninstall(store, navigation).confirm(uninstallPlanOf(VIDEO_STUDIO_DETAIL, 'keep-data', 1), false);

      expect(confirmCleanup).not.toHaveBeenCalled();
      expect(store.getState().cleanup).toMatchObject({ kind: 'confirming' });
      expect(navigation.getScreen()).not.toStrictEqual({ kind: 'review' });
    });
  });

  describe('positive cases', () => {
    it('confirms the plan the store shows and goes to Review', () => {
      const confirmCleanup = vi.fn(() => 1);
      mockCore({ ...sampleAgreementAnswers, confirmCleanup });
      const store = showing(2);
      const navigation = createNavigation();

      renderUninstall(store, navigation).confirm(uninstallPlanOf(VIDEO_STUDIO_DETAIL, 'keep-data', 2), false);

      expect(confirmCleanup).toHaveBeenCalledOnce();
      expect(navigation.getScreen()).toStrictEqual({ kind: 'review' });
    });
  });
});
