import 'fake-indexeddb/auto';
import { IDBFactory } from 'fake-indexeddb';
import { beforeEach, describe, expect, it } from 'vitest';
import { put, resetDbForTests } from '../db/db';
import { DEFAULT_SETTINGS, type ServiceList } from '../lists/types';
import { loadFavorites } from '../songs/prefs';
import { listDeviceSongs } from '../songs/device';
import type { Song } from '../songs/types';
import { applyRestore, buildBackup, planRestore, planRestoreHere, readBackup } from './backup';

beforeEach(() => {
  globalThis.indexedDB = new IDBFactory();
  resetDbForTests();
});

// Invented text only (CLAUDE.md hard rule 10).
function song(id: string, updatedAt: string, title = 'नमूना'): Song {
  return {
    id,
    title,
    titleRoman: null,
    lang: 'ne',
    songbooks: [],
    authors: [],
    copyright: '',
    license: 'unknown',
    tags: [],
    tuneUrl: null,
    key: null,
    lyrics: 'नमूना पङ्क्ति',
    lyricsRoman: null,
    order: [],
    version: 1,
    updatedAt,
  };
}

function list(id: string, updatedAt: string): ServiceList {
  return { id, title: 'Sunday', date: '2026-12-06', items: [], settings: DEFAULT_SETTINGS, updatedAt };
}

describe('full backup', () => {
  it('collects device songs, lists, favourites, and settings', async () => {
    await put('deviceSongs', song('d_a-1', '2026-12-01'));
    await put('lists', list('l1', '2026-12-01'));
    await put('meta', ['s_x'], 'songs.favorites');
    const backup = await buildBackup('T');
    expect(backup).toMatchObject({ format: 'webpresent-backup', formatVersion: 1, exportedAt: 'T', favorites: ['s_x'] });
    expect(backup.deviceSongs.map((s) => s.id)).toEqual(['d_a-1']);
    expect(backup.serviceLists.map((l) => l.id)).toEqual(['l1']);
    expect(backup.settings.locale).toBeDefined();
  });

  it('refuses files that are not a backup and skips broken entries', () => {
    expect(readBackup('{')).toEqual({ problem: 'notJson' });
    expect(readBackup('{"format":"other"}')).toEqual({ problem: 'notBackup' });
    expect(readBackup('{"format":"webpresent-backup","formatVersion":2}')).toEqual({ problem: 'newerVersion' });
    const text = JSON.stringify({
      format: 'webpresent-backup',
      formatVersion: 1,
      deviceSongs: [song('d_ok', 'T', 'क़'), { id: 's_public', title: 'x' }, 'junk'],
      serviceLists: [list('l1', 'T'), { id: 3 }],
      favorites: ['s_a', 7],
      churchTags: { s_a: ['Youth', 3], s_b: 'bad' },
      settings: { theme: 'light', locale: 'xx' },
    });
    const read = readBackup(text);
    if (!('backup' in read)) throw new Error('expected a backup');
    expect(read.skipped).toBe(3);
    expect(read.backup.deviceSongs.map((s) => s.id)).toEqual(['d_ok']);
    expect(read.backup.deviceSongs[0]?.title).toBe('क़'.normalize('NFC'));
    expect(read.backup.favorites).toEqual(['s_a']);
    expect(read.backup.churchTags).toEqual({ s_a: ['Youth'] });
    expect(read.backup.settings).toMatchObject({ theme: 'light', locale: 'ne' });
  });

  it('keeps the newer copy of each song and list', () => {
    const plan = planRestore(
      {
        format: 'webpresent-backup',
        formatVersion: 1,
        exportedAt: '',
        deviceSongs: [song('d_new', '2026-12-01'), song('d_old', '2026-11-01'), song('d_same', '2026-12-05', 'नयाँ')],
        serviceLists: [list('l1', '2026-12-09')],
        favorites: ['s_b', 's_a'],
        churchTags: { s_a: ['Youth', 'christmas'], s_b: ['Communion'] },
        settings: { theme: 'light', focus: false, liveCollapsed: false, locale: 'en', tipsDismissed: true, secondTranslation: null },
      },
      {
        songs: [song('d_old', '2026-11-20'), song('d_same', '2026-12-01')],
        lists: [list('l1', '2026-12-01')],
        favorites: ['s_a'],
        churchTags: { s_a: ['Christmas'], s_c: ['Children'] },
      },
    );
    expect(plan.songs.add.map((s) => s.id)).toEqual(['d_new']);
    expect(plan.songs.update.map((s) => s.id)).toEqual(['d_same']);
    expect(plan.songs.keep).toBe(1);
    expect(plan.lists.update.map((l) => l.id)).toEqual(['l1']);
    expect(plan.favorites).toEqual(['s_a', 's_b']);
    // The church's tags are added together, each once (task 2b-01).
    expect(plan.churchTags).toEqual({ s_a: ['Christmas', 'Youth'], s_b: ['Communion'], s_c: ['Children'] });
  });

  it('restores into IndexedDB', async () => {
    await put('deviceSongs', song('d_here', '2026-12-01'));
    const read = readBackup(
      JSON.stringify({
        format: 'webpresent-backup',
        formatVersion: 1,
        deviceSongs: [song('d_there', '2026-12-02')],
        serviceLists: [list('l9', '2026-12-02')],
        favorites: ['s_z'],
        settings: {},
      }),
    );
    if (!('backup' in read)) throw new Error('expected a backup');
    await applyRestore(await planRestoreHere(read.backup));
    expect((await listDeviceSongs()).map((s) => s.id).sort()).toEqual(['d_here', 'd_there']);
    expect(await loadFavorites()).toEqual(['s_z']);
  });
});
