// Chords placed over their letters (task 2c-01). Plain TypeScript with no
// WASM, so the print page and the stage screen can use it cheaply.

/** A chord and where it falls: a letter (code point) position in the line without chords. */
export interface ChordAt {
  at: number;
  chord: string;
}

/** A piece of a line with chords: the chord that starts it (if any) and its text. */
export interface ChordPiece {
  chord: string | null;
  text: string;
}

/**
 * A line cut where its chords fall, so each chord can sit above the
 * letters it starts on (task 2c-01: printed sheets and the stage screen). Positions count letters (code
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

