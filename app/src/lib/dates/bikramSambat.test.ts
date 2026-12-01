import { describe, expect, it } from 'vitest';
import { formatBikramSambat, fromBikramSambat, toBikramSambat } from './bikramSambat';

describe('Bikram Sambat', () => {
  // Well-known dates. The owner confirms these against a printed Nepali
  // calendar (docs/TASKS.md 2b-04).
  it('matches known dates', () => {
    expect(toBikramSambat('2023-04-14')).toEqual({ year: 2080, month: 1, day: 1 }); // New Year 2080
    expect(toBikramSambat('2024-01-15')).toEqual({ year: 2080, month: 10, day: 1 }); // Maghe Sankranti 2080
    expect(toBikramSambat('2024-04-13')).toEqual({ year: 2081, month: 1, day: 1 }); // New Year 2081
    expect(toBikramSambat('2025-04-14')).toEqual({ year: 2082, month: 1, day: 1 }); // New Year 2082
  });

  it('reads a full ISO time by its date', () => {
    expect(toBikramSambat('2024-01-15T22:10:00Z')).toEqual({ year: 2080, month: 10, day: 1 });
  });

  it('walks every day of the table without a gap or a repeat', () => {
    let iso = fromBikramSambat({ year: 2075, month: 1, day: 1 })!;
    let previous = toBikramSambat(iso)!;
    expect(previous).toEqual({ year: 2075, month: 1, day: 1 });
    let days = 1;
    for (;;) {
      const next = new Date(Date.parse(`${iso}T00:00:00Z`) + 86_400_000).toISOString().slice(0, 10);
      const bs = toBikramSambat(next);
      if (!bs) break;
      // The next day is either the next day of the month, or the 1st of the next month or year.
      const sameMonth = bs.year === previous.year && bs.month === previous.month && bs.day === previous.day + 1;
      const newMonth = bs.day === 1 && (bs.month === previous.month + 1 || (bs.month === 1 && bs.year === previous.year + 1));
      expect(sameMonth || newMonth, `${next}`).toBe(true);
      expect(fromBikramSambat(bs)).toBe(next);
      previous = bs;
      iso = next;
      days++;
    }
    // Twelve years of 365 or 366 days.
    expect(days).toBeGreaterThanOrEqual(12 * 365);
    expect(days).toBeLessThanOrEqual(12 * 366);
    expect(previous).toEqual({ year: 2086, month: 12, day: 30 });
  });

  it('shows nothing outside the table, rather than a guess', () => {
    expect(toBikramSambat('2018-04-13')).toBeNull();
    expect(toBikramSambat('2018-04-14')).toEqual({ year: 2075, month: 1, day: 1 });
    expect(toBikramSambat('2035-01-01')).toBeNull();
    expect(toBikramSambat('not a date')).toBeNull();
    expect(fromBikramSambat({ year: 2090, month: 1, day: 1 })).toBeNull();
    expect(fromBikramSambat({ year: 2080, month: 4, day: 33 })).toBeNull();
  });

  it('writes the date the Nepali way', () => {
    expect(formatBikramSambat({ year: 2080, month: 10, day: 15 })).toBe('१५ माघ २०८०');
    expect(formatBikramSambat({ year: 2083, month: 1, day: 1 })).toBe('१ बैशाख २०८३');
  });
});
