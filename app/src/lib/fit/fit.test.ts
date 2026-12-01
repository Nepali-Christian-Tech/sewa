import { describe, expect, it } from 'vitest';
import { FitCache, fitText, largestFitting, shouldWrap, type Box, type Measure } from './fit';

describe('largestFitting', () => {
  it('finds the boundary', () => {
    expect(largestFitting(10, 500, (n) => n <= 137)).toBe(137);
  });

  it('returns max when everything fits', () => {
    expect(largestFitting(10, 500, () => true)).toBe(500);
  });

  it('returns min when nothing fits', () => {
    expect(largestFitting(10, 500, () => false)).toBe(10);
  });

  it('handles an empty range', () => {
    expect(largestFitting(10, 10, () => true)).toBe(10);
    expect(largestFitting(10, 5, () => true)).toBe(10);
  });

  it('measures only a handful of times', () => {
    let calls = 0;
    largestFitting(8, 1200, (n) => {
      calls++;
      return n <= 300;
    });
    expect(calls).toBeLessThanOrEqual(12);
  });
});

describe('shouldWrap', () => {
  it('keeps authored lines when wrapping gains little', () => {
    expect(shouldWrap(102, 130)).toBe(false);
    expect(shouldWrap(100, 100)).toBe(false);
  });

  it('wraps when wrapping makes the text much larger', () => {
    expect(shouldWrap(61, 138)).toBe(true);
    expect(shouldWrap(100, 150)).toBe(true);
  });
});

/**
 * A fake text layout, close enough to a browser's for these tests: each
 * line is a list of word widths (in em). Kept on one row, a line is as
 * wide as its words and spaces; wrapped, words go onto as many rows as
 * the box needs. Every row is 1.5 em tall, plus `extra` fixed pixels (a
 * margin that does not grow with the font, which makes sizing non-linear).
 */
function textModel(lines: number[][], box: Box, extra = 0): { measure: Measure; calls: () => number } {
  let calls = 0;
  const SPACE = 0.3;
  const lineWidth = (words: number[]) => words.reduce((a, w) => a + w, 0) + SPACE * (words.length - 1);
  const measure: Measure = (size, wrap) => {
    calls++;
    if (!wrap) {
      const width = Math.max(...lines.map(lineWidth)) * size;
      return { width, height: lines.length * 1.5 * size + extra };
    }
    let rows = 0;
    let widest = 0;
    for (const words of lines) {
      let row = 0;
      rows++;
      for (const w of words) {
        const add = (row === 0 ? 0 : SPACE) + w;
        if (row > 0 && (row + add) * size > box.width) {
          rows++;
          row = w;
        } else {
          row += add;
        }
        widest = Math.max(widest, w * size);
      }
    }
    return { width: Math.max(box.width, widest), height: rows * 1.5 * size + extra };
  };
  return { measure, calls: () => calls };
}

/** The old algorithm: exact bisection in both modes. Used as the reference answer. */
function exact(box: Box, min: number, max: number, measure: Measure) {
  const fits = (s: number, wrap: boolean) => {
    const m = measure(s, wrap);
    return m.width <= box.width && m.height <= box.height;
  };
  const oneRow = largestFitting(min, max, (s) => fits(s, false));
  const wrapped = largestFitting(min, max, (s) => fits(s, true));
  return shouldWrap(oneRow, wrapped) ? { size: wrapped, wrap: true } : { size: oneRow, wrap: false };
}

const words = (n: number, width = 2.2) => Array.from({ length: n }, () => width);
// A projector box inside the 6% safe margin at 1280x720, and the size cap used by FitText.
const BOX: Box = { width: 1126, height: 634 };
const MAX = Math.floor(BOX.height / 1.5);

describe('fitText', () => {
  const cases: [string, number[][], number][] = [
    ['two short lyric lines', [words(5), words(4)], 0],
    ['four lyric lines', [words(5), words(6), words(4), words(5)], 0],
    ['eight lines (four with romanized lines)', Array.from({ length: 8 }, () => words(5)), 0],
    ['one very long Bible verse', [words(40)], 0],
    ['two verses on one slide', [words(30), words(26)], 0],
    ['one short word', [[3]], 0],
    ['a fixed-size gap that does not scale', [words(5), words(4)], 40],
  ];

  for (const [name, lines, extra] of cases) {
    it(`matches the exact search: ${name}`, () => {
      const reference = exact(BOX, 12, MAX, textModel(lines, BOX, extra).measure);
      const model = textModel(lines, BOX, extra);
      const fit = fitText(BOX, 12, MAX, model.measure);

      // Same decision about wrapping.
      expect(fit.wrap).toBe(reference.wrap);
      // Never larger than the exact answer, so it never overflows...
      expect(fit.size).toBeLessThanOrEqual(reference.size);
      // ...and at most about one 5% step smaller.
      expect(fit.size).toBeGreaterThanOrEqual(Math.floor(reference.size * 0.94));
      // Far fewer layouts than the old ~18.
      expect(model.calls()).toBeLessThanOrEqual(8);
    });
  }

  it('always returns a size that really fits', () => {
    for (const lines of [[words(5)], [words(40)], [words(12), words(3)], [[30]]]) {
      const model = textModel(lines, BOX);
      const fit = fitText(BOX, 12, MAX, model.measure);
      const m = model.measure(fit.size, fit.wrap);
      expect(m.height).toBeLessThanOrEqual(BOX.height);
      expect(m.width).toBeLessThanOrEqual(BOX.width);
    }
  });

  it('wraps rather than overflow when even the smallest size is too wide for one row (task 2a-01)', () => {
    // The operator's small live preview: two verses on a slide.
    const preview: Box = { width: 280, height: 158 };
    const lines = [words(30), words(26)];
    const model = textModel(lines, preview);
    const fit = fitText(preview, 12, Math.floor(preview.height / 1.5), model.measure);
    expect(fit.wrap).toBe(true);
    const m = model.measure(fit.size, fit.wrap);
    expect(m.width).toBeLessThanOrEqual(preview.width);
    expect(m.height).toBeLessThanOrEqual(preview.height);
  });

  it('copes with nothing to measure and with an empty box', () => {
    const empty: Measure = () => ({ width: 0, height: 0 });
    expect(fitText(BOX, 12, MAX, empty).wrap).toBe(false);
    expect(fitText({ width: 0, height: 0 }, 12, MAX, empty)).toEqual({ size: 12, wrap: false });
  });
});

describe('FitCache', () => {
  it('remembers, forgets the oldest past its limit, and clears', () => {
    const cache = new FitCache(2);
    cache.set('a', { size: 1, wrap: false });
    cache.set('b', { size: 2, wrap: false });
    cache.get('a');
    cache.set('c', { size: 3, wrap: true });
    expect(cache.get('a')).toBeUndefined(); // oldest by insertion
    expect(cache.get('b')).toEqual({ size: 2, wrap: false });
    expect(cache.get('c')).toEqual({ size: 3, wrap: true });
    cache.clear();
    expect(cache.get('b')).toBeUndefined();
  });
});
