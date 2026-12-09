import type { JSX } from 'react';

import { Button } from '../../design/primitives/button/button';
import { t } from '../../i18n';
import { unexplainedFolders } from '../../state/access';
import { useNavigation } from '../../state/navigation';
import { useCoverageSteps } from '../permission/coverage-notices';
import { useCoverage } from '../permission/use-access';
import styles from './partial-line.module.css';

// What the last scan did not see, in one line: when a permission opens it, the line points to Suggestions, where each
// step is (Open Suggestions, left out when `withButton` is false: the suggestions tile below has its own); when only
// folders no permission opens were missed, it says so and promises nothing. Nothing before a scan, during one, or for
// a complete coverage.
export const PartialLine = ({ withButton }: { readonly withButton: boolean }): JSX.Element | null => {
  const navigation = useNavigation();
  const steps = useCoverageSteps().length;
  const unexplained = unexplainedFolders(useCoverage());

  if (steps > 0) {
    return (
      <p className={styles.line}>
        <span>{t('ui.screen.scan.partial')}</span>
        {withButton ? (
          <Button
            onClick={() => {
              navigation.navigate({ kind: 'suggestions' });
            }}
            size="small"
            variant="ghost"
          >
            {t('ui.screen.scan.partial.open')}
          </Button>
        ) : null}
      </p>
    );
  }

  return unexplained > 0 ? (
    <p className={styles.line}>{t('ui.coverage.unexplained', { count: { kind: 'count', value: unexplained } })}</p>
  ) : null;
};
