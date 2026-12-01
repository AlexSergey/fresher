import type { Text, VolumeMap } from '../../ipc/bindings.generated';

export type OtherAccountsNote = { readonly advice: Text; readonly lead: Text };

// The line under the legend when the core named the Mac's other accounts on the volume's remainder, in the core's
// words: a lead (the count and the names) and an advice (with the remainder's size); the translator picks the plural
// form by the count.
export const otherAccountsNote = (volume: VolumeMap): null | OtherAccountsNote => {
  for (const part of volume.parts) {
    if (part.kind.kind !== 'remainder') {
      continue;
    }

    for (const reason of part.kind.reasons) {
      if (reason.kind === 'other-accounts') {
        const count = { kind: 'count', value: reason.names.length } as const;
        const names = { kind: 'text', value: reason.names.join(', ') } as const;

        return {
          advice: {
            args: { count, names, size: { kind: 'size', value: part.sizes.allocated } },
            key: 'core.storage.reason.other-accounts.advice',
          },
          lead: { args: { count, names }, key: 'core.storage.reason.other-accounts' },
        };
      }
    }
  }

  return null;
};
