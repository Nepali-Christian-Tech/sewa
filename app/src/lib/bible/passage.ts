// A passage: check a reference against the book's text, format it for
// display, and build its slides. Pure functions, unit tested.
import { toDevanagariDigits } from '../i18n/i18n.svelte';
import type { ParsedReference } from './reference';
import type { BookFile, Reference } from './types';

/** One Bible slide. Same `lines`/`roman` fields as a lyrics slide. */
export interface BibleSlide {
  kind: 'bible';
  lines: string[];
  roman: null;
  /** Shown under the verse when "reference on slide" is on. */
  reference: string | null;
  verseStart: number;
  verseEnd: number;
}

/** Number of verses in a chapter (0 if the chapter is missing). */
export function verseCount(book: BookFile, chapter: number): number {
  return book.chapters[chapter - 1]?.length ?? 0;
}

/**
 * Turn a parsed reference into a stored one, using the book's text.
 * A chapter alone becomes the whole chapter. An end past the last verse
 * is cut to the last verse ("John 3:16-99" → 3:16-36). A start past the
 * end of the chapter is an error: null.
 */
export function resolveReference(translation: string, parsed: ParsedReference, book: BookFile): Reference | null {
  const count = verseCount(book, parsed.chapter);
  if (count === 0) return null;
  const verseStart = parsed.verseStart ?? 1;
  const verseEnd = Math.min(parsed.verseEnd ?? count, count);
  if (verseStart > count) return null;
  return { translation, book: parsed.book.id, chapter: parsed.chapter, verseStart, verseEnd };
}

/** The whole of another chapter of the same book, or null past either end. */
export function chapterReference(ref: Reference, chapter: number, book: BookFile): Reference | null {
  const count = verseCount(book, chapter);
  if (count === 0) return null;
  return { ...ref, chapter, verseStart: 1, verseEnd: count };
}

/**
 * "यूहन्ना ३:१६-१८". Digits follow the translation's language, so a
 * Nepali Bible always shows Devanagari digits on the projector.
 */
export function formatReference(
  bookName: string,
  chapter: number,
  verseStart: number | null,
  verseEnd: number | null,
  lang: string,
): string {
  let text = `${bookName} ${chapter}`;
  if (verseStart !== null) {
    text += `:${verseStart}`;
    if (verseEnd !== null && verseEnd !== verseStart) text += `-${verseEnd}`;
  }
  return lang === 'ne' ? toDevanagariDigits(text) : text;
}

export interface SlideOptions {
  bookName: string;
  lang: string;
  versesPerSlide: number;
  showReference: boolean;
}

/**
 * Slides for a passage, `versesPerSlide` verses each. Each verse is one
 * line. With more than one verse on a slide, each line starts with its
 * verse number so the congregation can follow. Empty verses (joined or
 * missing in the source) are left out.
 */
export function buildBibleSlides(book: BookFile, ref: Reference, options: SlideOptions): BibleSlide[] {
  const verses = book.chapters[ref.chapter - 1] ?? [];
  const per = Math.max(1, Math.floor(options.versesPerSlide));
  const numbered: { n: number; text: string }[] = [];
  for (let n = ref.verseStart; n <= Math.min(ref.verseEnd, verses.length); n++) {
    const text = verses[n - 1] ?? '';
    if (text !== '') numbered.push({ n, text });
  }

  const digits = (n: number) => (options.lang === 'ne' ? toDevanagariDigits(String(n)) : String(n));
  const slides: BibleSlide[] = [];
  for (let i = 0; i < numbered.length; i += per) {
    const group = numbered.slice(i, i + per);
    const first = group[0];
    const last = group[group.length - 1];
    if (!first || !last) continue;
    slides.push({
      kind: 'bible',
      lines: group.map((v) => (per > 1 ? `${digits(v.n)} ${v.text}` : v.text)),
      roman: null,
      reference: options.showReference
        ? formatReference(options.bookName, ref.chapter, first.n, last.n, options.lang)
        : null,
      verseStart: first.n,
      verseEnd: last.n,
    });
  }
  return slides;
}
