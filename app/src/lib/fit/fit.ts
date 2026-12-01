/**
 * Largest whole number in [min, max] for which `fits` is true, assuming
 * `fits` is true up to some point and false after it. Binary search, so a
 * 1000 px range costs about 10 layout measurements. `fitText` uses it only
 * as a fallback; the tests use it as the exact answer to compare against.
 * Returns `min` when even `min` does not fit.
 */
export function largestFitting(min: number, max: number, fits: (size: number) => boolean): number {
  if (max <= min || !fits(min)) return min;
  let lo = min;
  let hi = max;
  while (lo < hi) {
    const mid = Math.ceil((lo + hi) / 2);
    if (fits(mid)) lo = mid;
    else hi = mid - 1;
  }
  return lo;
}

/**
 * Wrapping breaks the lines the way they were written, which singers rely
 * on, so only wrap when it makes the text clearly larger. Ordinary 2- and
 * 4-line slides gain less than 1.3x from wrapping and keep their lines; a
 * line far too long for the screen gains 2x or more and wraps.
 */
export const WRAP_GAIN = 1.5;

export function shouldWrap(oneRowSize: number, wrappedSize: number): boolean {
  return wrappedSize >= oneRowSize * WRAP_GAIN;
}

export interface Box {
  width: number;
  height: number;
}

/**
 * Lays the text out at `size` px, kept on one row per line (`wrap` false)
 * or wrapping inside the box (`wrap` true), and returns the space it
 * takes. Each call is one browser layout, the expensive part, so
 * `fitText` makes as few as it can.
 */
export type Measure = (size: number, wrap: boolean) => Box;

export interface Fit {
  size: number;
  wrap: boolean;
}

/** Size used for the first measurement. Any size works; this one keeps rounding small. */
const REFERENCE_SIZE = 100;
/** Step when the estimate needs adjusting: about one visible size step. */
const STEP = 0.05;
/** Safety limit on adjustment steps, so a strange layout can never loop for long. */
const MAX_STEPS = 12;

/**
 * The largest font size at which the text fits the box, and whether it
 * wraps. Same rules as before (each line on one row unless wrapping makes
 * the text at least WRAP_GAIN times larger; never larger than `maxSize`;
 * never overflowing), with far fewer layouts:
 *
 * 1. Measure once at a reference size. Text width and height grow in
 *    proportion to the font size, so the one-row size can be calculated,
 *    then checked (usually 2 layouts in all).
 * 2. If the height is what limits the one-row size, wrapping would only
 *    make the text taller, so it cannot help: done.
 * 3. Otherwise check whether wrapping allows WRAP_GAIN times the size
 *    (1 layout). If not: done, one row.
 * 4. If it does, start from an estimate based on area and adjust in 5%
 *    steps (usually 2 to 4 layouts).
 *
 * The old version searched both modes by bisection: about 18 layouts per
 * slide in each window.
 */
export function fitText(box: Box, minSize: number, maxSize: number, measure: Measure): Fit {
  const fits = (size: number, wrap: boolean) => {
    const m = measure(size, wrap);
    return m.width <= box.width && m.height <= box.height;
  };
  if (maxSize <= minSize || box.width <= 0 || box.height <= 0) return { size: minSize, wrap: false };

  const ref = measure(REFERENCE_SIZE, false);
  if (ref.width <= 0 || ref.height <= 0) {
    // Nothing measurable (no text yet): fall back to the exact search.
    return { size: largestFitting(minSize, maxSize, (s) => fits(s, false)), wrap: false };
  }

  // 1. One row per line: calculate, then check, shrinking if rounding or
  //    a fixed-size gap made the estimate a little too big.
  const byWidth = (REFERENCE_SIZE * box.width) / ref.width;
  const byHeight = (REFERENCE_SIZE * box.height) / ref.height;
  let oneRow = clamp(Math.floor(Math.min(byWidth, byHeight)), minSize, maxSize);
  let oneRowFits = fits(oneRow, false);
  for (let i = 0; i < MAX_STEPS && !oneRowFits && oneRow > minSize; i++) {
    oneRow = Math.max(minSize, Math.floor(oneRow * (1 - STEP / 2)));
    oneRowFits = fits(oneRow, false);
  }
  // The estimate was far off (should not happen): use the exact search.
  if (!oneRowFits && oneRow > minSize) oneRow = largestFitting(minSize, oneRow, (s) => fits(s, false));

  // `target`: the smallest wrapped size worth having, known to fit.
  let target: number;
  if (oneRowFits) {
    // 2. Height-limited, or already at the cap: wrapping cannot help.
    if (byHeight <= byWidth || oneRow >= maxSize) return { size: oneRow, wrap: false };

    // 3. Does wrapping give at least WRAP_GAIN times the size?
    target = Math.ceil(oneRow * WRAP_GAIN);
    if (target > maxSize || !fits(target, true)) return { size: oneRow, wrap: false };
  } else {
    // Even the smallest size is too wide for one row (a long verse, or two
    // verses with a second translation, in a small box): wrap, which is
    // never worse than running off the screen (task 2a-01).
    if (!fits(minSize, true)) return { size: minSize, wrap: true };
    target = minSize;
  }

  // 4. Wrapping wins. Estimate from area: the text's area at the reference
  //    size, scaled, filling the box. Then adjust in 5% steps.
  const estimate = Math.floor(REFERENCE_SIZE * Math.sqrt((box.width * box.height) / (ref.width * ref.height)));
  let size = clamp(estimate, target, maxSize);
  if (fits(size, true)) {
    for (let i = 0; i < MAX_STEPS && size < maxSize; i++) {
      const bigger = Math.min(maxSize, Math.ceil(size * (1 + STEP)));
      if (!fits(bigger, true)) break;
      size = bigger;
    }
  } else {
    let ok = false;
    for (let i = 0; i < MAX_STEPS && !ok && size > target; i++) {
      size = Math.max(target, Math.floor(size * (1 - STEP)));
      ok = size === target || fits(size, true);
    }
    // `target` was checked above and fits, so it is always a safe answer.
    if (!ok) size = target;
  }
  return { size, wrap: true };
}

function clamp(n: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, n));
}

/**
 * Remembers finished fits, so going Back, or a chorus that comes round
 * again, costs no layouts at all. The key must include everything that
 * changes the result: the text, the box size, and the size limit.
 * Oldest entries are dropped past `limit`.
 */
export class FitCache {
  #entries = new Map<string, Fit>();

  constructor(readonly limit = 200) {}

  get(key: string): Fit | undefined {
    return this.#entries.get(key);
  }

  set(key: string, fit: Fit) {
    this.#entries.delete(key);
    this.#entries.set(key, fit);
    // A Map keeps insertion order, so the first key is the oldest.
    if (this.#entries.size > this.limit) {
      const oldest = this.#entries.keys().next().value;
      if (oldest !== undefined) this.#entries.delete(oldest);
    }
  }

  /** Forget everything, for example when the fonts finish loading and widths change. */
  clear() {
    this.#entries.clear();
  }
}
