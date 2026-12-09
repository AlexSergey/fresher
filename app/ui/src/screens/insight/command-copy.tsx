import { type JSX, useEffect, useState } from 'react';

import { useAnnounce } from '../../design/feedback/announcer/announcer';
import { Button } from '../../design/primitives/button/button';
import { t } from '../../i18n';
import styles from './command-copy.module.css';
import { copyText } from './copy-text';

export type CommandCopyProps = {
  // The id of what the command is for (a part's label, a card's title): Copy's description.
  readonly describedBy?: string;
  // The command line the core gave, shown and copied as it is.
  readonly line: string;
  // `inline`: the line in its own frame with Copy beside it (the insight screen); `boxed`: one dark box with Copy at
  // its end (a tool's card).
  readonly look?: 'boxed' | 'inline';
};

// How long the words beside Copy stay.
const MESSAGE_MS = 4000;

// A command the user may run by hand, with Copy: it puts the line on the clipboard and says Copied, or that it could
// not copy (the line stays selectable). The app never runs it.
export const CommandCopy = ({ describedBy, line, look = 'inline' }: CommandCopyProps): JSX.Element => {
  const announce = useAnnounce();
  const [message, setMessage] = useState<null | string>(null);

  useEffect(() => {
    if (message === null) {
      return;
    }

    const timer = setTimeout(() => {
      setMessage(null);
    }, MESSAGE_MS);

    return (): void => {
      clearTimeout(timer);
    };
  }, [message]);

  const copy = (): void => {
    void copyText(line).then((copied) => {
      const text = t(copied ? 'ui.insight.copied' : 'ui.insight.copy-failed');

      announce(text);
      setMessage(text);
    });
  };

  return (
    <div className={styles.command} data-look={look}>
      <code className={styles.line}>{line}</code>
      <Button
        aria-describedby={describedBy}
        onClick={copy}
        size="small"
        variant={look === 'boxed' ? 'ghost' : 'secondary'}
      >
        {t('ui.insight.copy')}
      </Button>
      {message === null ? null : <span className={styles.message}>{message}</span>}
    </div>
  );
};
