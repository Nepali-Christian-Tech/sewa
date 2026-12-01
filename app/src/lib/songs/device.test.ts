import 'fake-indexeddb/auto';
import { IDBFactory } from 'fake-indexeddb';
import { beforeEach, describe, expect, it } from 'vitest';
import { resetDbForTests } from '../db/db';
import {
  addDeviceSongs,
  deleteDeviceSong,
  deviceRows,
  getDeviceSong,
  lastBackupAt,
  listDeviceSongs,
  markBackedUp,
  needsBackup,
  newDeviceId,
  prepareDeviceSong,
  saveDeviceSong,
} from './device';
import { getSong } from './library';
import type { Song } from './types';

beforeEach(() => {
  globalThis.indexedDB = new IDBFactory();
  resetDbForTests();
});

// Invented text only (CLAUDE.md hard rule 10).
function song(over: Partial<Song> = {}): Song {
  return {
    id: '',
    title: 'मेरो गीत',
    titleRoman: 'Mero git',
    lang: 'ne',
    songbooks: [{ name: 'Book', entry: '9' }],
    authors: [],
    copyright: '',
    license: 'unknown',
    tags: [],
    tuneUrl: null,
    key: null,
    lyrics: 'पद १\nपहिलो पङ्क्ति\n\nकोरस\nकोरस पङ्क्ति',
    lyricsRoman: null,
    order: [],
    version: 0,
    updatedAt: '',
    ...over,
  };
}

describe('device library', () => {
  it('gives new songs a d_ id and counts versions', async () => {
    const first = await saveDeviceSong(song(), '2026-12-01T00:00:00Z');
    expect(first.id).toMatch(/^d_mero-git-[a-z0-9]{6}$/);
    expect(first.version).toBe(1);
    const second = await saveDeviceSong({ ...first, title: 'मेरो नयाँ गीत' }, '2026-12-02T00:00:00Z');
    expect(second.id).toBe(first.id);
    expect(second.version).toBe(2);
    expect((await listDeviceSongs()).length).toBe(1);
    // The app's one getSong() finds device songs by their d_ id.
    expect((await getSong(first.id))?.title).toBe('मेरो नयाँ गीत');
    await deleteDeviceSong(first.id);
    expect(await getDeviceSong(first.id)).toBeUndefined();
  });

  it('makes ids that are safe and different', () => {
    expect(newDeviceId('Prabhu, Mero Jyoti!')).toMatch(/^d_prabhu-mero-jyoti-/);
    expect(newDeviceId('नमूना')).toMatch(/^d_song-/);
    expect(newDeviceId('x')).not.toBe(newDeviceId('x'));
  });

  it('makes marked search rows with the first lyric line', () => {
    const [row] = deviceRows([{ ...song(), id: 'd_x' }], (text) => `R(${text})`);
    expect(row).toMatchObject({ id: 'd_x', t: 'मेरो गीत', tr: 'mero git', f: 'पहिलो पङ्क्ति', n: ['9'], device: true });
    expect(row?.fr).toBe('r(पहिलो पङ्क्ति)');
    const [early] = deviceRows([{ ...song(), id: 'd_y', titleRoman: null }], null);
    expect(early?.tr).toBe('');
  });

  it('knows when a backup is due', async () => {
    const s = { ...song(), id: 'd_a', updatedAt: '2026-12-02T00:00:00Z' };
    expect(needsBackup([], null)).toBe(false);
    expect(needsBackup([s], null)).toBe(true);
    expect(needsBackup([s], '2026-12-03T00:00:00Z')).toBe(false);
    expect(needsBackup([s], '2026-12-01T00:00:00Z')).toBe(true);
    await markBackedUp('2026-12-05T00:00:00Z');
    expect(await lastBackupAt()).toBe('2026-12-05T00:00:00Z');
  });
});

describe('device song rules', () => {
  const never = () => false;
  it('normalizes to NFC and trims the title', () => {
    const result = prepareDeviceSong(song({ title: '  क़ गीत ' }), never);
    expect('song' in result && result.song.title).toBe('क़ गीत'.normalize('NFC'));
    expect('song' in result && result.song.title).toBe('क़ गीत'.normalize('NFC'));
  });
  it('points at the field that is wrong', () => {
    expect(prepareDeviceSong(song({ title: ' ' }), never)).toEqual({ field: 'title', problem: 'needTitle' });
    expect(prepareDeviceSong(song({ lyrics: '\n' }), never)).toEqual({ field: 'lyrics', problem: 'needLyrics' });
    expect(prepareDeviceSong(song({ lyrics: 'k|e' }), never)).toEqual({ field: 'lyrics', problem: 'notUnicode' });
    expect(prepareDeviceSong(song({ lang: 'en', lyrics: 'k|e' }), () => true)).toEqual({ field: 'lyrics', problem: 'notUnicode' });
    expect('song' in prepareDeviceSong(song({ lang: 'en', lyrics: 'Sample line' }), never)).toBe(true);
  });

  it('checks a tune link like the server does (task 2b-02)', () => {
    expect(prepareDeviceSong(song({ tuneUrl: 'javascript:alert(1)' }), never)).toEqual({ field: 'tuneUrl', problem: 'badTuneUrl' });
    expect(prepareDeviceSong(song({ tuneUrl: 'example.org/tune' }), never)).toEqual({ field: 'tuneUrl', problem: 'badTuneUrl' });
    expect('song' in prepareDeviceSong(song({ tuneUrl: 'https://example.org/tune' }), never)).toBe(true);
    expect('song' in prepareDeviceSong(song({ tuneUrl: null }), never)).toBe(true);
  });
});

describe('importing to the device', () => {
  it('adds songs with new ids in one go', async () => {
    const saved = await addDeviceSongs([song({ id: 's_mero-git' }), song({ id: 's_mero-git' })], (s) => s.titleRoman ?? '', 'T');
    expect(saved.map((s) => s.id.slice(0, 11))).toEqual(['d_mero-git-', 'd_mero-git-']);
    expect(saved[0]?.id).not.toBe(saved[1]?.id);
    expect(saved[0]).toMatchObject({ version: 1, updatedAt: 'T' });
    expect((await listDeviceSongs()).length).toBe(2);
  });
});
