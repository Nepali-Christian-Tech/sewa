import 'fake-indexeddb/auto';
import { IDBFactory } from 'fake-indexeddb';
import { beforeEach, describe, expect, it } from 'vitest';
import { resetDbForTests } from '../db/db';
import { getSong, loadLocal, refreshFromNetwork, type FetchLike } from './library';
import { loadFavorites, loadRecent, pushRecent, saveFavorites, saveRecent, toggleFavorite } from './prefs';
import type { SearchRow, Song } from './types';

beforeEach(() => {
  // A brand-new empty database for every test.
  globalThis.indexedDB = new IDBFactory();
  resetDbForTests();
});

function song(id: string, title: string): Song {
  return {
    id, title, titleRoman: null, lang: 'ne', songbooks: [], authors: [], copyright: '',
    license: 'permission', tags: [], tuneUrl: null, key: null, lyrics: 'नमुना पङ्क्ति', lyricsRoman: null,
    order: [], version: 1, updatedAt: '2026-11-30T00:00:00Z',
  };
}

function row(id: string, title: string): SearchRow {
  return { id, t: title, tr: '', f: '', fr: '', n: [], l: 'ne' };
}

/** A fake server. `calls` records every URL fetched. */
function server(version: number, songs: Song[], online = true) {
  const calls: string[] = [];
  const files: Record<string, unknown> = {
    'songs/manifest.json': { version, count: songs.length, updatedAt: '', files: [] },
    'songs/index.json': songs.map((s) => row(s.id, s.title)),
    'songs/all.json': { songs },
  };
  const fetcher: FetchLike = async (url) => {
    calls.push(url);
    if (!online) throw new TypeError('Failed to fetch');
    const body = files[url.replace('/base/', '')];
    return { ok: body !== undefined, status: body ? 200 : 404, json: async () => body };
  };
  return { fetcher, calls };
}

describe('song library', () => {
  it('has nothing locally on a first visit', async () => {
    expect(await loadLocal()).toBeNull();
  });

  it('downloads into IndexedDB and then works without the network', async () => {
    const { fetcher } = server(3, [song('s1', 'क'), song('s2', 'ख')]);
    const first = await refreshFromNetwork(null, '/base/', fetcher);
    expect(first.updated).toBe(true);
    expect(first.library.version).toBe(3);

    // Everything below reads IndexedDB only.
    const local = await loadLocal();
    expect(local?.version).toBe(3);
    expect(local?.rows.map((r) => r.id)).toEqual(['s1', 's2']);
    expect((await getSong('s2'))?.title).toBe('ख');
  });

  it('skips the download when the version has not changed', async () => {
    const { fetcher } = server(3, [song('s1', 'क')]);
    await refreshFromNetwork(null, '/base/', fetcher);
    const again = server(3, [song('s1', 'क')]);
    const result = await refreshFromNetwork(await loadLocal(), '/base/', again.fetcher);
    expect(result.updated).toBe(false);
    expect(again.calls).toEqual(['/base/songs/manifest.json']);
  });

  it('replaces the whole library when the version changes', async () => {
    await refreshFromNetwork(null, '/base/', server(3, [song('s1', 'क'), song('s2', 'ख')]).fetcher);
    await refreshFromNetwork(await loadLocal(), '/base/', server(4, [song('s3', 'ग')]).fetcher);
    expect((await loadLocal())?.rows.map((r) => r.id)).toEqual(['s3']);
    expect(await getSong('s1')).toBeUndefined();
  });

  it('keeps the local library when offline', async () => {
    await refreshFromNetwork(null, '/base/', server(3, [song('s1', 'क')]).fetcher);
    const offline = server(4, [], false);
    await expect(refreshFromNetwork(await loadLocal(), '/base/', offline.fetcher)).rejects.toThrow();
    expect((await loadLocal())?.version).toBe(3);
  });
});

describe('recent and favourites', () => {
  it('pushRecent moves to the front without duplicates and caps the list', () => {
    expect(pushRecent(['a', 'b', 'c'], 'b')).toEqual(['b', 'a', 'c']);
    expect(pushRecent(['a', 'b'], 'c', 2)).toEqual(['c', 'a']);
  });

  it('toggleFavorite adds and removes', () => {
    expect(toggleFavorite(['a'], 'b')).toEqual(['a', 'b']);
    expect(toggleFavorite(['a', 'b'], 'a')).toEqual(['b']);
  });

  it('are saved on the device', async () => {
    expect(await loadRecent()).toEqual([]);
    await saveRecent(['s2', 's1']);
    await saveFavorites(['s1']);
    expect(await loadRecent()).toEqual(['s2', 's1']);
    expect(await loadFavorites()).toEqual(['s1']);
  });
});
