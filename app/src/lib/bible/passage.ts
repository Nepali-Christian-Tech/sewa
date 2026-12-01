// A passage: check a reference against the book's text, format it for
// display, and build its slides. Pure functions, unit tested.
import { toDevanagariDigits } from '../i18n/i18n.svelte';
import type { ParsedReference } from './reference';
import type { BookFile, Reference } from './types';

/**
 * One Bible slide. Same `lines`/`roman` fields as a lyrics slide: `roman`
 * carries the second translation, one line under each verse (task 2a-01).
 * Screens already draw it smaller under its line, so older screens show
 * the second translation too.
 */
export interface BibleSlide {
  kind: 'bible';
  lines: string[];
  roman: string[] | null;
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

/** The second translation's copy of the same book (task 2a-01). */
export interface SecondBook {
  book: BookFile;
  bookName: string;
  lang: string;
}

export interface SlideOptions {
  bookName: string;
  lang: string;
  versesPerSlide: number;
  showReference: boolean;
  /** Shown under each verse, smaller; null or missing for one translation only. */
  second?: SecondBook | null;
}

/**
 * Slides for a passage, `versesPerSlide` verses each. Each verse is one
 * line. With more than one verse on a slide, each line starts with its
 * verse number so the congregation can follow.
 *
 * With a second translation, each verse's second text goes in `roman`, the
 * smaller line under it, and `versesPerSlide` counts verse pairs. A verse
 * missing in one translation shows the other alone, never a blank (if the
 * first is missing, the second takes the main line). A verse missing in
 * both (joined in the source) is left out.
 */
export function buildBibleSlides(book: BookFile, ref: Reference, options: SlideOptions): BibleSlide[] {
  const verses = book.chapters[ref.chapter - 1] ?? [];
  const second = options.second ?? null;
  const otherVerses = second?.book.chapters[ref.chapter - 1] ?? [];
  const per = Math.max(1, Math.floor(options.versesPerSlide));
  const last = Math.min(ref.verseEnd, Math.max(verses.length, otherVerses.length));
  const numbered: { n: number; text: string; other: string }[] = [];
  for (let n = ref.verseStart; n <= last; n++) {
    const text = verses[n - 1] ?? '';
    const other = otherVerses[n - 1] ?? '';
    if (text !== '' || other !== '') numbered.push({ n, text, other });
  }

  const digits = (n: number) => (options.lang === 'ne' ? toDevanagariDigits(String(n)) : String(n));
  const slides: BibleSlide[] = [];
  for (let i = 0; i < numbered.length; i += per) {
    const group = numbered.slice(i, i + per);
    const first = group[0];
    const end = group[group.length - 1];
    if (!first || !end) continue;
    // The main line is the first translation, or the second where the first has no such verse.
    const lines = group.map((v) => {
      const main = v.text !== '' ? v.text : v.other;
      return per > 1 ? `${digits(v.n)} ${main}` : main;
    });
    // Under each line: the second text, unless it already took the main line.
    const under = group.map((v) => (v.text !== '' ? v.other : ''));
    const hasSecond = second !== null && group.some((v) => v.other !== '');
    let reference: string | null = null;
    if (options.showReference) {
      reference = formatReference(options.bookName, ref.chapter, first.n, end.n, options.lang);
      if (hasSecond && second) {
        reference += ` · ${formatReference(second.bookName, ref.chapter, first.n, end.n, second.lang)}`;
      }
    }
    slides.push({
      kind: 'bible',
      lines,
      roman: hasSecond && under.some((u) => u !== '') ? under : null,
      reference,
      verseStart: first.n,
      verseEnd: end.n,
    });
  }
  return slides;
}
