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

/**
 * Split a status text at its " · " into the state and its detail, so the
 * live panel can show them on two lines ("Text cleared" over "Background
 * only"). A text without the separator has no detail.
 */
export function statusParts(text: string): { state: string; detail: string | null } {
  const at = text.indexOf(' · ');
  if (at < 0) return { state: text, detail: null };
  return { state: text.slice(0, at), detail: text.slice(at + 3) };
}

/** One window name, so Present reuses the open output instead of opening another. */
export const OUTPUT_WINDOW_NAME = 'webpresent-output';

/**
 * Open the output window, or bring it to the front. The same window name
 * each time, so pressing again reuses the open window. Returns false when
 * the browser blocked the pop-up.
 */
export function openOutput(): boolean {
  const win = window.open('output.html', OUTPUT_WINDOW_NAME, 'popup,width=960,height=540');
  win?.focus();
  return win !== null;
}

/**
 * Open a stage screen on this laptop (task 2c-02), for a second monitor
 * facing the band. Slides come over BroadcastChannel, like the output.
 */
export function openStage(): boolean {
  const win = window.open('stage.html', 'webpresent-stage', 'popup,width=960,height=540');
  win?.focus();
  return win !== null;
}

/**
 * Close the output window. Opening by name with no URL returns the window
 * that is already open, even after this page reloaded and lost its handle.
 */
export function closeOutput(): void {
  window.open('', OUTPUT_WINDOW_NAME)?.close();
}
