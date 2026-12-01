import { describe, expect, it } from 'vitest';

import type { MapPart, VolumeMap } from '../../ipc/bindings.generated';

import { otherAccountsNote } from './other-accounts-note';
import { DISK_VOLUME, DISK_VOLUME_OTHER_ACCOUNTS } from './story-data';

const withoutNames = (volume: VolumeMap): VolumeMap => ({
  ...volume,
  parts: volume.parts.map((each): MapPart =>
    each.kind.kind === 'remainder'
      ? { ...each, kind: { ...each.kind, reasons: [{ kind: 'snapshots-and-bookkeeping' }] } }
      : each,
  ),
});

describe('otherAccountsNote', () => {
  describe('negative cases', () => {
    it('gives no line without a remainder', () => {
      const volume = { ...DISK_VOLUME, parts: DISK_VOLUME.parts.filter(({ kind }) => kind.kind !== 'remainder') };

      expect(otherAccountsNote(volume)).toBeNull();
    });

    it('gives no line when the remainder names no accounts', () => {
      expect(otherAccountsNote(withoutNames(DISK_VOLUME_OTHER_ACCOUNTS))).toBeNull();
    });
  });

  describe('positive cases', () => {
    it('splits the line into a lead and an advice, the advice with the remainder size', () => {
      expect(otherAccountsNote(DISK_VOLUME_OTHER_ACCOUNTS)).toEqual({
        advice: {
          args: {
            count: { kind: 'count', value: 2 },
            names: { kind: 'text', value: 'admin, anna' },
            size: { kind: 'size', value: 140_000_000_000 },
          },
          key: 'core.storage.reason.other-accounts.advice',
        },
        lead: {
          args: { count: { kind: 'count', value: 2 }, names: { kind: 'text', value: 'admin, anna' } },
          key: 'core.storage.reason.other-accounts',
        },
      });
    });
  });
});
