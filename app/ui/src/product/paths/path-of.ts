import type { Finding } from '../../ipc/bindings.generated';

// The path a finding is about; `null` for one that is not about a path.
export const pathOf = ({ subject }: Pick<Finding, 'subject'>): null | string =>
  subject.kind === 'path' ? subject.value : null;
