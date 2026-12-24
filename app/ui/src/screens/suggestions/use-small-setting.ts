import { useNavigation } from '../../state/navigation';

// Opens Settings on "Smallest suggestion to show", which says what Suggestions leaves out as small.
export const useSmallSetting = (): (() => void) => {
  const { navigate } = useNavigation();

  return () => {
    navigate({ focus: 'core.suggestions.min-size', kind: 'settings', page: { kind: 'scan' } });
  };
};
