// The full backup (docs/DATA_SHAPES.md section 9; task 1b-08): everything
// that exists only on this device, in one JSON file the user downloads and
// can restore here or on another device. It never goes over the network
// (hard rule 4).
//
// Restoring merges: for a song or list in both places, the newer copy
// (by `updatedAt`) wins, so restoring an old backup never undoes newer
// work. Favourites are added together, and so are the church's own tags
// (task 2b-01). Settings come from the backup.
import { getAll, writeTogether } from '../db/db';
import type { ServiceList } from '../lists/types';
import { loadPrefs, savePrefs, type UiPrefs } from '../settings/prefs';
import { announceDeviceChange, markBackedUp } from '../songs/device';
import { loadFavorites } from '../songs/prefs';
import { CHURCH_TAGS_KEY, cleanChurchTags, loadChurchTags, uniqueTags, type ChurchTags } from '../songs/tags';
import type { Song } from '../songs/types';

export const BACKUP_FORMAT = 'webpresent-backup';
export const BACKUP_VERSION = 1;
const FAVORITES_KEY = 'songs.favorites';

export interface Backup {
  format: typeof BACKUP_FORMAT;
  formatVersion: number;
  exportedAt: string;
  deviceSongs: Song[];
  serviceLists: ServiceList[];
  favorites: string[];
  /** The church's own tags on songs (task 2b-01). Older backups have none. */
  churchTags: ChurchTags;
  settings: UiPrefs;
}

/** Reads everything for a backup from this device. */
export async function buildBackup(now = new Date().toISOString()): Promise<Backup> {
  const [deviceSongs, serviceLists, favorites, churchTags] = await Promise.all([
    getAll<Song>('deviceSongs'),
    getAll<ServiceList>('lists'),
    loadFavorites(),
    loadChurchTags(),
  ]);
  return {
    format: BACKUP_FORMAT,
    formatVersion: BACKUP_VERSION,
    exportedAt: now,
    deviceSongs,
    serviceLists,
    favorites,
    churchTags,
    settings: loadPrefs(),
  };
}

/** The backup as a file, and the time saved as "last backup" (for the reminder). */
export async function backupBlob(now = new Date().toISOString()): Promise<{ blob: Blob; name: string }> {
  const backup = await buildBackup(now);
  const blob = new Blob([JSON.stringify(backup, null, 1)], { type: 'application/json' });
  await markBackedUp(now);
  return { blob, name: `backup-${now.slice(0, 10)}.json` };
}

export type BackupProblem = 'notJson' | 'notBackup' | 'newerVersion';

const isObject = (value: unknown): value is Record<string, unknown> =>
  typeof value === 'object' && value !== null && !Array.isArray(value);

function validSong(value: unknown): value is Song {
  return (
    isObject(value) &&
    typeof value.id === 'string' &&
    value.id.startsWith('d_') &&
    typeof value.title === 'string' &&
    typeof value.lyrics === 'string' &&
    typeof value.updatedAt === 'string' &&
    Array.isArray(value.songbooks) &&
    Array.isArray(value.order)
  );
}

function validList(value: unknown): value is ServiceList {
  return (
    isObject(value) &&
    typeof value.id === 'string' &&
    typeof value.title === 'string' &&
    typeof value.updatedAt === 'string' &&
    Array.isArray(value.items) &&
    isObject(value.settings)
  );
}

/**
 * Reads a backup file. Entries that are not the right shape are left out
 * (and counted) rather than refusing the whole file; text is put in NFC.
 */
export function readBackup(text: string): { backup: Backup; skipped: number } | { problem: BackupProblem } {
  let data: unknown;
  try {
    data = JSON.parse(text);
  } catch {
    return { problem: 'notJson' };
  }
  if (!isObject(data) || data.format !== BACKUP_FORMAT) return { problem: 'notBackup' };
  if (typeof data.formatVersion !== 'number' || data.formatVersion > BACKUP_VERSION) return { problem: 'newerVersion' };

  const songs = Array.isArray(data.deviceSongs) ? data.deviceSongs : [];
  const lists = Array.isArray(data.serviceLists) ? data.serviceLists : [];
  const deviceSongs = songs.filter(validSong).map((song) => ({
    ...song,
    title: song.title.normalize('NFC'),
    lyrics: song.lyrics.normalize('NFC'),
  }));
  const serviceLists = lists.filter(validList);
  const favorites = (Array.isArray(data.favorites) ? data.favorites : []).filter(
    (f): f is string => typeof f === 'string',
  );
  // Through the same checks as stored settings: unknown values become defaults.
  const raw = JSON.stringify(isObject(data.settings) ? data.settings : {});
  const settings = loadPrefs({ getItem: () => raw, setItem: () => {} });
  return {
    backup: {
      format: BACKUP_FORMAT,
      formatVersion: BACKUP_VERSION,
      exportedAt: typeof data.exportedAt === 'string' ? data.exportedAt : '',
      deviceSongs,
      serviceLists,
      favorites,
      churchTags: cleanChurchTags(data.churchTags),
      settings,
    },
    skipped: songs.length - deviceSongs.length + (lists.length - serviceLists.length),
  };
}

export interface RestorePlan {
  songs: { add: Song[]; update: Song[]; keep: number };
  lists: { add: ServiceList[]; update: ServiceList[]; keep: number };
  favorites: string[];
  churchTags: ChurchTags;
  settings: UiPrefs;
}

/** Pure: what restoring `backup` over what is here would do. */
export function planRestore(
  backup: Backup,
  current: { songs: Song[]; lists: ServiceList[]; favorites: string[]; churchTags?: ChurchTags },
): RestorePlan {
  const split = <T extends { id: string; updatedAt: string }>(incoming: T[], existing: T[]) => {
    const byId = new Map(existing.map((e) => [e.id, e]));
    const add: T[] = [];
    const update: T[] = [];
    let keep = 0;
    for (const item of incoming) {
      const here = byId.get(item.id);
      if (!here) add.push(item);
      else if (item.updatedAt > here.updatedAt) update.push(item);
      else keep += 1; // the copy here is the same or newer
    }
    return { add, update, keep };
  };
  return {
    songs: split(backup.deviceSongs, current.songs),
    lists: split(backup.serviceLists, current.lists),
    favorites: [...new Set([...current.favorites, ...backup.favorites])],
    churchTags: mergeChurchTags(current.churchTags ?? {}, backup.churchTags),
    settings: backup.settings,
  };
}

/** Each song's tags from both, each once (what is here first). */
function mergeChurchTags(here: ChurchTags, restored: ChurchTags): ChurchTags {
  const merged: ChurchTags = { ...here };
  for (const [id, tags] of Object.entries(restored)) merged[id] = uniqueTags([...(here[id] ?? []), ...tags]);
  return merged;
}

/** Reads what is here and plans the restore. */
export async function planRestoreHere(backup: Backup): Promise<RestorePlan> {
  const [songs, lists, favorites, churchTags] = await Promise.all([
    getAll<Song>('deviceSongs'),
    getAll<ServiceList>('lists'),
    loadFavorites(),
    loadChurchTags(),
  ]);
  return planRestore(backup, { songs, lists, favorites, churchTags });
}

/** Writes the plan in one transaction, then the settings. */
export async function applyRestore(plan: RestorePlan): Promise<void> {
  await writeTogether(['deviceSongs', 'lists', 'meta'], (open) => {
    for (const song of [...plan.songs.add, ...plan.songs.update]) open.deviceSongs.put(song);
    for (const list of [...plan.lists.add, ...plan.lists.update]) open.lists.put(list);
    open.meta.put(plan.favorites, FAVORITES_KEY);
    open.meta.put(plan.churchTags, CHURCH_TAGS_KEY);
  });
  savePrefs(plan.settings);
  announceDeviceChange();
}
