/**
 * Largest whole number in [min, max] for which `fits` is true, assuming
 * `fits` is true up to some point and false after it. Binary search, so a
 * 1000 px range costs about 10 layout measurements.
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
