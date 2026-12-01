// The device-only library (task 1b-06): songs anyone can make without an
// account, kept in this browser's IndexedDB only. They never leave the
// device except in a file the user exports (CLAUDE.md hard rule 4): no
// function here talks to the network.
import { del, get, getAll, put, writeTogether } from '../db/db';
import { newId } from '../live/id';
import { isSongKey } from './key';
import { isTuneUrl } from './tune';
import type { SearchRow, Song } from './types';

const LAST_BACKUP_KEY = 'deviceSongs.lastBackupAt';

/** Tells other open windows (the operator screen) that device songs changed. */
export const DEVICE_CHANNEL = 'webpresent-device-songs';

export function listDeviceSongs(): Promise<Song[]> {
  return getAll<Song>('deviceSongs');
}

export function getDeviceSong(id: string): Promise<Song | undefined> {
  return get<Song>('deviceSongs', id);
}

/**
 * Saves a device song: version + 1 and the current time. A new song (no
 * id) gets one: `d_` + a slug of the romanized title + a random part, so
 * two devices never make the same id for different songs.
 */
export async function saveDeviceSong(
  song: Song,
  now = new Date().toISOString(),
  /** For the id of a new song: the romanized title, when the song has none. */
  slugFrom = song.titleRoman ?? song.title,
): Promise<Song> {
  const id = song.id && song.id.startsWith('d_') ? song.id : newDeviceId(slugFrom);
  // A plain JSON copy: the editor's form arrays are Svelte state proxies,
  // which IndexedDB cannot store ("could not be cloned").
  const saved: Song = JSON.parse(JSON.stringify({ ...song, id, version: (song.version ?? 0) + 1, updatedAt: now }));
  await put('deviceSongs', saved);
  announceDeviceChange();
  return saved;
}

/**
 * Saves imported songs as new device songs (task 1b-07): each gets a new
 * `d_` id, all in one transaction, and other windows hear about it once.
 * `slugFrom` gives the text for each id (the romanized title).
 */
export async function addDeviceSongs(
  songs: Song[],
  slugFrom: (song: Song) => string,
  now = new Date().toISOString(),
): Promise<Song[]> {
  const saved: Song[] = songs.map((song) =>
    JSON.parse(JSON.stringify({ ...song, id: newDeviceId(slugFrom(song)), version: 1, updatedAt: now })),
  );
  await writeTogether(['deviceSongs'], (open) => {
    for (const song of saved) open.deviceSongs.put(song);
  });
  announceDeviceChange();
  return saved;
}

export async function deleteDeviceSong(id: string): Promise<void> {
  await del('deviceSongs', id);
  announceDeviceChange();
}

/** Deletes several songs in one transaction (task 1d-06). */
export async function deleteDeviceSongs(ids: string[]): Promise<void> {
  await writeTogether(['deviceSongs'], (open) => {
    for (const id of ids) open.deviceSongs.delete(id);
  });
  announceDeviceChange();
}

/**
 * Puts songs back exactly as they were (ids, versions, dates): Undo after a
 * bulk delete or a bulk change of details (task 1d-06).
 */
export async function restoreDeviceSongs(songs: Song[]): Promise<void> {
  const copies: Song[] = songs.map((song) => JSON.parse(JSON.stringify(song)));
  await writeTogether(['deviceSongs'], (open) => {
    for (const song of copies) open.deviceSongs.put(song);
  });
  announceDeviceChange();
}

export function newDeviceId(title: string): string {
  const slug = title
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '')
    .slice(0, 40);
  return `d_${slug || 'song'}-${newId(6).toLowerCase()}`;
}

/** Tells other windows (the operator's search) that device songs changed. */
export function announceDeviceChange() {
  try {
    const channel = new BroadcastChannel(DEVICE_CHANNEL);
    channel.postMessage('changed');
    channel.close();
  } catch {
    // An old browser without BroadcastChannel: the operator picks the change up on reload.
  }
}

/**
 * Search rows for device songs, marked `device`. `romanize` makes the
 * romanized title and first line (from the lyrics WASM); before it has
 * loaded, the romanized forms are left empty and only Devanagari matches.
 */
export function deviceRows(
  songs: Song[],
  romanize: ((text: string) => string) | null,
  /** Takes chords out of a line (the engine's `stripChords`, task 2c-01); search ignores chords. */
  strip: (text: string) => string = (text) => text,
): SearchRow[] {
  return songs.map((song) => {
    const first =
      song.lyrics
        .split('\n')
        .map((l) => strip(l).trim())
        .find((l, i, all) => l !== '' && !(i === 0 && all.length > 1 && /^(पद|कोरस|verse|chorus)/i.test(l))) ?? '';
    return {
      id: song.id,
      t: song.title,
      tr: (song.titleRoman ?? (romanize ? romanize(song.title) : '')).toLowerCase(),
      f: first,
      fr: romanize ? romanize(first).toLowerCase() : '',
      n: song.songbooks.map((b) => b.entry).filter((e) => e !== ''),
      l: song.lang,
      g: song.tags,
      device: true,
    };
  });
}

export async function lastBackupAt(): Promise<string | null> {
  return (await get<string>('meta', LAST_BACKUP_KEY).catch(() => undefined)) ?? null;
}

export function markBackedUp(now = new Date().toISOString()): Promise<void> {
  return put('meta', now, LAST_BACKUP_KEY);
}

/** Has anything changed since the last backup (or was there never one)? */
export function needsBackup(songs: Song[], lastBackup: string | null): boolean {
  if (songs.length === 0) return false;
  if (lastBackup === null) return true;
  return songs.some((s) => s.updatedAt > lastBackup);
}

/** Same limits as the server (crates/songs), so a device song can be shared later. */
const MAX_TITLE = 200;
const MAX_LYRICS = 20_000;

export type DeviceProblem =
  | 'needTitle'
  | 'titleTooLong'
  | 'needLyrics'
  | 'lyricsTooLong'
  | 'notUnicode'
  | 'badTuneUrl'
  | 'badKey';

/**
 * Tidies a device song before it is stored: every text in NFC (hard rule
 * 2), titles trimmed. Returns the first rule it breaks, if any, with the
 * field to point at. `looksLikePreeti` comes from the lyrics engine.
 */
export function prepareDeviceSong(
  song: Song,
  looksLikePreeti: (text: string) => boolean,
): { song: Song } | { field: string; problem: DeviceProblem } {
  const nfc = (text: string) => text.normalize('NFC');
  const clean: Song = {
    ...song,
    title: nfc(song.title.trim()),
    titleRoman: song.titleRoman === null ? null : nfc(song.titleRoman.trim()) || null,
    songbooks: song.songbooks.map((b) => ({ name: nfc(b.name.trim()), entry: nfc(b.entry.trim()) })),
    authors: song.authors.map(nfc),
    copyright: nfc(song.copyright),
    lyrics: nfc(song.lyrics),
    lyricsRoman: song.lyricsRoman === null ? null : nfc(song.lyricsRoman),
  };
  if (clean.title === '') return { field: 'title', problem: 'needTitle' };
  if ([...clean.title].length > MAX_TITLE) return { field: 'title', problem: 'titleTooLong' };
  if (clean.lyrics.trim() === '') return { field: 'lyrics', problem: 'needLyrics' };
  if ([...clean.lyrics].length > MAX_LYRICS) return { field: 'lyrics', problem: 'lyricsTooLong' };
  const devanagari = /[ऀ-ॿ]/.test(clean.lyrics);
  if (looksLikePreeti(clean.lyrics) || (clean.lang === 'ne' && !devanagari)) {
    return { field: 'lyrics', problem: 'notUnicode' };
  }
  // The same rule as the server for a key (task 2c-01).
  if (clean.key !== null && clean.key.trim() !== '' && !isSongKey(clean.key)) {
    return { field: 'key', problem: 'badKey' };
  }
  // The same rule as the server for a tune link (task 2b-02).
  if (clean.tuneUrl !== null && clean.tuneUrl.trim() !== '' && !isTuneUrl(clean.tuneUrl)) {
    return { field: 'tuneUrl', problem: 'badTuneUrl' };
  }
  return { song: clean };
}
