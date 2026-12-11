import type { JSX, ReactNode } from 'react';

import styles from './advanced.module.css';

// A fact of a group: its name at the start, its value at the end.
export const Fact = ({ children, name }: { readonly children: ReactNode; readonly name: string }): JSX.Element => (
  <div className={styles.fact}>
    <span className={styles.factName}>{name}</span>
    <span className={styles.factValue}>{children}</span>
  </div>
);
