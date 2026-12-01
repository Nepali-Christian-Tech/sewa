// A song's key (task 2c-01): a root A to G, an optional # or b, and m for
// minor: G, Bb, F#m. The same rule as `is_key` in crates/lyrics/src/chords.rs
// (where every such root is a note), so the editor can say what is wrong
// before saving, without the lyrics engine.
const KEY = /^[A-G][#b]?m?$/;

export function isSongKey(text: string): boolean {
  return KEY.test(text.trim());
}

/** The keys offered as suggestions in the editor. */
export const COMMON_KEYS = ['C', 'D', 'E', 'F', 'G', 'A', 'B', 'Bb', 'Eb', 'Ab', 'Db', 'F#', 'Am', 'Bm', 'Cm', 'Dm', 'Em', 'Fm', 'Gm', 'F#m', 'C#m'];
