// Language and theme for the pages other than the operator screen (editor,
// help, phone remote). The operator screen keeps these in its own prefs
// state and passes its handlers to LookControls instead.
// Both are saved with the other interface settings, so every page opens
// in the same language and theme next time.
import { setLocale, type Locale } from '../i18n/i18n.svelte';
import { loadPrefs, savePrefs } from './prefs';

export const look = $state({ light: loadPrefs().theme === 'light' });

export function chooseLocale(locale: Locale): void {
  setLocale(locale);
  savePrefs({ ...loadPrefs(), locale });
}

export function toggleTheme(): void {
  look.light = !look.light;
  const theme = look.light ? 'light' : 'dark';
  document.documentElement.dataset.theme = theme;
  savePrefs({ ...loadPrefs(), theme });
}
