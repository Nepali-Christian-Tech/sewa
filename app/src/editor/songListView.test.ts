import { describe, expect, it } from 'vitest';
import type { SongSummary } from '../lib/api/client';
import { inTab, matches, needsRights, tabCounts, visibleSongs } from './songListView';

// Invented titles (CLAUDE.md hard rule 10).
function song(over: Partial<SongSummary>): SongSummary {
  return {
    id: 's_x',
    title: 'नमूना',
    titleRoman: 'Namuna',
    number: null,
    status: 'published',
    version: 1,
    updatedBy: null,
    updatedAt: '2026-11-01T00:00:00Z',
    pending: false,
    license: 'permission',
    hasCopyright: true,
    ...over,
  };
}

const songs = [
  song({ id: 's_ujyalo-bato', title: 'उज्यालो बाटो', titleRoman: 'Ujyaalo baato', number: '10', status: 'changed' }),
  song({ id: 's_sanjh', title: 'साँझको गीत', titleRoman: 'Saanjhko geet', status: 'draft', pending: true }),
  song({ id: 's_himal', title: 'हिमालको बत्ती', titleRoman: 'Himaalko batti', number: '2' }),
  song({ id: 's_morning-bell', title: 'Morning bell', titleRoman: null, number: '7', status: 'draft', hasCopyright: false }),
];

describe('status tabs', () => {
  it('a waiting song counts under Waiting and under its own status', () => {
    expect(inTab(songs[1]!, 'pending')).toBe(true);
    expect(inTab(songs[1]!, 'draft')).toBe(true);
    expect(inTab(songs[1]!, 'published')).toBe(false);
  });

  it('counts every tab', () => {
    expect(tabCounts(songs)).toEqual({ all: 4, draft: 2, changed: 1, pending: 1, published: 1, rights: 1 });
    expect(tabCounts([])).toEqual({ all: 0, draft: 0, changed: 0, pending: 0, published: 0, rights: 0 });
  });

  it('Missing copyright: no copyright line, or a license that cannot be published', () => {
    expect(needsRights(song({}))).toBe(false);
    expect(needsRights(song({ license: 'public-domain' }))).toBe(false);
    expect(needsRights(song({ hasCopyright: false }))).toBe(true);
    expect(needsRights(song({ license: 'unknown' }))).toBe(true);
    expect(inTab(songs[3]!, 'rights')).toBe(true);
  });
});

describe('search', () => {
  it('finds by number exactly, not by part of it', () => {
    expect(matches(songs[0]!, '10')).toBe(true);
    expect(matches(songs[0]!, '1')).toBe(false);
  });

  it('finds by Devanagari, loose roman, and the romanized title', () => {
    expect(matches(songs[0]!, 'उज्यालो')).toBe(true);
    expect(matches(songs[0]!, 'ujyalo')).toBe(true);
    expect(matches(songs[2]!, 'himal')).toBe(true);
    expect(matches(songs[3]!, 'morning')).toBe(true);
    expect(matches(songs[3]!, 'himal')).toBe(false);
  });

  it('an empty query matches everything', () => {
    expect(matches(songs[0]!, '  ')).toBe(true);
  });
});

describe('visibleSongs', () => {
  it('keeps the server order (newest change first) when sorting by last changed', () => {
    expect(visibleSongs(songs, 'all', '', 'changed').map((s) => s.id)).toEqual(songs.map((s) => s.id));
  });

  it('sorts numbers as numbers, songs without a number last', () => {
    expect(visibleSongs(songs, 'all', '', 'number').map((s) => s.number)).toEqual(['2', '7', '10', null]);
  });

  it('sorts titles by their roman form, mixing scripts', () => {
    expect(visibleSongs(songs, 'all', '', 'title').map((s) => s.id)).toEqual([
      's_himal',
      's_morning-bell',
      's_sanjh',
      's_ujyalo-bato',
    ]);
  });

  it('filters by tab and query together', () => {
    expect(visibleSongs(songs, 'draft', 'morning', 'changed').map((s) => s.id)).toEqual(['s_morning-bell']);
    expect(visibleSongs(songs, 'published', 'morning', 'changed')).toEqual([]);
  });

  it('does not change the list it is given', () => {
    const copy = [...songs];
    visibleSongs(songs, 'all', '', 'number');
    expect(songs).toEqual(copy);
  });
});
