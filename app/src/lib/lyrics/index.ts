// TypeScript wrapper around the Rust `lyrics` crate, compiled to WASM
// (crates/lyrics-wasm). Build the WASM with `npm run wasm`.
//
// The .wasm file is fetched once, separately from the main JavaScript, so
// it does not add to the initial bundle (CLAUDE.md hard rule 8).
import init, * as wasm from './pkg/lyrics_wasm';

// Shapes returned by the Rust side. They must match the serde attributes
// in crates/lyrics/src; index.test.ts checks this against the real WASM.

/** A chord on a line (task 2c-01): its letter position in the chord-free text, and its name. */
export interface ChordAt {
  at: number;
  chord: string;
}

export interface Stanza {
  /** The lines without chords. */
  lines: string[];
  roman: string[] | null;
  /** One list of chords per line, or null when the stanza has none. */
  chords: ChordAt[][] | null;
}

export interface Section {
  /** Normalized OpenLyrics name: v1, c1, p1, b1, e1, i1. */
  name: string;
  /** Label as written, or null for the implied first verse. */
  label: string | null;
  stanzas: Stanza[];
}

export type LyricsWarning =
  | { kind: 'duplicateSection'; label: string; renamedTo: string }
  | { kind: 'emptySection'; name: string }
  | { kind: 'unknownSectionInOrder'; name: string };

export interface ParsedSong {
  sections: Section[];
  warnings: LyricsWarning[];
}

export interface Slide {
  sectionName: string;
  sectionLabel: string | null;
  indexInSection: number;
  /** Position in the song order; tells two passes of a chorus apart. */
  orderIndex: number;
  lines: string[];
  roman: string[] | null;
  /** One list of chords per line (task 2c-01), or null. For the stage screen only, never the projector. */
  chords: ChordAt[][] | null;
}

export interface SlideDeck {
  slides: Slide[];
  warnings: LyricsWarning[];
}

/** The loaded engine. Only obtainable after the WASM is ready. */
export interface LyricsEngine {
  parse(text: string): ParsedSong;
  buildSlides(text: string, order: string[], linesPerSlide: number): SlideDeck;
  /** Devanagari in plain Latin letters, line by line. */
  romanize(text: string): string;
  /** For each line, true if it is a section label (same rule as the parser). */
  labelLines(text: string): boolean[];
  /** Preeti (legacy font) text to Unicode. */
  preetiToUnicode(text: string): string;
  looksLikePreeti(text: string): boolean;
  /** Paste and clean up; a written-out chorus becomes labels and an order. */
  cleanup(text: string, lang: string): Cleaned;
  /** Roman typing: `prabhu` → प्रभु. */
  romanToDevanagari(text: string): string;
  /** The text with its chords taken out, line by line (task 2c-01). */
  stripChords(text: string): string;
  /** A chord moved by `steps` semitones, spelled with flats or sharps. */
  transposeChord(chord: string, steps: number, flats: boolean): string;
  /** A key moved by `steps` semitones, spelled the usual way for the new key. */
  transposeKey(key: string, steps: number): string;
  /** Are this key's chords usually spelled with flats? */
  prefersFlats(key: string): boolean;
  /** Is this a key the song rules accept (`G`, `Bb`, `F#m`)? */
  isKey(key: string): boolean;
}

export interface Cleaned {
  text: string;
  /** Section names in sung order, or empty for "as written". */
  order: string[];
  chorusFound: boolean;
}

/** Wrap the raw WASM exports. Text is NFC-normalized here (hard rule 2). */
export function createEngine(exports: typeof wasm): LyricsEngine {
  return {
    parse: (text) => exports.parseLyrics(text.normalize('NFC')) as ParsedSong,
    buildSlides: (text, order, linesPerSlide) =>
      exports.buildSlides(text.normalize('NFC'), order, linesPerSlide) as SlideDeck,
    romanize: (text) => exports.romanize(text.normalize('NFC')),
    labelLines: (text) => Array.from(exports.labelLines(text.normalize('NFC')), (flag) => flag === 1),
    // Preeti input is Latin letters: no NFC needed going in; the result is.
    preetiToUnicode: (text) => exports.preetiToUnicode(text).normalize('NFC'),
    looksLikePreeti: (text) => exports.looksLikePreeti(text),
    cleanup: (text, lang) => exports.cleanupLyrics(text.normalize('NFC'), lang) as Cleaned,
    romanToDevanagari: (text) => exports.romanToDevanagari(text).normalize('NFC'),
    stripChords: (text) => exports.stripChords(text.normalize('NFC')),
    transposeChord: (chord, steps, flats) => exports.transposeChord(chord, steps, flats),
    transposeKey: (key, steps) => exports.transposeKey(key, steps),
    prefersFlats: (key) => exports.prefersFlats(key),
    isKey: (key) => exports.isKey(key),
  };
}

let loading: Promise<LyricsEngine> | null = null;

/** Load the WASM once; later calls return the same engine. */
export function loadLyrics(): Promise<LyricsEngine> {
  loading ??= init().then(() => createEngine(wasm));
  return loading;
}

/**
 * Chords moved by `steps` semitones for a service (task 2c-01), spelled
 * for the new key: flats in keys usually written with flats. With no key
 * written, sharps. Zero steps gives the chords back unchanged.
 */
export function transposeChords(
  chords: ChordAt[][] | null,
  steps: number,
  key: string | null,
  engine: Pick<LyricsEngine, 'transposeChord' | 'transposeKey' | 'prefersFlats'>,
): ChordAt[][] | null {
  if (!chords || steps % 12 === 0) return chords;
  const flats = key ? engine.prefersFlats(engine.transposeKey(key, steps)) : false;
  return chords.map((line) => line.map((c) => ({ at: c.at, chord: engine.transposeChord(c.chord, steps, flats) })));
}
