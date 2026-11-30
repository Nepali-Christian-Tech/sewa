import 'fake-indexeddb/auto';
import { IDBFactory } from 'fake-indexeddb';
import type { ListItem } from './types';
import { beforeEach, describe, expect, it } from 'vitest';
import { get, resetDbForTests } from '../db/db';
import { addSong, createList } from './ops';
import { deleteList, loadCurrentId, loadLists, saveCurrentId, saveList } from './store';

/** The song id of a song item; Bible items have none. */
const songIdOf = (i: ListItem | undefined) => (i?.type === 'song' ? i.songId : null);

beforeEach(() => {
  globalThis.indexedDB = new IDBFactory();
  resetDbForTests();
});

describe('list store', () => {
  it('saves, loads, and deletes lists', async () => {
    const a = addSong(createList('A', '2026-12-05', 'l_a'), 's_1', 'i1');
    const b = createList('B', '2026-12-12', 'l_b');
    await saveList(a);
    await saveList(b);
    expect((await loadLists()).map((l) => l.id).sort()).toEqual(['l_a', 'l_b']);
    expect(songIdOf((await loadLists()).find((l) => l.id === 'l_a')?.items[0])).toBe('s_1');

    await deleteList('l_a');
    expect((await loadLists()).map((l) => l.id)).toEqual(['l_b']);
  });

  it('saving again replaces the stored list', async () => {
    const list = createList('A', '2026-12-05', 'l_a');
    await saveList(list);
    await saveList(addSong(list, 's_9', 'i9'));
    const [stored] = await loadLists();
    expect(stored?.items.map(songIdOf)).toEqual(['s_9']);
  });

  it('remembers the current list', async () => {
    expect(await loadCurrentId()).toBeNull();
    await saveCurrentId('l_b');
    expect(await loadCurrentId()).toBe('l_b');
  });

  it('upgrades a version-1 database without losing data', async () => {
    // Simulate a browser that ran the app before lists existed.
    await new Promise<void>((resolve, reject) => {
      const request = indexedDB.open('webpresent', 1);
      request.onupgradeneeded = () => {
        request.result.createObjectStore('meta');
        request.result.createObjectStore('songs', { keyPath: 'id' });
      };
      request.onsuccess = () => {
        const tx = request.result.transaction('meta', 'readwrite');
        tx.objectStore('meta').put(['s_1'], 'songs.recent');
        tx.oncomplete = () => {
          request.result.close();
          resolve();
        };
      };
      request.onerror = () => reject(request.error);
    });

    // Opening at version 2 adds the lists store and keeps version-1 data.
    await saveList(createList('A', '2026-12-05', 'l_a'));
    expect((await loadLists()).length).toBe(1);
    expect(await get('meta', 'songs.recent')).toEqual(['s_1']);
  });
});
