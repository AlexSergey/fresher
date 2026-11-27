import { describe, expect, it } from 'vitest';

import { type OnboardingAction, reduceOnboarding } from './onboarding';

const DUE: OnboardingAction = { type: 'onboarding-loaded', view: { due: true } };
const NOT_DUE: OnboardingAction = { type: 'onboarding-loaded', view: { due: false } };

describe('the first-run screen state', () => {
  describe('negative cases', () => {
    it('a failed ask hides the screen', () => {
      expect(reduceOnboarding('loading', { type: 'onboarding-failed' })).toBe('hidden');
    });

    it('an answered first run hides it', () => {
      expect(reduceOnboarding('shown', { type: 'onboarding-answered' })).toBe('hidden');
    });

    it('not due hides it', () => {
      expect(reduceOnboarding('loading', NOT_DUE)).toBe('hidden');
    });
  });

  describe('positive cases', () => {
    it('due shows it', () => {
      expect(reduceOnboarding('loading', DUE)).toBe('shown');
    });

    it('answering hides it and stays hidden after another load', () => {
      const answered = reduceOnboarding(reduceOnboarding('loading', DUE), { type: 'onboarding-answered' });

      expect(answered).toBe('hidden');
      expect(reduceOnboarding(answered, DUE)).toBe('hidden');
    });
  });
});
