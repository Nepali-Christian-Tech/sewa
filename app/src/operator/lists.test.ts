import 'fake-indexeddb/auto';
import { IDBFactory } from 'fake-indexeddb';
import type { ListItem } from '../lib/lists/types';
import { beforeEach, describe, expect, it } from 'vitest';
import { resetDbForTests } from '../lib/db/db';
import { loadLists } from '../lib/lists/store';
import { isQuotaError, ListsController } from './lists.svelte';

/** The song id of a song item; Bible items have none. */
const songIdOf = (i: ListItem | undefined) => (i?.type === 'song' ? i.songId : null);

beforeEach(() => {
  globalThis.indexedDB = new IDBFactory();
  resetDbForTests();
});

/** Let fire-and-forget IndexedDB saves finish. */
const settle = () => new Promise((resolve) => setTimeout(resolve, 20));

const songs = (c: ListsController) => c.current?.items.map(songIdOf);

describe('ListsController', () => {
  it('creates a first list when there are none', async () => {
    const c = new ListsController();
    await c.load('सेवा');
    expect(c.lists.length).toBe(1);
    expect(c.current?.title).toBe('सेवा');
  });

  it('keeps lists after "closing and reopening the browser"', async () => {
    const first = new ListsController();
    await first.load('सेवा');
    first.addSong('s_a');
    first.addSong('s_b');
    first.create('Second');
    first.addSong('s_c');
    await settle();

    // A brand-new controller reading the same database, as after a restart.
    const reopened = new ListsController();
    await reopened.load('unused');
    expect(reopened.lists.length).toBe(2);
    expect(reopened.current?.title).toBe('Second');
    expect(songs(reopened)).toEqual(['s_c']);
    const other = reopened.lists.find((l) => l.title === 'सेवा');
    expect(other?.items.map(songIdOf)).toEqual(['s_a', 's_b']);
  });

  it('undoes remove, move, and rename in reverse order', async () => {
    const c = new ListsController();
    await c.load('सेवा');
    c.addSong('s_a');
    c.addSong('s_b');
    c.addSong('s_c');
    const idOf = (songId: string) => c.current?.items.find((i) => songIdOf(i) === songId)?.id ?? '';

    c.removeItem(idOf('s_b'), 'removed');
    expect(c.toast).toMatchObject({ message: 'removed', canUndo: true });
    c.move(0, 1);
    c.rename('नयाँ नाम');
    expect(songs(c)).toEqual(['s_c', 's_a']);

    c.undo();
    expect(c.current?.title).toBe('सेवा');
    c.undo();
    expect(songs(c)).toEqual(['s_a', 's_c']);
    c.undo();
    expect(songs(c)).toEqual(['s_a', 's_b', 's_c']);
    expect(c.toast).toBeNull();

    // The undone state is what was saved.
    await settle();
    const [saved] = await loadLists();
    expect(saved?.items.map(songIdOf)).toEqual(['s_a', 's_b', 's_c']);
  });

  it('copies the current list and deletes lists', async () => {
    const c = new ListsController();
    await c.load('सेवा');
    c.addSong('s_a');
    const originalId = c.currentId;
    c.copyCurrent((title) => `${title} (copy)`);
    expect(c.lists.length).toBe(2);
    expect(c.currentId).not.toBe(originalId);
    expect(songs(c)).toEqual(['s_a']);
    // Same date as the original, so the copy gets a different title.
    expect(c.current?.title).toBe('सेवा (copy)');

    await c.remove(c.currentId ?? '', 'सेवा');
    expect(c.lists.length).toBe(1);
    expect(c.currentId).toBe(originalId);

    // Deleting the last list leaves a fresh empty one.
    await c.remove(originalId ?? '', 'सेवा');
    expect(c.lists.length).toBe(1);
    expect(songs(c)).toEqual([]);
  });

  it('saves settings without adding an undo step', async () => {
    const c = new ListsController();
    await c.load('सेवा');
    c.setSettings({ linesPerSlide: 4 });
    expect(c.current?.settings.linesPerSlide).toBe(4);
    expect(c.canUndo).toBe(false);
  });
});

describe('isQuotaError', () => {
  it('recognises a full disk', () => {
    expect(isQuotaError(new DOMException('full', 'QuotaExceededError'))).toBe(true);
    expect(isQuotaError(new Error('other'))).toBe(false);
    expect(isQuotaError(null)).toBe(false);
  });
});

describe('first run', () => {
  it('reports a first visit and fills the empty list with a sample service', async () => {
    const c = new ListsController();
    expect(await c.load('Service')).toBe(true);
    const ref = { translation: 't', book: 'JHN', chapter: 3, verseStart: 16, verseEnd: 18 };
    c.seedSample('Sample service', ['s_a', 's_b'], [ref]);
    expect(c.current?.title).toBe('Sample service');
    expect(c.current?.items.map((i) => i.type)).toEqual(['song', 'song', 'bible']);
    expect(c.canUndo).toBe(false);

    // A second visit is not a first run, and seeding never touches a list with items.
    const again = new ListsController();
    expect(await again.load('Service')).toBe(false);
    again.seedSample('Other', ['s_x'], []);
    expect(again.current?.title).toBe('Sample service');
  });
});
