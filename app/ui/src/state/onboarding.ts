import type { OnboardingView } from '../ipc/bindings.generated';

export type OnboardingAction =
  // The first-run screen was answered: Skip for now, Continue or Open System Settings.
  | { readonly type: 'onboarding-answered' }
  // The ask at start failed: the screen never blocks the app.
  | { readonly type: 'onboarding-failed' }
  | { readonly type: 'onboarding-loaded'; readonly view: OnboardingView };

// Whether the first-run screen shows: `loading` until the core answered `get_onboarding` at start.
export type OnboardingState = 'hidden' | 'loading' | 'shown';

// The core's answer settles the ask at start only: once answered, the screen never comes back.
export const reduceOnboarding = (state: OnboardingState, action: OnboardingAction): OnboardingState => {
  switch (action.type) {
    case 'onboarding-answered':
      return 'hidden';
    case 'onboarding-failed':
      return state === 'loading' ? 'hidden' : state;
    case 'onboarding-loaded':
      if (state !== 'loading') {
        return state;
      }

      return action.view.due ? 'shown' : 'hidden';
  }
};
