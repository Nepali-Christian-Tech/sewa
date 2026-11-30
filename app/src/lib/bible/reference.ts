// Reference parser: turns what the operator types into a book, chapter,
// and verses. Accepts Nepali and English book names and the aliases in
// the manifest, loose spellings, and Latin or Devanagari digits:
//   "यूहन्ना ३:१६", "yuhanna 3:16", "John 3:16-18", "1 John 2", "भजन 23".
// Pure functions, no network or storage.
import { hasDevanagari, latinDigits, looseDevanagari, looseRoman } from '../songs/normalize';
import type { ManifestBook } from './types';

/** A reference found in the search box, with its display title. */
export interface PassageHit {
  title: string;
  parsed: ParsedReference;
}

/** A parsed reference before it is checked against the book's text. */
export interface ParsedReference {
  book: ManifestBook;
  chapter: number;
  /** null when only a chapter was typed: the whole chapter. */
  verseStart: number | null;
  verseEnd: number | null;
}

interface BookKey {
  key: string;
  book: ManifestBook;
}

/** Books with their lookup keys, built once per manifest. */
export interface BookIndex {
  keys: BookKey[];
}

/**
 * One loose key for a book name: Devanagari and romanized names each go
 * through the same loose form as song search, then spaces are removed,
 * so "1 John", "1john", and "१ यूहन्ना" / "१यूहन्ना" all match.
 */
export function bookKey(text: string): string {
  const loose = hasDevanagari(text) ? looseDevanagari(text) : looseRoman(latinDigits(text));
  return loose.replace(/\s+/g, '');
}

export function prepareBooks(books: ManifestBook[]): BookIndex {
  const keys: BookKey[] = [];
  for (const book of books) {
    for (const name of [book.name, book.nameEn, book.id, ...book.aliases]) {
      const key = bookKey(name);
      if (key) keys.push({ key, book });
    }
  }
  return { keys };
}

/**
 * Find a book by name. An exact key wins. Otherwise a typed start of a
 * name ("joh", "उत्प") is enough when it fits only one book; "jo" fits
 * Job, Joel, John, Jonah, and Joshua, so it finds nothing.
 */
export function findBook(index: BookIndex, name: string): ManifestBook | null {
  const key = bookKey(name);
  if (!key) return null;
  const exact = index.keys.find((k) => k.key === key);
  if (exact) return exact.book;
  if (key.length < 2) return null;
  const starts = new Set(index.keys.filter((k) => k.key.startsWith(key)).map((k) => k.book));
  return starts.size === 1 ? ([...starts][0] ?? null) : null;
}

// Book name, chapter, and optional verses: "John 3", "John 3:16",
// "John 3:16-18". A dot also separates chapter and verse ("John 3.16").
// The book part is lazy (.+?) so "1 John 3" splits as "1 John" + "3".
const REFERENCE = /^(.+?)\s*(\d+)(?:\s*[:.]\s*(\d+)(?:\s*[-–]\s*(\d+))?)?$/;

/** Parse a typed reference, or null if it is not one. */
export function parseReference(index: BookIndex, input: string): ParsedReference | null {
  const text = latinDigits(input.normalize('NFC')).trim();
  const match = REFERENCE.exec(text);
  if (!match) return null;
  const [, name = '', chapterText = '', startText, endText] = match;

  const book = findBook(index, name);
  if (!book) return null;

  const chapter = Number(chapterText);
  if (chapter < 1 || chapter > book.chapters) return null;

  const verseStart = startText === undefined ? null : Number(startText);
  const verseEnd = endText === undefined ? verseStart : Number(endText);
  if (verseStart !== null && (verseStart < 1 || verseEnd === null || verseEnd < verseStart)) return null;

  return { book, chapter, verseStart, verseEnd };
}
