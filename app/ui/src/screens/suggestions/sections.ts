import type { Tone } from '../../design/data/segment';
import type { UiKey } from '../../i18n/types';
import type { SuggestionSection } from '../../ipc/bindings.generated';

import { CircleChevronRight, Clock, type IconShape, KeyRound, Layers, SquareTerminal } from '../../design/icons/icons';

// How a section of Suggestions is drawn: its colour, its icon, its title and the line after it, and the short name of
// its tab and of its row in the summary.
export type SectionLook = {
  readonly icon: IconShape;
  readonly line: UiKey;
  readonly tab: UiKey;
  readonly title: UiKey;
  readonly tone: Tone;
};

// The look of every section: presentation only. What each one holds, and the order they are shown in (the core's,
// `SuggestionSection`), come from `Overview.suggestions`.
export const SECTIONS: Readonly<Record<SuggestionSection, SectionLook>> = {
  'held-back': {
    icon: Clock,
    line: 'ui.suggestions.section.held-back.line',
    tab: 'ui.suggestions.section.held-back.tab',
    title: 'ui.suggestions.section.held-back.title',
    tone: 'suggestion-held',
  },
  holder: {
    icon: Layers,
    line: 'ui.suggestions.section.holder.line',
    tab: 'ui.suggestions.section.holder.tab',
    title: 'ui.suggestions.section.holder.title',
    tone: 'suggestion-holder',
  },
  'only-you': {
    icon: KeyRound,
    line: 'ui.suggestions.section.only-you.line',
    tab: 'ui.suggestions.section.only-you.tab',
    title: 'ui.suggestions.section.only-you.title',
    tone: 'suggestion-only-you',
  },
  step: {
    icon: CircleChevronRight,
    line: 'ui.suggestions.section.step.line',
    tab: 'ui.suggestions.section.step.tab',
    title: 'ui.suggestions.section.step.title',
    tone: 'suggestion-step',
  },
  tool: {
    icon: SquareTerminal,
    line: 'ui.suggestions.section.tool.line',
    tab: 'ui.suggestions.section.tool.tab',
    title: 'ui.suggestions.section.tool.title',
    tone: 'suggestion-tool',
  },
};
