// Song search over the compact index rows (docs/DATA_SHAPES.md section 2).
// Pure and synchronous: it runs on every keystroke, with no network.
import { hasDevanagari, latinDigits, looseDevanagari, looseRoman } from './normalize';
import type { SearchRow } from './types';

/** A row with its loose forms worked out once, not on every keystroke. */
export interface PreparedRow {
  row: SearchRow;
  title: string; // loose Devanagari (or loose text for other scripts)
  first: string;
  titleRoman: string;
  firstRoman: string;
  numbers: string[];
  /** Title is not Devanagari (an English song): also match its own title. */
  latin: boolean;
}

export function prepareIndex(rows: SearchRow[]): PreparedRow[] {
  return rows.map((row) => ({
    row,
    title: looseDevanagari(row.t),
    first: looseDevanagari(row.f),
    titleRoman: looseRoman(row.tr),
    firstRoman: looseRoman(row.fr),
    numbers: row.n.map((n) => latinDigits(n).trim().toLowerCase()),
    latin: !hasDevanagari(row.t),
  }));
}

export const MAX_RESULTS = 20;

/**
 * Find songs for a query typed in the search box.
 * - Only digits (Latin or Devanagari): match song numbers. Exact first,
 *   then numbers that start with what was typed.
 * - Contains Devanagari: match title and first line, loosely.
 * - Otherwise: match the romanized title and first line, loosely.
 * Every word of the query must appear; titles rank above first lines, and
 * matches at the start of a word rank above matches inside one.
 */
export function search(index: PreparedRow[], query: string, limit = MAX_RESULTS): SearchRow[] {
  const trimmed = latinDigits(query.trim());
  if (trimmed === '') return [];

  if (/^\d+$/.test(trimmed)) return byNumber(index, trimmed, limit);

  const devanagari = hasDevanagari(trimmed);
  const words = (devanagari ? looseDevanagari(trimmed) : looseRoman(trimmed)).split(' ').filter(Boolean);
  if (words.length === 0) return [];

  const scored: { row: SearchRow; score: number; pos: number }[] = [];
  index.forEach((p, pos) => {
    const title = devanagari ? p.title : p.titleRoman;
    const first = devanagari ? p.first : p.firstRoman;
    let score = scoreFields(words, title, first);
    // Latin-script songs (English) are also found by their own title.
    if (!devanagari && p.latin && score === 0) score = scoreFields(words, p.title, p.first);
    if (score > 0) scored.push({ row: p.row, score, pos });
  });

  // Higher score first; ties keep library order, so results are stable.
  scored.sort((a, b) => b.score - a.score || a.pos - b.pos);
  return scored.slice(0, limit).map((s) => s.row);
}

function byNumber(index: PreparedRow[], digits: string, limit: number): SearchRow[] {
  const exact: SearchRow[] = [];
  const prefix: SearchRow[] = [];
  for (const p of index) {
    if (p.numbers.includes(digits)) exact.push(p.row);
    else if (p.numbers.some((n) => n.startsWith(digits))) prefix.push(p.row);
  }
  return [...exact, ...prefix].slice(0, limit);
}

/** 0 = no match. Every word must be found in the title or the first line. */
function scoreFields(words: string[], title: string, first: string): number {
  let score = 0;
  for (const word of words) {
    const inTitle = wordScore(title, word);
    const inFirst = wordScore(first, word);
    if (inTitle === 0 && inFirst === 0) return 0;
    score += Math.max(inTitle * 2, inFirst);
  }
  if (title.startsWith(words[0] ?? '')) score += 3;
  return score;
}

/** 2 if `word` starts a word in `text`, 1 if it is inside one, 0 if absent. */
function wordScore(text: string, word: string): number {
  const at = text.indexOf(word);
  if (at === -1) return 0;
  if (at === 0 || text[at - 1] === ' ' || text.includes(` ${word}`)) return 2;
  return 1;
}
