import { describe, expect, it } from 'vitest';
import { applyDetails, emptyDetailsChange, isEmptyChange, toServerChange } from './bulkDetails';
import type { Song } from '../lib/songs/types';

// An invented song (CLAUDE.md rule 10).
const SONG: Song = {
  id: 'd_sample-abc123',
  title: 'Sample',
  titleRoman: null,
  lang: 'en',
  songbooks: [{ name: 'Old book', entry: '12' }],
  authors: ['A. Writer'],
  copyright: '© Someone',
  license: 'unknown',
  tags: [],
  tuneUrl: null,
  key: null,
  lyrics: 'Verse 1\nline one',
  lyricsRoman: null,
  order: [],
  version: 3,
  updatedAt: '2026-11-01T00:00:00Z',
};

describe('applyDetails', () => {
  it('changes nothing for an empty change', () => {
    const change = emptyDetailsChange();
    expect(isEmptyChange(change)).toBe(true);
    expect(applyDetails(SONG, change)).toEqual(SONG);
  });

  it('renames the songbook but keeps each song its number', () => {
    const out = applyDetails(SONG, { ...emptyDetailsChange(), songbook: '  New book ' });
    expect(out.songbooks).toEqual([{ name: 'New book', entry: '12' }]);
    const none = applyDetails({ ...SONG, songbooks: [] }, { ...emptyDetailsChange(), songbook: 'New book' });
    expect(none.songbooks).toEqual([{ name: 'New book', entry: '' }]);
  });

  it('sets license, authors, and copyright only when given', () => {
    const out = applyDetails(SONG, { songbook: '', license: 'public-domain', authors: 'One, , Two ', copyright: '' });
    expect(out.license).toBe('public-domain');
    expect(out.authors).toEqual(['One', 'Two']);
    expect(out.copyright).toBe('© Someone');
    expect(out.songbooks).toEqual(SONG.songbooks);
  });

  it('does not change the input song', () => {
    applyDetails(SONG, { songbook: 'X', license: 'permission', authors: 'Y', copyright: 'Z' });
    expect(SONG.license).toBe('unknown');
    expect(SONG.songbooks[0]?.name).toBe('Old book');
  });
});

describe('toServerChange', () => {
  it('sends only the fields that set something', () => {
    expect(toServerChange(emptyDetailsChange())).toEqual({});
    expect(
      toServerChange({ songbook: ' ', license: 'public-domain', authors: ' A , ,B', copyright: ' [COPYRIGHT] ' }),
    ).toEqual({ license: 'public-domain', authors: ['A', 'B'], copyright: '[COPYRIGHT]' });
  });

  it('stores text as NFC (hard rule 2)', () => {
    const decomposed = 'का'.normalize('NFD');
    expect(toServerChange({ ...emptyDetailsChange(), copyright: decomposed }).copyright).toBe(decomposed.normalize('NFC'));
  });
});
