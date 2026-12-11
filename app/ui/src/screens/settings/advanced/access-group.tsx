import type { JSX } from 'react';

import type { Access, AccessStatus, ModuleInfo } from '../../../ipc/bindings.generated';

import { Icon } from '../../../design/icons/icon';
import { CircleAlert, CircleCheck, Info } from '../../../design/icons/icons';
import { Button } from '../../../design/primitives/button/button';
import { t, tText } from '../../../i18n';
import { idOf } from '../../permission/capability-id';
import { modulesNeeding } from '../../permission/permission-rows';
import { AdvancedSection } from './advanced-section';
import styles from './advanced.module.css';
import { Fact } from './fact';

const ICONS = { denied: CircleAlert, granted: CircleCheck, 'not-applicable': Info, 'not-asked': Info, unknown: Info };

type Row = { readonly access: Access; readonly key: string; readonly name: string };

// One row per capability the Mac needs, named as the Permissions page names it; a tool by the modules that use it.
const rowsOf = (status: AccessStatus, modules: readonly ModuleInfo[]): readonly Row[] =>
  status.capabilities
    .filter(({ access }) => access !== 'not-applicable')
    .flatMap(({ access, capability }): readonly Row[] => {
      if (capability.kind === 'tool') {
        return modulesNeeding(modules, capability).map((module) => ({
          access,
          key: `${capability.value}/${module.id}`,
          name: tText({ args: {}, key: `${module.id}.enabled.label` }),
        }));
      }

      const id = idOf(capability);

      return id === null ? [] : [{ access, key: id, name: tText({ args: {}, key: `core.access.${id}.name` }) }];
    });

// Each capability with its state, as the Permissions page words it, and the link to that page.
export const AccessGroup = ({
  access,
  modules,
  onOpenPermissions,
}: {
  readonly access: AccessStatus;
  readonly modules: readonly ModuleInfo[];
  readonly onOpenPermissions: () => void;
}): JSX.Element => (
  <AdvancedSection heading={t('ui.screen.settings.advanced.access.heading')}>
    {rowsOf(access, modules).map(({ access: state, key, name }) => (
      <Fact key={key} name={name}>
        <span className={styles.state}>
          <Icon icon={ICONS[state]} />
          {tText({ args: {}, key: `core.access.state.${state}` })}
        </span>
      </Fact>
    ))}
    <div className={styles.block}>
      <div>
        <Button onClick={onOpenPermissions} size="small" variant="secondary">
          {t('ui.screen.settings.advanced.access.link')}
        </Button>
      </div>
    </div>
  </AdvancedSection>
);
