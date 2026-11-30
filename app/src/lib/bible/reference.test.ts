import { describe, expect, it } from 'vitest';
import { bookKey, findBook, parseReference, prepareBooks } from './reference';
import type { ManifestBook } from './types';

// Book names only; no Bible text (CLAUDE.md hard rule 10).
const books: ManifestBook[] = [
  { id: 'GEN', name: 'उत्पत्ति', nameEn: 'Genesis', aliases: ['उत्प', 'utpatti'], chapters: 50 },
  { id: 'JOB', name: 'अय्यूब', nameEn: 'Job', aliases: [], chapters: 42 },
  { id: 'PSA', name: 'भजनसंग्रह', nameEn: 'Psalms', aliases: ['भजन', 'bhajan'], chapters: 150 },
  { id: 'JOL', name: 'योएल', nameEn: 'Joel', aliases: [], chapters: 3 },
  { id: 'JON', name: 'योना', nameEn: 'Jonah', aliases: [], chapters: 4 },
  { id: 'JHN', name: 'यूहन्ना', nameEn: 'John', aliases: ['यूह', 'yuhanna'], chapters: 21 },
  { id: '1JN', name: '१ यूहन्ना', nameEn: '1 John', aliases: ['१ यूह', '1 yuhanna'], chapters: 5 },
];
const index = prepareBooks(books);

function parse(text: string) {
  const ref = parseReference(index, text);
  return ref && { book: ref.book.id, chapter: ref.chapter, verseStart: ref.verseStart, verseEnd: ref.verseEnd };
}

describe('parseReference', () => {
  it('reads the three forms in the task check', () => {
    const john316 = { book: 'JHN', chapter: 3, verseStart: 16, verseEnd: 16 };
    expect(parse('यूहन्ना ३:१६')).toEqual(john316);
    expect(parse('yuhanna 3:16')).toEqual(john316);
    expect(parse('John 3:16-18')).toEqual({ book: 'JHN', chapter: 3, verseStart: 16, verseEnd: 18 });
  });

  it('reads a chapter alone as the whole chapter', () => {
    expect(parse('भजन 23')).toEqual({ book: 'PSA', chapter: 23, verseStart: null, verseEnd: null });
    expect(parse('psalm २३')).toEqual({ book: 'PSA', chapter: 23, verseStart: null, verseEnd: null });
  });

  it('accepts loose spacing, dots, and dashes', () => {
    const expected = { book: 'JHN', chapter: 3, verseStart: 16, verseEnd: 18 };
    expect(parse('  john3:16 - 18 ')).toEqual(expected);
    expect(parse('John 3.16–18')).toEqual(expected);
    expect(parse('JHN 3 : 16-18')).toEqual(expected);
  });

  it('accepts loose Nepali and romanized spellings', () => {
    expect(parse('युहन्ना ३:१६')?.book).toBe('JHN'); // short ु instead of long ू
    expect(parse('yuhana 3:16')?.book).toBe('JHN'); // one n
    expect(parse('यूह ३:१६')?.book).toBe('JHN');
  });

  it('tells numbered books apart from the plain book', () => {
    expect(parse('1 John 2:3')).toEqual({ book: '1JN', chapter: 2, verseStart: 3, verseEnd: 3 });
    expect(parse('1john 2')?.book).toBe('1JN');
    expect(parse('१ यूहन्ना २:३')?.book).toBe('1JN');
    expect(parse('1 yuhanna 2')?.book).toBe('1JN');
    expect(parse('John 2')?.book).toBe('JHN');
  });

  it('rejects things that are not references', () => {
    expect(parse('')).toBeNull();
    expect(parse('John')).toBeNull();
    expect(parse('prabhu')).toBeNull();
    expect(parse('123')).toBeNull();
    expect(parse('Nowhere 3:16')).toBeNull();
  });

  it('rejects chapters and verses that cannot exist', () => {
    expect(parse('John 22')).toBeNull(); // John has 21 chapters
    expect(parse('John 0')).toBeNull();
    expect(parse('John 3:0')).toBeNull();
    expect(parse('John 3:18-16')).toBeNull();
  });
});

describe('findBook', () => {
  it('accepts a start of a name that fits one book only', () => {
    expect(findBook(index, 'gen')?.id).toBe('GEN');
    expect(findBook(index, 'उत्प')?.id).toBe('GEN');
    expect(findBook(index, 'jo')).toBeNull(); // Job, Joel, Jonah, John
    expect(findBook(index, 'g')).toBeNull(); // too short to guess
  });

  it('prefers an exact name to a longer one that starts the same', () => {
    expect(findBook(index, 'john')?.id).toBe('JHN');
    expect(findBook(index, 'job')?.id).toBe('JOB');
  });
});

describe('bookKey', () => {
  it('makes the same key for different ways of writing a name', () => {
    expect(bookKey('1 John')).toBe(bookKey('1john'));
    expect(bookKey('१ यूहन्ना')).toBe(bookKey('1 युहन्ना'));
  });
});
