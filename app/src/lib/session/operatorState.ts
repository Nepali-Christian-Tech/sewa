// Crash recovery (task 1a-11): what the operator had open and on screen,
// saved on every change and restored after a reload or a browser crash.
// The service lists themselves are saved separately (lib/lists/store.ts).
import type { Reference } from '../bible/types';
import { get, put } from '../db/db';
import type { Hide } from '../live/messages';

/** Where a set of slides came from, so it can be rebuilt after a reload. */
export type SlideSource =
  | { kind: 'item'; itemId: string }
  | { kind: 'song'; songId: string }
  | { kind: 'passage'; ref: Reference };

export interface OperatorState {
  /** The list these items belong to. A state for another list is not restored. */
  listId: string;
  /** Open in the middle panel. */
  open: SlideSource | null;
  /** On screen, with the slide number and Clear or Black. */
  live: { source: SlideSource; index: number; hide: Hide } | null;
  message: string | null;
  doneItemIds: string[];
  /** ISO time of the save. Old states are not restored. */
  savedAt: string;
}

/**
 * How long a saved state is worth restoring. Long enough for any service
 * and a crash in the middle of it; short enough that next week's service
 * does not open on last week's final slide.
 */
export const RESTORE_WITHIN_MS = 12 * 60 * 60 * 1000;

const KEY = 'operator.state';

/** True when `state` was saved recently enough to restore. */
export function isFresh(state: Pick<OperatorState, 'savedAt'>, now: Date = new Date()): boolean {
  const saved = Date.parse(state.savedAt);
  if (Number.isNaN(saved)) return false;
  const age = now.getTime() - saved;
  return age >= 0 && age <= RESTORE_WITHIN_MS;
}

/** The saved state, or null when there is none or it is too old. */
export async function loadOperatorState(now: Date = new Date()): Promise<OperatorState | null> {
  const state = await get<OperatorState>('meta', KEY).catch(() => undefined);
  return state && isFresh(state, now) ? state : null;
}

/**
 * Saves are queued so they land in order: if several changes come quickly
 * (holding Next), the last one written is always the newest.
 */
let queue: Promise<void> = Promise.resolve();

export function saveOperatorState(state: OperatorState): Promise<void> {
  queue = queue
    .then(() => put('meta', state, KEY))
    .catch((error: unknown) => console.warn('Could not save the operator state', error));
  return queue;
}

/**
 * Text for the key the live controller uses for a source. Passage keys
 * include the verses, so two passages from one chapter are told apart.
 */
export function sourceKey(source: SlideSource): string {
  switch (source.kind) {
    case 'item':
      return `item:${source.itemId}`;
    case 'song':
      return `song:${source.songId}`;
    case 'passage': {
      const r = source.ref;
      return `passage:${r.translation}/${r.book}/${r.chapter}:${r.verseStart}-${r.verseEnd}`;
    }
  }
}
