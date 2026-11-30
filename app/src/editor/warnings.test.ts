import { describe, expect, it } from 'vitest';
import type { SearchRow } from '../lib/songs/types';
import { firstLyricLine, likelyDuplicates, longLines, visibleLength } from './warnings';

// Invented lines only (CLAUDE.md hard rule 10).

describe('long lines', () => {
  it('counts what readers see as letters', () => {
    // प्र is three code points but one letter cluster.
    expect(visibleLength('प्रभु')).toBeLessThan([...'प्रभु'].length);
    expect(visibleLength('abc')).toBe(3);
  });

  it('finds lines over the limit and skips labels', () => {
    const long = 'यो एउटा धेरै लामो नमुना पङ्क्ति हो जसले पाठ मिलाउने काम जाँच्छ र बेरिन्छ भने';
    const lyrics = ['पद १', 'छोटो पङ्क्ति', long].join('\n');
    expect(longLines(lyrics, [true, false, false])).toEqual([{ line: 3, length: visibleLength(long) }]);
    expect(longLines(lyrics, [true, false, false], 1000)).toEqual([]);
  });
});

describe('likely duplicates', () => {
  const rows: SearchRow[] = [
    { id: 's_a', t: 'प्रभु मेरो ज्योति', tr: 'prabhu mero jyoti', f: 'प्रभु तपाईं मेरो ज्योति हुनुहुन्छ', fr: '', n: ['1'], l: 'ne' },
    { id: 's_b', t: 'अर्को गीत', tr: 'arko git', f: 'अर्को पङ्क्ति', fr: '', n: [], l: 'ne' },
  ];
  const song = (title: string, firstLine = '', id: string | null = null, titleRoman = '') => ({ id, title, titleRoman, firstLine });

  it('matches the same title, spelled loosely', () => {
    // Short vowel signs instead of long ones, as people often type.
    expect(likelyDuplicates(song('प्रभु मेरो ज्योति'), rows)).toEqual([
      { id: 's_a', title: 'प्रभु मेरो ज्योति', number: '1', by: 'title' },
    ]);
    expect(likelyDuplicates(song('x', '', null, 'Prabhu  mero jyoti'), rows)[0]?.id).toBe('s_a');
  });

  it('matches the same first line under a different title', () => {
    // Short इ instead of long ई: search treats them as the same, so does this.
    const found = likelyDuplicates(song('नयाँ नाम', 'प्रभु तपाइं मेरो ज्योति हुनुहुन्छ'), rows);
    expect(found).toEqual([{ id: 's_a', title: 'प्रभु मेरो ज्योति', number: '1', by: 'firstLine' }]);
  });

  it('leaves out the song itself and finds nothing for a new song', () => {
    expect(likelyDuplicates(song('प्रभु मेरो ज्योति', '', 's_a'), rows)).toEqual([]);
    expect(likelyDuplicates(song('बिल्कुल नयाँ'), rows)).toEqual([]);
    expect(likelyDuplicates(song(''), rows)).toEqual([]);
  });
});

describe('first lyric line', () => {
  it('skips labels and blank lines', () => {
    expect(firstLyricLine('\nपद १\n  पहिलो पङ्क्ति \nदोस्रो', [false, true, false, false])).toBe('पहिलो पङ्क्ति');
    expect(firstLyricLine('', [])).toBe('');
  });
});
