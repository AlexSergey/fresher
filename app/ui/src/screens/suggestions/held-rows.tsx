import { type JSX, useEffect, useId, useState } from 'react';

import type { Finding, FindingsPage, LeftOutCount, SuggestionTotal } from '../../ipc/bindings.generated';

import { DangerBadge } from '../../design/data/danger-badge/danger-badge';
import { PathText } from '../../design/data/path-text/path-text';
import { SizeText } from '../../design/data/size-text/size-text';
import { Icon } from '../../design/icons/icon';
import { Info } from '../../design/icons/icons';
import { Button } from '../../design/primitives/button/button';
import { Checkbox } from '../../design/primitives/checkbox/checkbox';
import { Tooltip } from '../../design/primitives/tooltip/tooltip';
import { t, tText } from '../../i18n';
import { failureOf, getFindings } from '../../ipc';
import { levelName } from '../../product/finding-row/texts';
import { LeftOutLines } from '../../product/left-out-lines/left-out-lines';
import { shortPath } from '../../product/paths/short-path';
import { honestSize } from '../../product/sizes';
import { useCore, useCoreStore } from '../../state/store';
import { useAppInfo } from '../use-app-info';
import { useRowMenu } from '../use-row-menu';
import styles from './held-rows.module.css';
import { useShownLeftOut } from './use-shown-left-out';

// At most this many held-back findings are listed; a line counts the rest.
const LISTED = 100;

const NO_PAGE: FindingsPage = { findings: [], offset: 0, total: 0 };

const NO_SUGGESTIONS: readonly SuggestionTotal[] = [];

export type HeldListProps = {
  // The `Recent` left-out counts: folded lines with no box, since a left-out has no id.
  readonly counts: readonly LeftOutCount[];
  // The held-back findings the core listed, largest first.
  readonly findings: readonly Finding[];
  // The home folder the core reports: each item's path shows from `~`.
  readonly home: null | string;
  // Whether the user ticked the finding.
  readonly isTicked: (finding: Finding) => boolean;
  // Show in Finder.
  readonly onReveal: (finding: Finding) => void;
  // The user's own click on a row's box.
  readonly onToggle: (finding: Finding) => void;
  // How many held-back findings the core has in all.
  readonly total: number;
};

type RowProps = {
  readonly finding: Finding;
  readonly home: null | string;
  readonly onReveal: (finding: Finding) => void;
  readonly onToggle: (finding: Finding) => void;
  readonly ticked: boolean;
};

const pathOf = (finding: Finding): null | string => (finding.subject.kind === 'path' ? finding.subject.value : null);

// One held-back finding: its box (ticked only by the user), its name over its path from `~`, its level from the core
// (High) with its reason in the tooltip, its size and Show in Finder.
const Row = ({ finding, home, onReveal, onToggle, ticked }: RowProps): JSX.Element => {
  const titleId = useId();
  const reasonId = useId();
  const title = tText(finding.title);
  const reason = tText(finding.reason);
  const path = pathOf(finding);

  return (
    <li aria-labelledby={titleId} className={styles.row} data-ticked={ticked || undefined}>
      <Checkbox
        aria-describedby={reasonId}
        checked={ticked}
        hideLabel
        label={t('ui.finding-list.select', { title: { kind: 'text', value: title } })}
        onChange={() => {
          onToggle(finding);
        }}
      />
      <span className={styles.names}>
        <span className={styles.title} id={titleId}>
          {title}
        </span>
        {path === null ? null : <PathText display={shortPath(path, home)} path={path} />}
        <span hidden id={reasonId}>
          {reason}
        </span>
      </span>
      <Tooltip content={reason} repeatsName>
        {() => <DangerBadge label={levelName(finding.danger)} level={finding.danger} size="small" />}
      </Tooltip>
      <span className={styles.size}>
        <SizeText {...honestSize(finding.sizes)} />
      </span>
      {path === null ? null : (
        <Button
          aria-describedby={titleId}
          onClick={() => {
            onReveal(finding);
          }}
          size="small"
          variant="ghost"
        >
          {t('ui.finding-list.reveal')}
        </Button>
      )}
    </li>
  );
};

// "Held back for now" as one card: a row per held-back finding the user may tick into the selection Review reads,
// then how many more the core holds, the `Recent` counts as folded lines with nothing to tick, and what a ticked line
// goes through. Nothing in it is ticked but by the user's own click; there is no box for all of it.
export const HeldList = ({
  counts,
  findings,
  home,
  isTicked,
  onReveal,
  onToggle,
  total,
}: HeldListProps): JSX.Element | null => {
  const more = total - findings.length;

  if (findings.length === 0 && counts.length === 0) {
    return null;
  }

  return (
    <div className={styles.card}>
      {findings.length === 0 ? null : (
        <ul aria-label={t('ui.suggestions.held-back.items')} className={styles.rows}>
          {findings.map((finding) => (
            <Row
              finding={finding}
              home={home}
              key={finding.id}
              onReveal={onReveal}
              onToggle={onToggle}
              ticked={isTicked(finding)}
            />
          ))}
        </ul>
      )}
      {more > 0 ? (
        <p className={styles.more}>{t('ui.left-out-lines.more', { count: { kind: 'count', value: more } })}</p>
      ) : null}
      {counts.length === 0 ? null : (
        <div className={styles.counts}>
          <LeftOutLines counts={counts} home={home} />
        </div>
      )}
      {findings.length === 0 ? null : (
        <p className={styles.note}>
          <Icon icon={Info} />
          {t('ui.suggestions.held-back.note')}
        </p>
      )}
    </div>
  );
};

// The held-back findings, the largest first, asked again whenever the overview's sums of Suggestions change; none
// while the answer for the current sums is on its way. Only `get_findings` lists them: the scan's stream carries them
// too, and is never read for them.
const useHeldBack = (suggestions: readonly SuggestionTotal[]): FindingsPage => {
  const store = useCoreStore();
  const signature = JSON.stringify(suggestions);
  const [answer, setAnswer] = useState<null | { readonly page: FindingsPage; readonly signature: string }>(null);

  useEffect(() => {
    if (signature === '[]') {
      return;
    }
    let live = true;
    const query = {
      category: null,
      limit: LISTED,
      module: null,
      offset: 0,
      order: 'largest',
      set: 'held-back',
    } as const;
    getFindings(query)
      .then((page) => {
        if (live) {
          setAnswer({ page, signature });
        }
      })
      .catch((error: unknown) => {
        store.dispatch({ failure: failureOf(error), type: 'command-failed' });
      });

    return (): void => {
      live = false;
    };
  }, [signature, store]);

  return answer?.signature === signature ? answer.page : NO_PAGE;
};

// "Held back for now": the held-back findings as rows the user may tick (at High, the core's level), into the same
// selection Review reads, then the `Recent` counts of the modules and categories the user sees.
export const HeldRows = (): JSX.Element | null => {
  const store = useCoreStore();
  const selection = useCore((state) => state.selection);
  const suggestions = useCore((state) => state.overview?.suggestions ?? NO_SUGGESTIONS);
  const home = useAppInfo()?.home ?? null;
  const { onReveal } = useRowMenu();
  const counts = useShownLeftOut().filter(({ kind }) => kind === 'recent');
  const page = useHeldBack(suggestions);

  return (
    <HeldList
      counts={counts}
      findings={page.findings}
      home={home}
      isTicked={(finding) => selection.findings.has(finding.id) || selection.brought.has(finding.id)}
      onReveal={onReveal}
      onToggle={(finding) => {
        store.dispatch({ finding, type: 'toggle-finding' });
      }}
      total={page.total}
    />
  );
};
