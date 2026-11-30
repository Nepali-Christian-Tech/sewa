import { describe, expect, it } from 'vitest';
import { buildBibleSlides, chapterReference, formatReference, resolveReference } from './passage';
import type { ParsedReference } from './reference';
import type { BookFile, ManifestBook, Reference } from './types';

// Invented text only (CLAUDE.md hard rule 10).
const john: ManifestBook = { id: 'JHN', name: 'यूहन्ना', nameEn: 'John', aliases: [], chapters: 2 };
const book: BookFile = {
  book: 'JHN',
  chapters: [
    ['one', 'two', 'three', 'four', 'five'],
    ['a', '', 'c'],
  ],
};
const parsed = (chapter: number, verseStart: number | null, verseEnd: number | null): ParsedReference => ({
  book: john,
  chapter,
  verseStart,
  verseEnd,
});
const ref = (chapter: number, verseStart: number, verseEnd: number): Reference => ({
  translation: 't',
  book: 'JHN',
  chapter,
  verseStart,
  verseEnd,
});

describe('resolveReference', () => {
  it('keeps a reference that fits', () => {
    expect(resolveReference('t', parsed(1, 2, 4), book)).toEqual(ref(1, 2, 4));
  });

  it('makes a chapter alone the whole chapter', () => {
    expect(resolveReference('t', parsed(1, null, null), book)).toEqual(ref(1, 1, 5));
  });

  it('cuts an end past the last verse', () => {
    expect(resolveReference('t', parsed(1, 4, 99), book)).toEqual(ref(1, 4, 5));
  });

  it('rejects a start past the end or a missing chapter', () => {
    expect(resolveReference('t', parsed(1, 6, 6), book)).toBeNull();
    expect(resolveReference('t', parsed(3, 1, 1), book)).toBeNull();
  });
});

describe('chapterReference', () => {
  it('gives the whole neighbouring chapter, or null past the ends', () => {
    expect(chapterReference(ref(1, 2, 3), 2, book)).toEqual(ref(2, 1, 3));
    expect(chapterReference(ref(1, 2, 3), 0, book)).toBeNull();
    expect(chapterReference(ref(2, 1, 3), 3, book)).toBeNull();
  });
});

describe('formatReference', () => {
  it('writes Devanagari digits for a Nepali translation', () => {
    expect(formatReference('यूहन्ना', 3, 16, 18, 'ne')).toBe('यूहन्ना ३:१६-१८');
    expect(formatReference('यूहन्ना', 3, 16, 16, 'ne')).toBe('यूहन्ना ३:१६');
    expect(formatReference('यूहन्ना', 3, null, null, 'ne')).toBe('यूहन्ना ३');
  });

  it('keeps Latin digits for other languages', () => {
    expect(formatReference('John', 3, 16, 18, 'en')).toBe('John 3:16-18');
  });
});

describe('buildBibleSlides', () => {
  const options = { bookName: 'यूहन्ना', lang: 'ne', versesPerSlide: 1, showReference: true };

  it('makes one slide per verse with its own reference', () => {
    const slides = buildBibleSlides(book, ref(1, 2, 3), options);
    expect(slides.map((s) => s.lines)).toEqual([['two'], ['three']]);
    expect(slides.map((s) => s.reference)).toEqual(['यूहन्ना १:२', 'यूहन्ना १:३']);
    expect(slides[0]).toMatchObject({ kind: 'bible', roman: null, verseStart: 2, verseEnd: 2 });
  });

  it('groups verses and numbers each line when there are several per slide', () => {
    const slides = buildBibleSlides(book, ref(1, 1, 5), { ...options, versesPerSlide: 2 });
    expect(slides.map((s) => s.lines)).toEqual([['१ one', '२ two'], ['३ three', '४ four'], ['५ five']]);
    expect(slides.map((s) => s.reference)).toEqual(['यूहन्ना १:१-२', 'यूहन्ना १:३-४', 'यूहन्ना १:५']);
  });

  it('leaves the reference off when asked', () => {
    const slides = buildBibleSlides(book, ref(1, 1, 1), { ...options, showReference: false });
    expect(slides[0]?.reference).toBeNull();
  });

  it('skips empty (joined) verses', () => {
    const slides = buildBibleSlides(book, ref(2, 1, 3), options);
    expect(slides.map((s) => s.lines)).toEqual([['a'], ['c']]);
  });

  it('uses Latin digits for a non-Nepali translation', () => {
    const slides = buildBibleSlides(book, ref(1, 1, 2), { ...options, lang: 'en', bookName: 'John', versesPerSlide: 2 });
    expect(slides[0]?.lines).toEqual(['1 one', '2 two']);
    expect(slides[0]?.reference).toBe('John 1:1-2');
  });
});
