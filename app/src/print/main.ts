// The print page (task 2b-03): lyric sheets for the browser's own Print,
// to paper or PDF. Opened in a new tab by `openPrint` (lib/print/job.ts).
import { mount } from 'svelte';
import '../styles/fonts.css';
import '../styles/tokens.css';
import '../styles/base.css';
import Print from './Print.svelte';
import { setLocale } from '../lib/i18n/i18n.svelte';
import { loadPrefs } from '../lib/settings/prefs';

const target = document.getElementById('app');
if (!target) throw new Error('#app element missing from print.html');

setLocale(loadPrefs().locale);
// Sheets are paper: the light theme always, so controls match the white page.
document.documentElement.dataset.theme = 'light';

export default mount(Print, { target });
