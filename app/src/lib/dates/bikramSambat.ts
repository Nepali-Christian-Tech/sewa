// Bikram Sambat (BS), the Nepali calendar (task 2b-04). Month lengths
// change from year to year and come from published tables, so they are
// listed here, not calculated. Pure functions, unit tested.
//
// The table covers BS 2075 to 2086 (about April 2018 to April 2030): the
// years where two independent published tables agree exactly and every
// year has 365 or 366 days. Sources, read on 2026-12-02:
// - sonill/nepali-dates, data/calendar-data.json (MIT; cites Nepal
//   Panchanga Nirnayak Samiti)
// - amitgaru/nepali-datetime, nepali_datetime/data/calendar_bs.csv (Apache-2.0)
// Outside the table no BS date is shown (never a guessed one). To extend
// it, add rows from an official calendar and a test for the new years.

/** Days in each month, Baishakh to Chaitra, from BS 2075 on. */
const MONTH_DAYS: readonly (readonly number[])[] = [
  [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 2075
  [31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 30], // 2076
  [31, 32, 31, 32, 31, 30, 30, 30, 29, 30, 29, 31], // 2077
  [31, 31, 31, 32, 31, 31, 30, 29, 30, 29, 30, 30], // 2078
  [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 2079
  [31, 32, 31, 32, 31, 30, 30, 30, 29, 29, 30, 30], // 2080
  [31, 32, 31, 32, 31, 30, 30, 30, 29, 30, 29, 31], // 2081
  [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 2082
  [31, 31, 32, 31, 31, 31, 30, 29, 30, 29, 30, 30], // 2083
  [31, 31, 32, 31, 31, 30, 30, 30, 29, 30, 30, 30], // 2084
  [31, 32, 31, 32, 30, 31, 30, 30, 29, 30, 30, 30], // 2085
  [30, 32, 31, 32, 31, 30, 30, 30, 29, 30, 30, 30], // 2086
];
const FIRST_YEAR = 2075;

/**
 * 1 Baishakh 2080 was 14 April 2023 (Nepali New Year). With the table it
 * also gives 1 Magh 2080 = 15 January 2024 (Maghe Sankranti) and
 * 1 Baishakh 2081 = 13 April 2024; the tests check these.
 */
const ANCHOR_YEAR = 2080;
const ANCHOR_DAY = dayNumber(2023, 4, 14);

/** Nepali month names, Baishakh to Chaitra, as usually written. */
export const MONTH_NAMES = ['बैशाख', 'जेठ', 'असार', 'साउन', 'भदौ', 'असोज', 'कात्तिक', 'मंसिर', 'पुस', 'माघ', 'फागुन', 'चैत'] as const;

export interface BsDate {
  year: number;
  /** 1 (Baishakh) to 12 (Chaitra). */
  month: number;
  day: number;
}

/** Days since 1970-01-01 for a Gregorian date (UTC, so no time-zone shifts). */
function dayNumber(year: number, month: number, day: number): number {
  return Date.UTC(year, month - 1, day) / 86_400_000;
}

const yearLength = (row: readonly number[]) => row.reduce((a, b) => a + b, 0);

/** The day number of 1 Baishakh of each year in the table, and one past the end. */
const YEAR_STARTS: number[] = (() => {
  let start = ANCHOR_DAY;
  for (let y = ANCHOR_YEAR - 1; y >= FIRST_YEAR; y--) start -= yearLength(MONTH_DAYS[y - FIRST_YEAR]!);
  const starts = [start];
  for (const row of MONTH_DAYS) starts.push(starts[starts.length - 1]! + yearLength(row));
  return starts;
})();

/** "2024-01-15" (or a longer ISO time, whose first ten letters are used) to a day number, or null. */
function parseDay(iso: string): number | null {
  const match = /^(\d{4})-(\d{2})-(\d{2})/.exec(iso);
  if (!match) return null;
  return dayNumber(Number(match[1]), Number(match[2]), Number(match[3]));
}

/** The BS date of a Gregorian day ("2024-01-15"), or null outside the table. */
export function toBikramSambat(iso: string): BsDate | null {
  const day = parseDay(iso);
  if (day === null || day < YEAR_STARTS[0]! || day >= YEAR_STARTS[YEAR_STARTS.length - 1]!) return null;
  let index = 0;
  while (day >= YEAR_STARTS[index + 1]!) index++;
  let rest = day - YEAR_STARTS[index]!;
  const months = MONTH_DAYS[index]!;
  let month = 0;
  while (rest >= months[month]!) rest -= months[month++]!;
  return { year: FIRST_YEAR + index, month: month + 1, day: rest + 1 };
}

/** The Gregorian day ("2024-01-15") of a BS date, or null outside the table or for a day that does not exist. */
export function fromBikramSambat(bs: BsDate): string | null {
  const months = MONTH_DAYS[bs.year - FIRST_YEAR];
  if (!months || bs.month < 1 || bs.month > 12 || bs.day < 1 || bs.day > months[bs.month - 1]!) return null;
  let day = YEAR_STARTS[bs.year - FIRST_YEAR]!;
  for (let m = 0; m < bs.month - 1; m++) day += months[m]!;
  day += bs.day - 1;
  return new Date(day * 86_400_000).toISOString().slice(0, 10);
}

/** "१५ माघ २०८०": day, month name, and year, in Devanagari digits. */
export function formatBikramSambat(bs: BsDate): string {
  const digits = (n: number) => String(n).replace(/\d/g, (d) => String.fromCharCode(0x0966 + Number(d)));
  return `${digits(bs.day)} ${MONTH_NAMES[bs.month - 1]} ${digits(bs.year)}`;
}
