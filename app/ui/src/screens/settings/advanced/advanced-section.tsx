import { type JSX, type ReactNode, useId } from 'react';

import { Surface } from '../../../design/layout/surface/surface';
import screenStyles from '../settings-screen.module.css';

// One headed group of the page: its heading over a raised panel of rows.
export const AdvancedSection = ({
  children,
  heading,
}: {
  readonly children: ReactNode;
  readonly heading: string;
}): JSX.Element => {
  const headingId = useId();

  return (
    <section aria-labelledby={headingId} className={screenStyles.group}>
      <h2 className={screenStyles.heading} id={headingId}>
        {heading}
      </h2>
      <Surface elevation={1} padding="none">
        <div className={screenStyles.rows}>{children}</div>
      </Surface>
    </section>
  );
};
