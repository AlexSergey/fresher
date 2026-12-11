const format = new Intl.DateTimeFormat('en', { dateStyle: 'medium', timeStyle: 'medium' });

// A moment of the core's clock (seconds) as a date and a time.
export const timeText = (seconds: number): string => format.format(new Date(seconds * 1000));
