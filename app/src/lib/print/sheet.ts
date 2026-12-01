// Printable lyric sheets (task 2b-03): what goes on paper for one song or
// one Bible passage. Pure functions, unit tested; the print page
// (src/print) draws them and the browser prints (no PDF library).
//
// The sections come from the Rust lyrics parser (hard rule 3: the song is
// plain text; the sheet is derived), in the song order. A section sung
// again is marked `again`: the page shows just its label, or the words in
// full when the reader asks for that.
import type { ChordAt, ParsedSong } from '../lyrics';
import type { Song } from '../songs/types';

export interface SheetBlock {
  /** The section's label: as written, or "पद १" / "Verse 1" for an unlabelled first verse. */
  label: string;
  /** The section's stanzas, each a list of lines. */
  stanzas: string[][];
  /** Each stanza's chords, one list per line (task 2c-01), or null for a stanza without. */
  chords: (ChordAt[][] | null)[];
  /** The section was sung before on this sheet. */
  again: boolean;
}

export interface SongSheet {
  kind: 'song';
  title: string;
  /** The songbook number, if any. */
  number: string | null;
  /** The key the chords are shown in (moved for the service), or null. */
  key: string | null;
  authors: string[];
  copyright: string;
  blocks: SheetBlock[];
}

export interface PassageSheet {
  kind: 'passage';
  /** The reference, as shown: "यूहन्ना ३:१६-१८". */
  title: string;
  verses: { number: string; text: string }[];
}

export type Sheet = SongSheet | PassageSheet;

/** What a print page shows: a title for the tab and the sheets in order. */
export interface PrintJob {
  title: string;
  sheets: Sheet[];
}

/** The label of the verse a song starts with when it has no label line. */
function firstVerseLabel(lang: string): string {
  return lang === 'ne' ? 'पद १' : 'Verse 1';
}

/**
 * A song's sheet. `parsed` is the song's lyrics from the lyrics engine;
 * `order` is the service's order for it, or null for the song's own.
 * Order names that are not sections are skipped, as on screen.
 */
export function songSheet(
  song: Song,
  parsed: ParsedSong,
  order: string[] | null = null,
  /** Moves the chords for the service (task 2c-01); unchanged by default. */
  moveChords: (chords: ChordAt[][] | null) => ChordAt[][] | null = (chords) => chords,
  /** The key as sung, when the chords were moved. */
  key: string | null = song.key,
): SongSheet {
  const sections = new Map(parsed.sections.map((s) => [s.name, s]));
  const wanted = order ?? song.order;
  const names = wanted.length > 0 ? wanted.filter((n) => sections.has(n)) : parsed.sections.map((s) => s.name);
  const seen = new Set<string>();
  const blocks: SheetBlock[] = [];
  for (const name of names) {
    const section = sections.get(name);
    if (!section) continue;
    blocks.push({
      label: section.label ?? firstVerseLabel(song.lang),
      stanzas: section.stanzas.map((st) => st.lines),
      chords: section.stanzas.map((st) => moveChords(st.chords ?? null)),
      again: seen.has(name),
    });
    seen.add(name);
  }
  return {
    kind: 'song',
    title: song.title,
    number: song.songbooks[0]?.entry || null,
    key,
    authors: song.authors,
    copyright: song.copyright,
    blocks,
  };
}

/**
 * A passage's sheet: the verses `start` to `end` of a chapter. Empty
 * verses (joined in the source) are left out. `digits` writes a verse
 * number the way the translation does (Devanagari for Nepali).
 */
export function passageSheet(
  title: string,
  chapter: string[],
  start: number,
  end: number,
  digits: (n: number) => string,
): PassageSheet {
  const verses: PassageSheet['verses'] = [];
  for (let n = start; n <= Math.min(end, chapter.length); n++) {
    const text = chapter[n - 1] ?? '';
    if (text !== '') verses.push({ number: digits(n), text });
  }
  return { kind: 'passage', title, verses };
}

/** A piece of a line for printing with chords: the chord that starts it (if any) and its text. */
export interface ChordPiece {
  chord: string | null;
  text: string;
}

/**
 * A line cut where its chords fall, so each chord can sit above the
 * letters it starts on (task 2c-01). Positions count letters (code
 * points), as the lyrics parser does.
 */
export function chordPieces(line: string, chords: ChordAt[] | undefined): ChordPiece[] {
  if (!chords || chords.length === 0) return [{ chord: null, text: line }];
  const letters = [...line];
  const pieces: ChordPiece[] = [];
  const first = Math.min(chords[0]!.at, letters.length);
  if (first > 0) pieces.push({ chord: null, text: letters.slice(0, first).join('') });
  chords.forEach((c, i) => {
    const from = Math.min(c.at, letters.length);
    const to = Math.min(chords[i + 1]?.at ?? letters.length, letters.length);
    pieces.push({ chord: c.chord, text: letters.slice(from, to).join('') });
  });
  return pieces;
}

