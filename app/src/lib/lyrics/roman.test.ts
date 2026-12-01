import { describe, expect, it } from 'vitest';
import type { Slide } from './index';
import { withRoman } from './roman';

// Invented lines only (CLAUDE.md hard rule 10).
const slide = (lines: string[]): Slide => ({
  sectionName: 'v1',
  sectionLabel: null,
  indexInSection: 0,
  orderIndex: 0,
  lines,
  roman: null,
  chords: null,
});
const fake = (line: string) => `R(${line})`;

describe('withRoman', () => {
  it('romanizes every line when the song has no romanized text', () => {
    const out = withRoman([slide(['क', 'ख']), slide(['ग'])], null, fake);
    expect(out.map((s) => s.roman)).toEqual([['R(क)', 'R(ख)'], ['R(ग)']]);
  });

  it("uses the song's own romanized text when it lines up", () => {
    const out = withRoman([slide(['क', 'ख'])], [slide(['ka', 'kha'])], fake);
    expect(out[0]?.roman).toEqual(['ka', 'kha']);
  });

  it('falls back to the romanizer when the shapes differ', () => {
    expect(withRoman([slide(['क', 'ख'])], [slide(['ka'])], fake)[0]?.roman).toEqual(['R(क)', 'R(ख)']);
    expect(withRoman([slide(['क'])], [slide(['ka']), slide(['kha'])], fake)[0]?.roman).toEqual(['R(क)']);
  });

  it('leaves the input slides unchanged', () => {
    const input = [slide(['क'])];
    withRoman(input, null, fake);
    expect(input[0]?.roman).toBeNull();
  });
});
