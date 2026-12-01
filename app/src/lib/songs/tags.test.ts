import { describe, expect, it } from 'vitest';
import {
  MAX_TAGS,
  cleanChurchTags,
  collections,
  inCollection,
  parseTags,
  setChurchTags,
  tagKey,
  tagsOf,
  type ChurchTags,
} from './tags';
import type { SearchRow } from './types';

// Invented titles and tags (CLAUDE.md hard rule 10).
const row = (id: string, g?: string[]): SearchRow => ({ id, t: id, tr: id, f: '', fr: '', n: [], l: 'en', ...(g ? { g } : {}) });

describe('tag keys', () => {
  it('ignores case, spaces, and Devanagari spelling differences', () => {
    expect(tagKey(' Christmas ')).toBe(tagKey('christmas'));
    expect(tagKey('Holy  Communion')).toBe(tagKey('holy communion'));
    expect(tagKey('क्रिसमस')).toBe(tagKey('क्रीसमस'));
    expect(tagKey('Christmas')).not.toBe(tagKey('Easter'));
  });

  it('reads a typed list: commas, spaces, repeats, empties, the limit', () => {
    expect(parseTags(' Christmas, christmas ,, बालबालिका ,Communion')).toEqual(['Christmas', 'बालबालिका', 'Communion']);
    expect(parseTags('')).toEqual([]);
    expect(parseTags(Array.from({ length: 30 }, (_, i) => `t${i}`).join(','))).toHaveLength(MAX_TAGS);
  });
});

describe('collections', () => {
  const rows = [row('a', ['Christmas', 'Children']), row('b', ['christmas']), row('c'), row('d', ['Communion'])];
  const church: ChurchTags = { c: ['Youth', 'Christmas'], b: ['Youth'] };

  it('joins a song’s own tags and the church’s, each once', () => {
    expect(tagsOf(rows[0]!, church)).toEqual(['Christmas', 'Children']);
    expect(tagsOf(rows[2]!, church)).toEqual(['Youth', 'Christmas']);
    expect(tagsOf(rows[1]!, church)).toEqual(['christmas', 'Youth']);
  });

  it('lists every tag in use with its song count, sorted by name', () => {
    expect(collections(rows, church)).toEqual([
      { key: 'children', name: 'Children', count: 1 },
      { key: 'christmas', name: 'Christmas', count: 3 },
      { key: 'communion', name: 'Communion', count: 1 },
      { key: 'youth', name: 'Youth', count: 2 },
    ]);
    expect(collections([], {})).toEqual([]);
  });

  it('finds the songs in a collection by its key', () => {
    expect(rows.filter((r) => inCollection(r, church, 'christmas')).map((r) => r.id)).toEqual(['a', 'b', 'c']);
    expect(rows.filter((r) => inCollection(r, church, 'youth')).map((r) => r.id)).toEqual(['b', 'c']);
  });
});

describe('the church’s own tags', () => {
  it('adds tags to a song, without repeating its own', () => {
    const next = setChurchTags({}, row('a', ['Christmas']), ['christmas', 'Youth']);
    expect(next).toEqual({ a: ['Youth'] });
  });

  it('removes a song left with no tags, and does not change the old value', () => {
    const before: ChurchTags = { a: ['Youth'], b: ['Youth'] };
    expect(setChurchTags(before, row('a'), [])).toEqual({ b: ['Youth'] });
    expect(before).toEqual({ a: ['Youth'], b: ['Youth'] });
  });

  it('cleans a stored or restored value', () => {
    expect(cleanChurchTags({ a: ['Youth', 'youth', 7], b: 'Youth', c: [] })).toEqual({ a: ['Youth'] });
    expect(cleanChurchTags(null)).toEqual({});
    expect(cleanChurchTags(['a'])).toEqual({});
  });
});
