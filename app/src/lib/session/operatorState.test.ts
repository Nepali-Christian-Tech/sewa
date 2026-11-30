import 'fake-indexeddb/auto';
import { IDBFactory } from 'fake-indexeddb';
import { beforeEach, describe, expect, it } from 'vitest';
import { resetDbForTests } from '../db/db';
import {
  isFresh,
  loadOperatorState,
  RESTORE_WITHIN_MS,
  saveOperatorState,
  sourceKey,
  type OperatorState,
} from './operatorState';

beforeEach(() => {
  globalThis.indexedDB = new IDBFactory();
  resetDbForTests();
});

const NOW = new Date('2026-12-05T10:00:00Z');

function state(savedAt: string, index = 3): OperatorState {
  return {
    listId: 'l_1',
    open: { kind: 'item', itemId: 'i2' },
    live: { source: { kind: 'item', itemId: 'i2' }, index, hide: 'clear' },
    message: 'Notice',
    doneItemIds: ['i1'],
    savedAt,
  };
}

describe('operator state', () => {
  it('is fresh for 12 hours after saving', () => {
    expect(isFresh({ savedAt: '2026-12-05T09:59:00Z' }, NOW)).toBe(true);
    expect(isFresh({ savedAt: new Date(NOW.getTime() - RESTORE_WITHIN_MS).toISOString() }, NOW)).toBe(true);
    expect(isFresh({ savedAt: '2026-12-04T21:00:00Z' }, NOW)).toBe(false);
    expect(isFresh({ savedAt: '2026-12-05T11:00:00Z' }, NOW)).toBe(false); // clock went backwards
    expect(isFresh({ savedAt: 'not a date' }, NOW)).toBe(false);
  });

  it('saves and restores a recent state', async () => {
    const saved = state('2026-12-05T09:30:00Z');
    await saveOperatorState(saved);
    expect(await loadOperatorState(NOW)).toEqual(saved);
  });

  it('does not restore an old state', async () => {
    await saveOperatorState(state('2026-11-28T09:30:00Z'));
    expect(await loadOperatorState(NOW)).toBeNull();
  });

  it('keeps the newest of several quick saves', async () => {
    void saveOperatorState(state('2026-12-05T09:30:00Z', 1));
    void saveOperatorState(state('2026-12-05T09:30:01Z', 2));
    await saveOperatorState(state('2026-12-05T09:30:02Z', 3));
    expect((await loadOperatorState(NOW))?.live?.index).toBe(3);
  });

  it('makes the same keys as the live controller uses', () => {
    expect(sourceKey({ kind: 'item', itemId: 'i2' })).toBe('item:i2');
    expect(sourceKey({ kind: 'song', songId: 's_x' })).toBe('song:s_x');
    expect(
      sourceKey({ kind: 'passage', ref: { translation: 't', book: 'JHN', chapter: 3, verseStart: 16, verseEnd: 18 } }),
    ).toBe('passage:t/JHN/3:16-18');
  });
});
