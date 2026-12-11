import { useCallback, useEffect, useRef, useState } from 'react';

import type { ReportPaths, ReportPreview } from '../../../ipc/bindings.generated';

import { t, tText } from '../../../i18n';
import { failureOf, prepareReport } from '../../../ipc';

export type UseReportPreview = {
  // Turns the switch: the paths to include, and the report asked again.
  readonly choose: (paths: ReportPaths) => void;
  // Why the last ask or save failed, in words; `null` while nothing failed.
  readonly error: null | string;
  // Shows a failure of the dialog's own (a refused save).
  readonly fail: (error: unknown) => void;
  readonly paths: ReportPaths;
  // The text on screen; `null` while it is being prepared.
  readonly preview: null | ReportPreview;
  // Asks for the report again, as the core wants after it forgot the one on screen.
  readonly refresh: () => void;
};

const failureText = (error: unknown): string => {
  const failure = failureOf(error);

  return failure.kind === 'refused' ? tText(failure.refusal.text) : t('ui.screen.settings.advanced.report.failed');
};

// The report of one opening of the dialog (the caller mounts it afresh at each opening, so it starts empty): asked of
// the core when it opens and at every turn of the paths switch. Only the last answer counts, so a slow one never
// replaces the text of the switch's present position.
export const useReportPreview = (open: boolean): UseReportPreview => {
  const [paths, setPaths] = useState<ReportPaths>('left-out');
  const [preview, setPreview] = useState<null | ReportPreview>(null);
  const [error, setError] = useState<null | string>(null);
  const latestRef = useRef(0);

  // Asks the core; `clearError` drops the failure line when the answer lands.
  const request = useCallback((asked: ReportPaths, clearError: boolean): void => {
    latestRef.current += 1;
    const mine = latestRef.current;

    prepareReport(asked).then(
      (answer) => {
        if (latestRef.current === mine) {
          if (clearError) {
            setError(null);
          }

          setPreview(answer);
        }
      },
      (failed: unknown) => {
        if (latestRef.current === mine) {
          setError(failureText(failed));
        }
      },
    );
  }, []);

  useEffect(() => {
    if (open) {
      request('left-out', false);
    }

    return (): void => {
      latestRef.current += 1;
    };
  }, [open, request]);

  const choose = useCallback(
    (next: ReportPaths): void => {
      setPaths(next);
      setError(null);
      setPreview(null);
      request(next, false);
    },
    [request],
  );

  const refresh = useCallback((): void => {
    setPreview(null);
    request(paths, true);
  }, [paths, request]);

  const fail = useCallback((failed: unknown): void => {
    setError(failureText(failed));
  }, []);

  return { choose, error, fail, paths, preview, refresh };
};
