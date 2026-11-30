// Tiny translation helper. The file ends in `.svelte.ts` so it can use
// Svelte runes: `$state` makes `current.locale` reactive, so every
// component that calls t() re-renders when the language changes.
import { en } from './en';
import { ne } from './ne';

export type MessageKey = keyof typeof en;
export type Messages = Record<MessageKey, string>;
export type Locale = 'ne' | 'en';

const catalogs: Record<Locale, Messages> = { en, ne };

export const current = $state<{ locale: Locale }>({ locale: 'ne' });

export function setLocale(locale: Locale): void {
  current.locale = locale;
  document.documentElement.lang = locale;
}

/** Look up a string and fill `{name}` placeholders from `params`. */
export function t(key: MessageKey, params?: Record<string, string | number>): string {
  return format(catalogs[current.locale][key], params);
}

const DEVANAGARI_DIGITS = '०१२३४५६७८९';

/** Write Latin digits as Devanagari digits: "Verse 12" → "Verse १२". */
export function toDevanagariDigits(text: string): string {
  return text.replace(/[0-9]/g, (d) => DEVANAGARI_DIGITS[Number(d)] ?? d);
}

/** Numbers in the interface language: Devanagari digits in Nepali. */
export function localDigits(value: string | number): string {
  const text = String(value);
  return current.locale === 'ne' ? toDevanagariDigits(text) : text;
}

/** Pure placeholder filler, exported for tests. Unknown placeholders are left as written. */
export function format(template: string, params?: Record<string, string | number>): string {
  if (!params) return template;
  return template.replace(/\{(\w+)\}/g, (whole, name: string) =>
    name in params ? String(params[name]) : whole,
  );
}
