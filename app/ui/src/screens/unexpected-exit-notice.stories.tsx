import { stories as storiesOf } from '../gallery/story';
import { ExitNoticeView } from './unexpected-exit-notice';

const ignore = (): void => undefined;

export const stories = storiesOf('UnexpectedExitNotice', {
  shown: { render: () => <ExitNoticeView onDismiss={ignore} onSave={ignore} />, width: 720 },
});
