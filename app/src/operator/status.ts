// The live status label's text, shared by the live panel and the top bar
// (shown there while the live panel is collapsed; CLAUDE.md hard rule 7).
import type { MessageKey } from '../lib/i18n/i18n.svelte';
import type { LiveStatus } from './live.svelte';

export const STATUS_KEYS: Record<LiveStatus, MessageKey> = {
  notPresenting: 'status.notPresenting',
  textShowing: 'status.textShowing',
  textCleared: 'status.textCleared',
  black: 'status.black',
  noSlide: 'status.noSlide',
};

/** One window name, so Present reuses the open output instead of opening another. */
export const OUTPUT_WINDOW_NAME = 'webpresent-output';
