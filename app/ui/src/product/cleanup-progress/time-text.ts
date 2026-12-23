import { t } from '../../i18n';

const MINUTE = 60;
const HOUR = 60 * MINUTE;

// How long an item has been in hand, from the core's whole seconds: seconds under a minute, then whole minutes, then
// hours and minutes.
export const timeText = (seconds: number): string => {
  if (seconds < MINUTE) {
    return t('ui.cleanup.time.seconds', { seconds: { kind: 'count', value: seconds } });
  }

  const minutes = { kind: 'count', value: Math.floor((seconds % HOUR) / MINUTE) } as const;

  return seconds < HOUR
    ? t('ui.cleanup.time.minutes', { minutes })
    : t('ui.cleanup.time.hours', { hours: { kind: 'count', value: Math.floor(seconds / HOUR) }, minutes });
};
