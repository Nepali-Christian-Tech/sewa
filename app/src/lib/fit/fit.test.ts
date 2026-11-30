import { describe, expect, it } from 'vitest';
import { largestFitting, shouldWrap } from './fit';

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
