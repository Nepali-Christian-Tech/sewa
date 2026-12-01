// Loads the real WASM build in Node and checks the shapes crossing the
// Rust/JavaScript boundary. The parsing rules themselves are tested in Rust.
import { readFileSync } from 'node:fs';
import { beforeAll, describe, expect, it } from 'vitest';
import * as wasm from './pkg/lyrics_wasm';
import { createEngine, type LyricsEngine } from './index';

let engine: LyricsEngine;

beforeAll(() => {
  const bytes = readFileSync(new URL('./pkg/lyrics_wasm_bg.wasm', import.meta.url));
  wasm.initSync({ module: bytes });
  engine = createEngine(wasm);
});

describe('lyrics engine (WASM)', () => {
  it('converts Preeti and recognises it', () => {
    expect(engine.preetiToUnicode("k|e' d]/f] Hof]lt")).toBe('प्रभु मेरो ज्योति');
    expect(engine.looksLikePreeti("k|e' d]/f] Hof]lt")).toBe(true);
    expect(engine.looksLikePreeti('Morning light is breaking')).toBe(false);
  });

  it('cleans up pasted lyrics and finds a written-out chorus', () => {
    const cleaned = engine.cleanup('क  ख\n\nग\n\nघ\n\nग', 'ne');
    expect(cleaned).toEqual({ text: 'पद १\nक ख\n\nकोरस\nग\n\nपद २\nघ', order: ['v1', 'c1', 'v2', 'c1'], chorusFound: true });
  });

  it('turns roman typing into Devanagari', () => {
    expect(engine.romanToDevanagari('prabhu')).toBe('प्रभु');
  });

  it('marks label lines', () => {
    expect(engine.labelLines('पद १\nनमूना\n\nकोरस:\nChorus line')).toEqual([true, false, false, true, false]);
  });

  it('romanizes through the WASM', () => {
    expect(engine.romanize('मेरो साथ\nनयाँ')).toBe('Mero sath\nNaya');
  });

  it('parses into the documented shape', () => {
    const song = engine.parse('पहिलो पङ्क्ति\n\nकोरस\nगाऔं गाऔं\n');
    expect(song).toEqual({
      sections: [
        { name: 'v1', label: null, stanzas: [{ lines: ['पहिलो पङ्क्ति'], roman: null, chords: null }] },
        { name: 'c1', label: 'कोरस', stanzas: [{ lines: ['गाऔं गाऔं'], roman: null, chords: null }] },
      ],
      warnings: [],
    });
  });

  it('builds slides with camelCase fields', () => {
    const deck = engine.buildSlides('Verse 1\nx1\nx2\n\nx3\nx4\n', [], 4);
    expect(deck.slides).toEqual([
      {
        sectionName: 'v1',
        sectionLabel: 'Verse 1',
        indexInSection: 0,
        orderIndex: 0,
        lines: ['x1', 'x2', 'x3', 'x4'],
        roman: null,
        chords: null,
      },
    ]);
  });

  it('reports warnings with camelCase kinds and fields', () => {
    expect(engine.parse('x\n\nVerse 1\ny\n').warnings).toEqual([
      { kind: 'duplicateSection', label: 'Verse 1', renamedTo: 'v2' },
    ]);
    expect(engine.buildSlides('x\n', ['q7'], 2).warnings).toEqual([
      { kind: 'unknownSectionInOrder', name: 'q7' },
    ]);
  });

  it('normalizes to NFC before parsing', () => {
    // "ऩ" typed as न + nukta (two code points) comes back as the single
    // precomposed U+0929. (Not every nukta letter composes: क़ U+0958 is a
    // Unicode composition exclusion and stays as two code points in NFC.)
    const song = engine.parse('ऩ');
    expect(song.sections[0]?.stanzas[0]?.lines[0]).toBe('ऩ');
  });
});
