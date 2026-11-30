// Loose text forms for search. Both the query and the song fields go
// through the same function, so spelling differences cancel out.
// The rules are listed in docs/DATA_SHAPES.md section 2.
//
// Unicode escapes (ी) are used instead of the characters themselves,
// because several of them are invisible or combine with their neighbours.

const DEVANAGARI_DIGITS = /[०-९]/g;

/** "१२" → "12". Song numbers may be typed with either digit set. */
export function latinDigits(text: string): string {
  return text.replace(DEVANAGARI_DIGITS, (d) => String(d.charCodeAt(0) - 0x0966));
}

export function hasDevanagari(text: string): boolean {
  return /[ऀ-ॿ]/.test(text);
}

/**
 * Loose romanized form. Lower case, accents removed, punctuation to spaces,
 * then common spelling variants made equal:
 *   chh → ch, sh → s, w → v, any doubled letter → single
 *   (aa → a, ll → l, chch → ch), and a final h after a vowel is dropped (yah → ya).
 * So "halleluyah" and "haleluya", or "yeshu" and "yesu", are equal.
 */
export function looseRoman(text: string): string {
  return text
    .normalize('NFD')
    .replace(/[̀-ͯ]/g, '') // accents: ā → a
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, ' ')
    .replace(/chh/g, 'ch')
    .replace(/sh/g, 's')
    .replace(/w/g, 'v')
    .replace(/([a-z]h)\1+/g, '$1') // chch → ch, thth → th
    .replace(/([a-z])\1+/g, '$1') // aa → a, ll → l
    .replace(/([aeiou])h\b/g, '$1') // yah → ya
    .trim();
}

/**
 * Loose Devanagari form. NFC, then spellings Nepali typists often mix up
 * are made equal:
 *   ी → ि, ू → ु (long and short vowel signs), ई → इ, ऊ → उ,
 *   ँ → ं (chandrabindu and anusvara),
 *   zero-width joiners removed, punctuation (। , etc.) to spaces.
 */
export function looseDevanagari(text: string): string {
  return latinDigits(text.normalize('NFC'))
    .replace(/[‌‍]/g, '') // zero-width non-joiner and joiner
    .replace(/ी/g, 'ि') // ी → ि
    .replace(/ू/g, 'ु') // ू → ु
    .replace(/ई/g, 'इ') // ई → इ
    .replace(/ऊ/g, 'उ') // ऊ → उ
    .replace(/ँ/g, 'ं') // ँ → ं
    .replace(/[।॥]/g, ' ') // । ॥
    .replace(/[^ऀ-ॿ0-9a-z]+/gi, ' ')
    .replace(/\s+/g, ' ')
    .trim()
    .toLowerCase();
}
