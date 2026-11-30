import { describe, expect, it } from 'vitest';
import { prepareIndex, search } from './search';
import type { SearchRow } from './types';

// Invented rows (CLAUDE.md hard rule 10).
const rows: SearchRow[] = [
  { id: 's1', t: 'प्रभु मेरो ज्योति', tr: 'prabhu mero jyoti', f: 'प्रभु तपाईं मेरो ज्योति हुनुहुन्छ', fr: 'prabhu tapain mero jyoti hunuhunchha', n: ['1'], l: 'ne' },
  { id: 's2', t: 'येशू नाम मीठो', tr: 'yeshu naam mitho', f: 'येशू नाम कति मीठो', fr: 'yeshu naam kati mitho', n: ['2'], l: 'ne' },
  { id: 's3', t: 'हल्लेलूयाह गाऔं', tr: 'halleluyah gaaun', f: 'हल्लेलूयाह, प्रभुलाई गाऔं', fr: 'halleluyah, prabhulai gaaun', n: ['3'], l: 'ne' },
  { id: 's4', t: 'शान्तिको राजा', tr: 'shantiko raja', f: 'शान्तिको राजा आउनुभयो', fr: 'shantiko raja aaunubhayo', n: ['12', '120'], l: 'ne' },
  { id: 's5', t: 'Morning Light', tr: 'morning light', f: 'Morning light is breaking', fr: 'morning light is breaking', n: ['21'], l: 'en' },
];
const index = prepareIndex(rows);
const ids = (query: string) => search(index, query).map((r) => r.id);

describe('search', () => {
  it('finds by Devanagari title', () => {
    expect(ids('प्रभु')[0]).toBe('s1');
    expect(ids('शान्ति')).toEqual(['s4']);
  });

  it('finds by romanized text, loosely', () => {
    expect(ids('prabhu')[0]).toBe('s1');
    expect(ids('yesu nam')).toEqual(['s2']);
    expect(ids('santiko')).toEqual(['s4']);
    expect(ids('haleluya')).toEqual(['s3']);
    expect(ids('halleluyah')).toEqual(['s3']);
  });

  it('finds by loose Devanagari spelling', () => {
    expect(ids('येशु नाम मिठो')).toEqual(['s2']);
  });

  it('ranks title matches above first-line matches', () => {
    // "prabhu" is in s1's title and only in s3's first line.
    expect(ids('prabhu')).toEqual(['s1', 's3']);
  });

  it('needs every word to match', () => {
    expect(ids('prabhu raja')).toEqual([]);
    expect(ids('mero jyoti')).toEqual(['s1']);
  });

  it('finds by number, exact first, with either digit set', () => {
    expect(ids('12')).toEqual(['s4']);
    expect(ids('१२')).toEqual(['s4']);
    expect(ids('1')).toEqual(['s1', 's4']); // exact "1", then "12"/"120"
    expect(ids('2')).toEqual(['s2', 's5']);
  });

  it('finds English songs by title', () => {
    expect(ids('morning')).toEqual(['s5']);
  });

  it('returns nothing for empty or punctuation-only queries', () => {
    expect(ids('')).toEqual([]);
    expect(ids('  ,, ')).toEqual([]);
  });

  it('respects the limit', () => {
    expect(search(index, 'a', 2).length).toBeLessThanOrEqual(2);
  });
});

describe('search speed', () => {
  it('searches 3000 songs well under 50 ms', () => {
    const many: SearchRow[] = [];
    for (let i = 0; i < 3000; i++) {
      many.push({
        id: `s${i}`,
        t: `नमुना गीत ${i} प्रभु`,
        tr: `namuna git ${i} prabhu`,
        f: `यो नमुना पङ्क्ति ${i} हो`,
        fr: `yo namuna pankti ${i} ho`,
        n: [String(i)],
        l: 'ne',
      });
    }
    const big = prepareIndex(many);
    search(big, 'prabhu'); // warm up

    // Median of several runs per query, so one run slowed by other tests
    // running in parallel does not fail the check.
    const median = (q: string) => {
      const times: number[] = [];
      for (let i = 0; i < 7; i++) {
        const start = performance.now();
        search(big, q);
        times.push(performance.now() - start);
      }
      return times.sort((a, b) => a - b)[3] ?? Infinity;
    };
    const worst = Math.max(...['prabhu', 'प्रभु', '123', 'namuna git', 'zzz'].map(median));
    // Target: under 50 ms on a slow laptop, about 5x slower than a dev machine.
    expect(worst).toBeLessThan(10);
  });
});
