import { describe, expect, it } from 'vitest';
import type { ParsedSong } from '../lyrics';
import type { Song } from '../songs/types';
import { passageSheet, songSheet } from './sheet';

// Invented text only (CLAUDE.md hard rule 10).
const parsed: ParsedSong = {
  sections: [
    { name: 'v1', label: null, stanzas: [{ lines: ['पहिलो पङ्क्ति', 'दोस्रो पङ्क्ति'], roman: null }] },
    { name: 'c1', label: 'कोरस', stanzas: [{ lines: ['कोरस पङ्क्ति'], roman: null }] },
    { name: 'v2', label: 'पद २', stanzas: [{ lines: ['तेस्रो'], roman: null }, { lines: ['चौथो'], roman: null }] },
  ],
  warnings: [],
};

const song: Song = {
  id: 's_namuna',
  title: 'नमूना गीत',
  titleRoman: 'Namuna git',
  lang: 'ne',
  songbooks: [{ name: 'Book', entry: '12' }],
  authors: ['A', 'B'],
  copyright: '[COPYRIGHT]',
  license: 'permission',
  tags: [],
  tuneUrl: null,
  lyrics: '(parsed above)',
  lyricsRoman: null,
  order: ['v1', 'c1', 'v2', 'c1'],
  version: 1,
  updatedAt: '',
};

describe('song sheets', () => {
  it('follows the song order and marks a section sung again', () => {
    const sheet = songSheet(song, parsed);
    expect(sheet.blocks.map((b) => [b.label, b.again])).toEqual([
      ['पद १', false],
      ['कोरस', false],
      ['पद २', false],
      ['कोरस', true],
    ]);
    // A repeat keeps its words, so the page can write it out in full when asked.
    expect(sheet.blocks[3]?.stanzas).toEqual([['कोरस पङ्क्ति']]);
    expect(sheet.blocks[2]?.stanzas).toEqual([['तेस्रो'], ['चौथो']]);
    expect(sheet).toMatchObject({ title: 'नमूना गीत', number: '12', authors: ['A', 'B'], copyright: '[COPYRIGHT]' });
  });

  it('uses the service order when one is given, and skips unknown names', () => {
    const sheet = songSheet(song, parsed, ['c1', 'x9', 'v1']);
    expect(sheet.blocks.map((b) => b.label)).toEqual(['कोरस', 'पद १']);
  });

  it('prints each section once, as written, when there is no order', () => {
    const sheet = songSheet({ ...song, order: [], lang: 'en', songbooks: [] }, parsed);
    expect(sheet.blocks.map((b) => b.label)).toEqual(['Verse 1', 'कोरस', 'पद २']);
    expect(sheet.number).toBeNull();
  });
});

describe('passage sheets', () => {
  it('lists the verses with their numbers, leaving out empty ones', () => {
    const sheet = passageSheet('Sample 1:1-4', ['one', 'two', '', 'four', 'five'], 1, 4, (n) => String(n));
    expect(sheet.verses).toEqual([
      { number: '1', text: 'one' },
      { number: '2', text: 'two' },
      { number: '4', text: 'four' },
    ]);
  });

  it('stops at the end of the chapter', () => {
    expect(passageSheet('Sample', ['one'], 1, 9, String).verses).toHaveLength(1);
  });
});
