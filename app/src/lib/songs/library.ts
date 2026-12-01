// The public song library: downloaded once into IndexedDB, then used from
// there. Searching and showing a song never touch the network
// (CLAUDE.md hard rule 1); only the update check does.
import { get, writeTogether } from '../db/db';
import type { LibraryManifest, SearchRow, Song } from './types';

export interface LocalLibrary {
  version: number;
  rows: SearchRow[];
}

const VERSION_KEY = 'songs.version';
const INDEX_KEY = 'songs.index';

/** The library already on this device, or null on a first visit. */
export async function loadLocal(): Promise<LocalLibrary | null> {
  const [version, rows] = await Promise.all([get<number>('meta', VERSION_KEY), get<SearchRow[]>('meta', INDEX_KEY)]);
  if (version === undefined || rows === undefined) return null;
  return { version, rows };
}

/**
 * One full song, from this device: the public library, or for `d_` ids
 * the device-only library (task 1b-06).
 */
export function getSong(id: string): Promise<Song | undefined> {
  return get<Song>(id.startsWith('d_') ? 'deviceSongs' : 'songs', id);
}

export type FetchLike = (url: string, init?: RequestInit) => Promise<Pick<Response, 'ok' | 'status' | 'json'>>;

export interface RefreshResult {
  library: LocalLibrary;
  updated: boolean;
}

/**
 * Compare the server's manifest with the local version and download the
 * library if it is newer (or missing). The new songs, index, and version
 * are written in one transaction, so a failure leaves the old library whole.
 * Throws when offline; callers keep using the local library.
 */
export async function refreshFromNetwork(
  local: LocalLibrary | null,
  baseUrl: string,
  fetcher: FetchLike = (url, init) => fetch(url, init),
): Promise<RefreshResult> {
  const manifest = await fetchJson<LibraryManifest>(fetcher, `${baseUrl}songs/manifest.json`);
  if (local && local.version === manifest.version) return { library: local, updated: false };

  const [rows, all] = await Promise.all([
    fetchJson<SearchRow[]>(fetcher, `${baseUrl}songs/index.json`),
    fetchJson<{ songs: Song[] }>(fetcher, `${baseUrl}songs/all.json`),
  ]);
  if (!Array.isArray(rows) || !Array.isArray(all.songs)) {
    throw new Error('Song library files have an unexpected shape');
  }

  await storeLibrary(manifest.version, rows, all.songs);
  return { library: { version: manifest.version, rows }, updated: true };
}

/**
 * Replaces the library on this device: songs, search rows, and version,
 * in one transaction, so a failure leaves the old library whole. Used by
 * the update check and by a transfer file (task 2b-05).
 */
export async function storeLibrary(version: number, rows: SearchRow[], songs: Song[]): Promise<void> {
  await writeTogether(['meta', 'songs'], (stores) => {
    stores.songs.clear();
    for (const song of songs) stores.songs.put(song);
    stores.meta.put(rows, INDEX_KEY);
    stores.meta.put(version, VERSION_KEY);
  });
}

async function fetchJson<T>(fetcher: FetchLike, url: string): Promise<T> {
  // no-cache: always ask the server, so a new version is noticed. The
  // browser still revalidates instead of downloading unchanged files.
  const response = await fetcher(url, { cache: 'no-cache' });
  if (!response.ok) throw new Error(`${url}: HTTP ${response.status}`);
  return (await response.json()) as T;
}
