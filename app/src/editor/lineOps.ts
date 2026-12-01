// Actions on selected lyric lines (task 1d-06): make a section, split long
// lines, join, duplicate, move, delete, and find and replace. Pure
// functions on the lyrics text, unit tested; the editor keeps the text
// before each one for Undo (CLAUDE.md hard rule 6).
import { LONG_LINE, visibleLength } from './warnings';

/** The text after an action, and what to select in the box afterwards. */
export interface Edited {
  text: string;
  selStart: number;
  selEnd: number;
}

/** 0-based first and last line touched by a selection. */
export interface LineRange {
  first: number;
  last: number;
}

/**
 * The lines a selection covers. A selection that ends right at the start
 * of a line (after dragging down past a line end) does not take that line.
 */
export function selectedLines(text: string, selStart: number, selEnd: number): LineRange {
  const start = Math.min(selStart, selEnd);
  let end = Math.max(selStart, selEnd);
  if (end > start && text[end - 1] === '\n') end -= 1;
  const first = lineAt(text, start);
  const last = lineAt(text, end);
  return { first, last: Math.max(first, last) };
}

function lineAt(text: string, offset: number): number {
  let line = 0;
  for (let i = 0; i < offset && i < text.length; i++) if (text[i] === '\n') line += 1;
  return line;
}

/** Offset where line `index` starts. */
function lineStart(lines: string[], index: number): number {
  let offset = 0;
  for (let i = 0; i < index; i++) offset += (lines[i] ?? '').length + 1;
  return offset;
}

/** Joins lines back and selects lines `first..last` whole. */
function result(lines: string[], first: number, last: number): Edited {
  const text = lines.join('\n');
  const selStart = lineStart(lines, first);
  const selEnd = lineStart(lines, last) + (lines[last] ?? '').length;
  return { text, selStart, selEnd };
}

const DEVANAGARI_DIGITS = '०१२३४५६७८९';

/** Section labels the parser knows, in the song's language. Song text, not interface text. */
export function verseLabel(lang: 'ne' | 'en', n: number): string {
  if (lang === 'en') return `Verse ${n}`;
  return `पद ${String(n).replace(/[0-9]/g, (d) => DEVANAGARI_DIGITS[Number(d)] ?? d)}`;
}

/** How many verse labels the lyrics already have, so a new one gets the next number. */
export function countVerses(text: string): number {
  return text.split('\n').filter((line) => /^\s*(पद|verse)\s*[0-9०-९]+\s*$/i.test(line)).length;
}

/**
 * Starts a section at the first selected line: a label line goes above
 * it, with a blank line before the label when the line above is not
 * blank. The label is selected, so typing replaces it.
 */
export function makeSection(text: string, range: LineRange, label: string): Edited {
  const lines = text.split('\n');
  const insert = range.first > 0 && (lines[range.first - 1] ?? '').trim() !== '' ? ['', label] : [label];
  lines.splice(range.first, 0, ...insert);
  const labelLine = range.first + insert.length - 1;
  const start = lineStart(lines, labelLine);
  return { text: lines.join('\n'), selStart: start, selEnd: start + label.length };
}

/** Splits one line at the space nearest its middle; a line with no space stays whole. */
export function splitLine(line: string): string[] {
  const middle = line.length / 2;
  let best = -1;
  for (let i = 0; i < line.length; i++) {
    if (line[i] === ' ' && (best === -1 || Math.abs(i - middle) < Math.abs(best - middle))) best = i;
  }
  if (best <= 0) return [line];
  return [line.slice(0, best).trimEnd(), line.slice(best + 1).trimStart()];
}

/** Splits each selected line that is too long for a slide, once, at its middle space. */
export function splitLongLines(text: string, range: LineRange, limit = LONG_LINE): Edited {
  const lines = text.split('\n');
  const out: string[] = [];
  for (let i = range.first; i <= range.last; i++) {
    const line = lines[i] ?? '';
    out.push(...(visibleLength(line.trim()) > limit ? splitLine(line) : [line]));
  }
  lines.splice(range.first, range.last - range.first + 1, ...out);
  return result(lines, range.first, range.first + out.length - 1);
}

/** Joins the selected lines into one, with single spaces; blank lines drop out. */
export function joinLines(text: string, range: LineRange): Edited {
  const lines = text.split('\n');
  const joined = lines
    .slice(range.first, range.last + 1)
    .map((l) => l.trim())
    .filter(Boolean)
    .join(' ');
  lines.splice(range.first, range.last - range.first + 1, joined);
  return result(lines, range.first, range.first);
}

/** Copies the selected lines right after themselves, and selects the copy. */
export function duplicateLines(text: string, range: LineRange): Edited {
  const lines = text.split('\n');
  const block = lines.slice(range.first, range.last + 1);
  lines.splice(range.last + 1, 0, ...block);
  return result(lines, range.last + 1, range.last + block.length);
}

/** Moves the selected lines one line up (-1) or down (+1). At the edge nothing changes. */
export function moveLines(text: string, range: LineRange, direction: -1 | 1): Edited {
  const lines = text.split('\n');
  if ((direction === -1 && range.first === 0) || (direction === 1 && range.last >= lines.length - 1)) {
    return result(lines, range.first, range.last);
  }
  const block = lines.splice(range.first, range.last - range.first + 1);
  const at = range.first + direction;
  lines.splice(at, 0, ...block);
  return result(lines, at, at + block.length - 1);
}

/** Removes the selected lines; the caret goes to where they were. */
export function deleteLines(text: string, range: LineRange): Edited {
  const lines = text.split('\n');
  lines.splice(range.first, range.last - range.first + 1);
  if (lines.length === 0) lines.push('');
  const at = Math.min(range.first, lines.length - 1);
  const caret = lineStart(lines, at);
  return { text: lines.join('\n'), selStart: caret, selEnd: caret };
}

/** How many times `find` occurs (exact text, case-sensitive). */
export function countMatches(text: string, find: string): number {
  if (!find) return 0;
  return text.split(find).length - 1;
}

/** Replaces every `find` with `replacement` (exact text, no patterns). */
export function replaceAll(text: string, find: string, replacement: string): { text: string; count: number } {
  const count = countMatches(text, find);
  if (count === 0) return { text, count };
  return { text: text.split(find).join(replacement), count };
}
