// Bible keyword search (task 2a-02). The importer writes each
// translation's words.json (tools/bible-import/src/words.rs): every word
// as written, with the verses it is in. Here the words are folded with the
// same loose form as song search, so a search for "परमेश्वर" also finds
// "परमेस्वर" spellings, and long and short vowel signs match.
// Pure functions and one small class, unit tested.
import { hasDevanagari } from '../songs/normalize';
import type { Reference } from './types';

/** words.json as the importer writes it. */
export interface WordIndexFile {
  books: string[];
  /** For each book, the number of verse slots in each chapter. */
  verses: number[][];
  /** Word → delta-encoded verse numbers as text, "3,2,7" (read only when searched). */
  words: Record<string, string>;
}

/** Where a verse number points. */
export interface VersePlace {
  book: string;
  chapter: number;
  verse: number;
}

/**
 * Letters and digits in any script, the Devanagari block except the
 * dandas, and the zero-width joiners. The same rule as the importer's
 * `is_word_char`, so the words here are the words in the index.
 */
const WORD = /[\p{Alphabetic}\p{N}\u0900-\u0963\u0966-\u097F\u200C\u200D]+/gu;

/** Spellings Nepali typists mix up, made equal: the same rules as `looseDevanagari`. */
const FOLD: Record<string, string> = {
  '\u0940': '\u093F', // ी → ि
  '\u0942': '\u0941', // ू → ु
  '\u0908': '\u0907', // ई → इ
  '\u090A': '\u0909', // ऊ → उ
  '\u0901': '\u0902', // ँ → ं
  '\u200C': '', // zero-width non-joiner
  '\u200D': '', // zero-width joiner
};

/** The mix-ups above, found in one pass by the browser's own regex engine. */
const MIXUPS = /[\u0940\u0942\u0908\u090A\u0901\u200C\u200D]/g;
/** Anything other than a plain Devanagari letter or sign: digits, dandas, other scripts. */
const UNUSUAL = /[^\u0900-\u0963\u0970-\u097F]/;

/**
 * The loose form of one word: Devanagari exactly as `looseDevanagari`
 * (song search) folds it, other scripts lower case. `looseDevanagari` runs
 * about ten replacements; loading a whole Bible folds tens of thousands
 * of words, and that made the first search slow on old laptops. Here the
 * common case is one replacement, and only unusual words go letter by
 * letter. A test checks that both give the same result.
 */
export function foldWord(word: string): string {
  return foldNfc(word.normalize('NFC'));
}

/** `foldWord` for text already in NFC (the index's words are: the importer writes NFC). */
function foldNfc(text: string): string {
  if (!hasDevanagari(text)) return text.toLowerCase();
  const swapped = text.replace(MIXUPS, (ch) => FOLD[ch] ?? ch);
  if (!UNUSUAL.test(swapped)) return swapped;
  let out = '';
  for (const ch of swapped) {
    const code = ch.codePointAt(0)!;
    if (code >= 0x0966 && code <= 0x096f) out += String(code - 0x0966); // Devanagari digits → Latin
    else if (code === 0x0964 || code === 0x0965) continue; // । ॥
    else if (code >= 0x0900 && code <= 0x097f) out += ch;
    else if (/[0-9a-z]/i.test(ch)) out += ch.toLowerCase();
    // Anything else is a space in looseDevanagari, and a word has no spaces.
  }
  return out;
}

/** The words of a search, folded. Words shorter than two letters are left out. */
export function queryTerms(query: string): string[] {
  const words = query.normalize('NFC').match(WORD) ?? [];
  return [...new Set(words.map(foldWord))].filter((w) => [...w].length >= 2);
}

/** A loaded index, ready to search. Built once per translation. */
export class WordIndex {
  /** Folded words, sorted, so all words starting with a term are one range. */
  readonly #keys: string[];
  /** The file's words (as written) behind each folded word: usually one, sometimes several spellings. */
  readonly #spellings = new Map<string, string[]>();
  readonly #file: WordIndexFile;
  /**
   * Verse lists already decoded, per folded word. Decoding is left until a
   * search needs a word: a whole Bible has tens of thousands of words, and
   * decoding them all up front made the first search slow on old laptops.
   */
  readonly #decoded = new Map<string, Int32Array>();
  /** Every chapter in order with its first verse number, for turning numbers back into places. */
  readonly #chapters: { book: string; chapter: number; start: number; count: number }[] = [];

  constructor(file: WordIndexFile) {
    this.#file = file;
    let next = 0;
    file.books.forEach((book, i) => {
      (file.verses[i] ?? []).forEach((count, c) => {
        this.#chapters.push({ book, chapter: c + 1, start: next, count });
        next += count;
      });
    });

    // Only fold the words here; their verse lists are decoded when searched for.
    for (const word of Object.keys(file.words)) {
      const key = foldNfc(word);
      if (!key) continue;
      const spellings = this.#spellings.get(key);
      if (spellings) spellings.push(word);
      else this.#spellings.set(key, [word]);
    }
    this.#keys = [...this.#spellings.keys()].sort();
  }

  /** The verses of one folded word, decoded once and kept. */
  #versesOf(key: string): Int32Array {
    let list = this.#decoded.get(key);
    if (!list) {
      // Each spelling's list is sorted already; several spellings are merged.
      list = union((this.#spellings.get(key) ?? []).map((word) => decode(this.#file.words[word] ?? '')));
      this.#decoded.set(key, list);
    }
    return list;
  }

  /**
   * Verse numbers that have every term, in Bible order, at most `limit`.
   * Each term matches words that start with it, so "प्रेम" also finds
   * "प्रेमको" (Nepali joins postpositions to the word).
   */
  search(terms: string[], limit: number): number[] {
    if (terms.length === 0) return [];
    // The rarest term first keeps the intersections small.
    const lists = terms.map((term) => this.#versesStartingWith(term)).sort((a, b) => a.length - b.length);
    let result = lists[0] ?? new Int32Array();
    for (const list of lists.slice(1)) {
      if (result.length === 0) break;
      result = intersect(result, list);
    }
    return Array.from(result.subarray(0, limit));
  }

  /** The book, chapter, and verse of a verse number, or null outside the index. */
  place(n: number): VersePlace | null {
    // The last chapter starting at or before n (binary search: about 11 steps for 1,189 chapters).
    let lo = 0;
    let hi = this.#chapters.length - 1;
    let found = -1;
    while (lo <= hi) {
      const mid = (lo + hi) >> 1;
      if (this.#chapters[mid]!.start <= n) {
        found = mid;
        lo = mid + 1;
      } else {
        hi = mid - 1;
      }
    }
    const chapter = this.#chapters[found];
    if (!chapter || n < 0 || n >= chapter.start + chapter.count) return null;
    return { book: chapter.book, chapter: chapter.chapter, verse: n - chapter.start + 1 };
  }

  /** Every folded word starting with `term`: one range of the sorted keys. */
  #versesStartingWith(term: string): Int32Array {
    let lo = 0;
    let hi = this.#keys.length;
    while (lo < hi) {
      const mid = (lo + hi) >> 1;
      if (this.#keys[mid]! < term) lo = mid + 1;
      else hi = mid;
    }
    const found: Int32Array[] = [];
    for (let i = lo; i < this.#keys.length && this.#keys[i]!.startsWith(term); i++) {
      found.push(this.#versesOf(this.#keys[i]!));
    }
    return union(found);
  }
}

/** Numbers in both sorted lists. */
function intersect(a: Int32Array, b: Int32Array): Int32Array {
  const out: number[] = [];
  let i = 0;
  let j = 0;
  while (i < a.length && j < b.length) {
    if (a[i]! < b[j]!) i++;
    else if (a[i]! > b[j]!) j++;
    else {
      out.push(a[i]!);
      i++;
      j++;
    }
  }
  return Int32Array.from(out);
}

/** "3,2,7" → [3, 5, 12]: the importer stores each list as the first number, then the gaps. */
function decode(deltas: string): Int32Array {
  if (deltas === '') return new Int32Array();
  const gaps = deltas.split(',');
  const out = new Int32Array(gaps.length);
  let n = 0;
  for (let i = 0; i < gaps.length; i++) {
    n += Number(gaps[i]);
    out[i] = n;
  }
  return out;
}

/** Numbers in any of the sorted lists, sorted, each once. */
function union(lists: Int32Array[]): Int32Array {
  if (lists.length === 0) return new Int32Array();
  if (lists.length === 1) return lists[0]!;
  const all = new Set<number>();
  for (const list of lists) for (const n of list) all.add(n);
  return Int32Array.from([...all].sort((a, b) => a - b));
}

/** One verse found by a word search, ready for the search box. */
export interface VerseHit {
  /** Stable key for the list, such as "JHN.3.16". */
  key: string;
  ref: Reference;
  /** The reference as shown, such as "यूहन्ना ३:१६". */
  title: string;
  pieces: TextPiece[];
}

/** Hits, and whether there were more than were shown. */
export interface VerseResults {
  hits: VerseHit[];
  more: boolean;
}

/** A piece of verse text, marked when it is a word the search matched. */
export interface TextPiece {
  text: string;
  mark: boolean;
}

/** The verse cut into pieces, with the words that start with a term marked. */
export function markWords(text: string, terms: string[]): TextPiece[] {
  const pieces: TextPiece[] = [];
  let at = 0;
  for (const match of text.matchAll(WORD)) {
    const start = match.index;
    const word = match[0];
    const folded = foldWord(word);
    if (!terms.some((t) => folded.startsWith(t))) continue;
    if (start > at) pieces.push({ text: text.slice(at, start), mark: false });
    pieces.push({ text: word, mark: true });
    at = start + word.length;
  }
  if (at < text.length) pieces.push({ text: text.slice(at), mark: false });
  return pieces;
}
