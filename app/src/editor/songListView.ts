// The shared song list's view (task 1d-07): which songs a status tab
// shows, how many each tab holds, the search, and the sort order. Pure
// functions, so they are unit tested without a page.

import type { SongSummary } from '../lib/api/client';
import { looseDevanagari, looseRoman } from '../lib/songs/normalize';

/** The status tabs, in the order they are shown. `rights`: missing copyright (task 1d-08). */
export const TABS = ['all', 'draft', 'changed', 'pending', 'published', 'rights'] as const;
export type Tab = (typeof TABS)[number];

export type Sort = 'changed' | 'number' | 'title';

/**
 * Cannot be published yet for want of rights: no copyright line, or a
 * license other than permission or public domain (the publish rules in
 * crates/songs).
 */
export function needsRights(song: SongSummary): boolean {
  return !song.hasCopyright || (song.license !== 'permission' && song.license !== 'public-domain');
}

/** Does this song belong under the tab? A waiting song is also a draft or changed. */
export function inTab(song: SongSummary, tab: Tab): boolean {
  switch (tab) {
    case 'all':
      return true;
    case 'pending':
      return song.pending;
    case 'rights':
      return needsRights(song);
    default:
      return song.status === tab;
  }
}

export function tabCounts(songs: readonly SongSummary[]): Record<Tab, number> {
  const counts = { all: 0, draft: 0, changed: 0, pending: 0, published: 0, rights: 0 };
  for (const song of songs) {
    for (const tab of TABS) if (inTab(song, tab)) counts[tab] += 1;
  }
  return counts;
}

/**
 * Loose matching, the same way as the operator's search: number exactly,
 * the title in Devanagari or roman letters, or the romanized title.
 */
export function matches(song: SongSummary, query: string): boolean {
  const q = query.trim();
  if (!q) return true;
  if ((song.number ?? '') === q) return true;
  const devanagari = looseDevanagari(q);
  if (devanagari && looseDevanagari(song.title).includes(devanagari)) return true;
  const roman = looseRoman(q);
  if (!roman) return false;
  return (
    looseRoman(song.title).includes(roman) ||
    looseRoman(song.titleRoman ?? '').includes(roman) ||
    song.id.includes(roman.replace(/\s+/g, '-'))
  );
}

/** Songbook numbers sort as numbers (2 before 10); songs without one go last. */
function byNumber(a: SongSummary, b: SongSummary): number {
  if (a.number === b.number) return 0;
  if (a.number === null) return 1;
  if (b.number === null) return -1;
  return a.number.localeCompare(b.number, undefined, { numeric: true });
}

/** Titles by their roman form, so Devanagari and English titles share one order. */
function byTitle(a: SongSummary, b: SongSummary): number {
  return (a.titleRoman || a.title).localeCompare(b.titleRoman || b.title, undefined, { sensitivity: 'base' });
}

/** The server sends newest change first; the other orders keep that as the tie-break. */
export function visibleSongs(songs: readonly SongSummary[], tab: Tab, query: string, sort: Sort): SongSummary[] {
  const shown = songs.filter((s) => inTab(s, tab) && matches(s, query));
  if (sort === 'number') shown.sort(byNumber);
  else if (sort === 'title') shown.sort(byTitle);
  return shown;
}
