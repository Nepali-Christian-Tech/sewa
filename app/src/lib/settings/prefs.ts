// Tiny interface settings kept in localStorage (CLAUDE.md: "localStorage
// only for tiny settings"). Reading and writing never throw: private
// windows and blocked storage just fall back to the defaults.
import type { Locale } from '../i18n/i18n.svelte';

export interface UiPrefs {
  theme: 'dark' | 'light';
  /** Focus mode hides the service list. */
  focus: boolean;
  /** The live panel collapsed to make room; its status moves to the top bar. */
  liveCollapsed: boolean;
  locale: Locale;
  /** The first-run tips were closed with "Got it". */
  tipsDismissed: boolean;
  /** A second Bible translation shown under the first (task 2a-01), or null. */
  secondTranslation: string | null;
}

export const DEFAULT_PREFS: UiPrefs = {
  theme: 'dark',
  focus: false,
  liveCollapsed: false,
  locale: 'ne',
  tipsDismissed: false,
  secondTranslation: null,
};

const KEY = 'webpresent.ui';

/** Only the parts of Storage we use, so tests can pass a plain object. */
export type SmallStorage = Pick<Storage, 'getItem' | 'setItem'>;

function storage(): SmallStorage | null {
  try {
    return globalThis.localStorage ?? null;
  } catch {
    return null; // some browsers throw just for reading `localStorage`
  }
}

/** Saved settings, with anything missing or invalid replaced by its default. */
export function loadPrefs(store: SmallStorage | null = storage()): UiPrefs {
  let saved: Partial<UiPrefs> = {};
  try {
    saved = JSON.parse(store?.getItem(KEY) ?? '{}') as Partial<UiPrefs>;
  } catch {
    saved = {};
  }
  return {
    theme: saved.theme === 'light' ? 'light' : 'dark',
    focus: saved.focus === true,
    liveCollapsed: saved.liveCollapsed === true,
    locale: saved.locale === 'en' ? 'en' : 'ne',
    tipsDismissed: saved.tipsDismissed === true,
    secondTranslation: typeof saved.secondTranslation === 'string' && saved.secondTranslation ? saved.secondTranslation : null,
  };
}

export function savePrefs(prefs: UiPrefs, store: SmallStorage | null = storage()): void {
  try {
    store?.setItem(KEY, JSON.stringify(prefs));
  } catch {
    // Storage full or blocked: the setting still applies until reload.
  }
}
