// Song editor warnings (task 1b-05): lines too long for a slide, and
// songs that are probably already in the library. Advice only: they never
// block saving. Pure functions, unit tested.
import { hasDevanagari, latinDigits, looseDevanagari, looseRoman } from '../lib/songs/normalize';
import type { SearchRow } from '../lib/songs/types';

/**
 * Beyond this many letters a line no longer fits on one row at a
 * readable size, so the slide shows it small or wraps it. Counted in what
 * readers see as letters (a consonant with its vowel signs counts once).
 */
export const LONG_LINE = 40;

export interface LongLine {
  /** 1-based line number in the lyrics box. */
  line: number;
  length: number;
}

/** What a reader sees as one letter: Devanagari signs join the letter before. */
export function visibleLength(text: string): number {
  if (typeof Intl !== 'undefined' && 'Segmenter' in Intl) {
    let count = 0;
    for (const _ of new Intl.Segmenter(undefined, { granularity: 'grapheme' }).segment(text)) count += 1;
    return count;
  }
  // Older browsers: skip combining marks.
  return [...text].filter((c) => !/\p{M}/u.test(c)).length;
}

/** Leaves text as it is: for callers without the lyrics engine. */
const unchanged = (text: string) => text;

/**
 * Lines too long for a slide. `strip` takes chords out of a line (the
 * engine's `stripChords`, task 2c-01): chords are not shown on a slide,
 * so they do not count.
 */
export function longLines(
  lyrics: string,
  labels: boolean[],
  limit = LONG_LINE,
  strip: (text: string) => string = unchanged,
): LongLine[] {
  const found: LongLine[] = [];
  lyrics.split('\n').forEach((text, i) => {
    if (labels[i]) return; // a label is not shown on a slide
    const length = visibleLength(strip(text).trim());
    if (length > limit) found.push({ line: i + 1, length });
  });
  return found;
}

/** The same loose form search uses, so spelling variants match. */
function loose(text: string): string {
  const value = text.trim();
  if (value === '') return '';
  return (hasDevanagari(value) ? looseDevanagari(value) : looseRoman(latinDigits(value))).replace(/\s+/g, ' ');
}

export interface Duplicate {
  id: string;
  title: string;
  number: string | null;
  /** What matched: the title or the first line. */
  by: 'title' | 'firstLine';
}

/**
 * Library songs (published, from songs/index.json) that are probably the
 * same song: the same title, or the same first line, compared loosely.
 * The song being edited is left out.
 */
export function likelyDuplicates(
  song: { id: string | null; title: string; titleRoman: string; firstLine: string },
  rows: SearchRow[],
): Duplicate[] {
  const title = loose(song.title);
  const titleRoman = loose(song.titleRoman);
  const first = loose(song.firstLine);
  const out: Duplicate[] = [];
  for (const row of rows) {
    if (row.id === song.id) continue;
    const sameTitle = (title !== '' && loose(row.t) === title) || (titleRoman !== '' && loose(row.tr) === titleRoman);
    const sameFirst = first !== '' && loose(row.f) === first;
    if (sameTitle || sameFirst) {
      out.push({ id: row.id, title: row.t, number: row.n[0] ?? null, by: sameTitle ? 'title' : 'firstLine' });
    }
  }
  return out;
}

/**
 * The first lyric line that is not a label or blank, without its chords
 * when `strip` is given (a line of only chords is skipped).
 */
export function firstLyricLine(lyrics: string, labels: boolean[], strip: (text: string) => string = unchanged): string {
  const lines = lyrics.split('\n').map((line) => strip(line).trim());
  const index = lines.findIndex((line, i) => line !== '' && !labels[i]);
  return index === -1 ? '' : (lines[index] ?? '');
}
