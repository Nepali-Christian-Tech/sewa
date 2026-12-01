// Tags and collections (task 2b-01). A song's own tags (`Song.tags`) are
// set by editors and published with it; a church can add its own tags to
// any song, kept on this device only (hard rule 4) and in the full backup.
// Every tag in use is a collection the operator can open from the search
// box. Pure functions, unit tested; storage at the end.
import { get, put } from '../db/db';
import { hasDevanagari, looseDevanagari } from './normalize';
import type { SearchRow } from './types';

/** At most this many tags per song, and letters per tag (the song rules allow 20 tags). */
export const MAX_TAGS = 20;
export const MAX_TAG_LENGTH = 60;

/** A church's own tags: song id → tags. */
export type ChurchTags = Record<string, string[]>;

/**
 * The key two tags are compared by: "Christmas" and "christmas" are one
 * tag, and Devanagari spellings fold the same way as in song search.
 */
export function tagKey(tag: string): string {
  const text = tag.normalize('NFC').trim();
  return hasDevanagari(text) ? looseDevanagari(text) : text.toLowerCase().replace(/\s+/g, ' ');
}

/** Tags as typed ("Christmas, communion"): trimmed, NFC, each once, within the limits. */
export function parseTags(text: string): string[] {
  return uniqueTags(text.split(/[,،]/));
}

/** Tags trimmed, NFC, each once (the first spelling kept), within the limits. */
export function uniqueTags(tags: string[]): string[] {
  const seen = new Set<string>();
  const out: string[] = [];
  for (const raw of tags) {
    const tag = raw.normalize('NFC').trim().replace(/\s+/g, ' ').slice(0, MAX_TAG_LENGTH);
    const key = tagKey(tag);
    if (!key || seen.has(key)) continue;
    seen.add(key);
    out.push(tag);
    if (out.length === MAX_TAGS) break;
  }
  return out;
}

/** All of a song's tags: its own, then the church's (each once). */
export function tagsOf(row: SearchRow, church: ChurchTags): string[] {
  return uniqueTags([...(row.g ?? []), ...(church[row.id] ?? [])]);
}

export interface Collection {
  key: string;
  /** As first written. */
  name: string;
  /** How many songs have it. */
  count: number;
}

/** Every tag in use, as a collection, sorted by name. */
export function collections(rows: SearchRow[], church: ChurchTags): Collection[] {
  const byKey = new Map<string, Collection>();
  for (const row of rows) {
    for (const tag of tagsOf(row, church)) {
      const key = tagKey(tag);
      const found = byKey.get(key);
      if (found) found.count += 1;
      else byKey.set(key, { key, name: tag, count: 1 });
    }
  }
  return [...byKey.values()].sort((a, b) => a.name.localeCompare(b.name));
}

/** Does the song belong to the collection? */
export function inCollection(row: SearchRow, church: ChurchTags, key: string): boolean {
  return tagsOf(row, church).some((tag) => tagKey(tag) === key);
}

/**
 * The church's tags for one song, changed. Tags the song already has of
 * its own are not repeated; a song left with none is removed.
 */
export function setChurchTags(church: ChurchTags, row: Pick<SearchRow, 'id' | 'g'>, tags: string[]): ChurchTags {
  const own = new Set((row.g ?? []).map(tagKey));
  const extra = uniqueTags(tags).filter((tag) => !own.has(tagKey(tag)));
  const next = { ...church };
  if (extra.length > 0) next[row.id] = extra;
  else delete next[row.id];
  return next;
}

// --- Storage: one value in IndexedDB `meta`, like favourites ---

/** The IndexedDB `meta` key; the full backup restores it too. */
export const CHURCH_TAGS_KEY = 'songs.churchTags';

/** Only song ids with lists of text: anything else (an old or broken value) is left out. */
export function cleanChurchTags(value: unknown): ChurchTags {
  if (typeof value !== 'object' || value === null || Array.isArray(value)) return {};
  const out: ChurchTags = {};
  for (const [id, tags] of Object.entries(value)) {
    if (!Array.isArray(tags)) continue;
    const clean = uniqueTags(tags.filter((t): t is string => typeof t === 'string'));
    if (clean.length > 0) out[id] = clean;
  }
  return out;
}

export async function loadChurchTags(): Promise<ChurchTags> {
  return cleanChurchTags(await get<unknown>('meta', CHURCH_TAGS_KEY).catch(() => undefined));
}

export function saveChurchTags(tags: ChurchTags): Promise<void> {
  return put('meta', tags, CHURCH_TAGS_KEY);
}
