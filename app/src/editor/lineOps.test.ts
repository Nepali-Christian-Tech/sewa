import { describe, expect, it } from 'vitest';
import {
  countMatches,
  countVerses,
  deleteLines,
  duplicateLines,
  joinLines,
  makeSection,
  moveLines,
  replaceAll,
  selectedLines,
  splitLine,
  splitLongLines,
  verseLabel,
} from './lineOps';

// Invented sample lines only (CLAUDE.md rule 10).
const TEXT = ['one', 'two', 'three', 'four'].join('\n');

describe('selectedLines', () => {
  it('finds the lines a selection covers', () => {
    // "two" starts at 4, "three" ends at 13.
    expect(selectedLines(TEXT, 5, 12)).toEqual({ first: 1, last: 2 });
  });

  it('does not take a line the selection only touches at its start', () => {
    // From the start of "two" to the start of "four".
    expect(selectedLines(TEXT, 4, 14)).toEqual({ first: 1, last: 2 });
  });

  it('treats a caret as its own line', () => {
    expect(selectedLines(TEXT, 9, 9)).toEqual({ first: 2, last: 2 });
  });
});

describe('makeSection', () => {
  it('puts a label above with a blank line before it, and selects the label', () => {
    const out = makeSection(TEXT, { first: 2, last: 3 }, 'Verse 2');
    expect(out.text).toBe(['one', 'two', '', 'Verse 2', 'three', 'four'].join('\n'));
    expect(out.text.slice(out.selStart, out.selEnd)).toBe('Verse 2');
  });

  it('adds no blank line at the top or after a blank line', () => {
    expect(makeSection(TEXT, { first: 0, last: 0 }, 'Verse 1').text.split('\n')[0]).toBe('Verse 1');
    const out = makeSection('a\n\nb', { first: 2, last: 2 }, 'Chorus');
    expect(out.text).toBe('a\n\nChorus\nb');
  });

  it('numbers labels in the song language', () => {
    expect(verseLabel('ne', 3)).toBe('पद ३');
    expect(verseLabel('en', 12)).toBe('Verse 12');
    expect(countVerses('पद १\nx\n\nVerse 2\ny\nChorus')).toBe(2);
  });
});

describe('splitting and joining', () => {
  it('splits at the space nearest the middle', () => {
    expect(splitLine('aaa bbb ccc ddd')).toEqual(['aaa bbb', 'ccc ddd']);
    expect(splitLine('nospace')).toEqual(['nospace']);
  });

  it('splits only lines over the limit', () => {
    const out = splitLongLines('short\nthis line is rather long', { first: 0, last: 1 }, 10);
    expect(out.text).toBe('short\nthis line is\nrather long');
    expect(out.text.slice(out.selStart, out.selEnd)).toBe('short\nthis line is\nrather long');
  });

  it('joins lines with single spaces and drops blank ones', () => {
    const out = joinLines('a\n  b \n\nc\nd', { first: 0, last: 3 });
    expect(out.text).toBe('a b c\nd');
  });
});

describe('duplicate, move, delete', () => {
  it('duplicates after the block and selects the copy', () => {
    const out = duplicateLines(TEXT, { first: 1, last: 2 });
    expect(out.text).toBe(['one', 'two', 'three', 'two', 'three', 'four'].join('\n'));
    expect(out.text.slice(out.selStart, out.selEnd)).toBe('two\nthree');
  });

  it('moves a block up and down, and not past the edges', () => {
    expect(moveLines(TEXT, { first: 1, last: 2 }, -1).text).toBe('two\nthree\none\nfour');
    expect(moveLines(TEXT, { first: 1, last: 2 }, 1).text).toBe('one\nfour\ntwo\nthree');
    expect(moveLines(TEXT, { first: 0, last: 1 }, -1).text).toBe(TEXT);
    expect(moveLines(TEXT, { first: 3, last: 3 }, 1).text).toBe(TEXT);
  });

  it('deletes lines and leaves the caret where they were', () => {
    const out = deleteLines(TEXT, { first: 1, last: 2 });
    expect(out.text).toBe('one\nfour');
    expect(out.selStart).toBe(4);
    expect(deleteLines('only', { first: 0, last: 0 }).text).toBe('');
  });
});

describe('find and replace', () => {
  it('counts and replaces exact text everywhere', () => {
    expect(countMatches('a.b.a', 'a')).toBe(2);
    expect(countMatches('a.b', '')).toBe(0);
    // No patterns: a dot is a dot.
    expect(replaceAll('a.b.a', '.', '-')).toEqual({ text: 'a-b-a', count: 2 });
    expect(replaceAll('abc', 'x', 'y')).toEqual({ text: 'abc', count: 0 });
  });
});
