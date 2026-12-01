// A date as the interface shows it (task 2b-04): "2024-01-15" in the
// interface's digits, and in the Nepali interface the Bikram Sambat date
// beside it: "२०२४-०१-१५ (१ माघ २०८०)". Outside the BS table only the
// English date is shown.
import { current, localDigits } from '../i18n/i18n.svelte';
import { formatBikramSambat, toBikramSambat } from './bikramSambat';

/** `iso` is a day ("2024-01-15") or a full ISO time, whose date is used. */
export function displayDate(iso: string): string {
  const day = iso.slice(0, 10);
  const shown = localDigits(day);
  if (current.locale !== 'ne') return shown;
  const bs = toBikramSambat(day);
  return bs ? `${shown} (${formatBikramSambat(bs)})` : shown;
}
