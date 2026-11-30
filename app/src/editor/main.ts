import { mount } from 'svelte';
import '../styles/fonts.css';
import '../styles/tokens.css';
import '../styles/base.css';
import Editor from './Editor.svelte';
import { setLocale } from '../lib/i18n/i18n.svelte';
import { loadPrefs } from '../lib/settings/prefs';

const target = document.getElementById('app');
if (!target) throw new Error('#app element missing from editor.html');

// Same language and theme as the operator screen.
const prefs = loadPrefs();
setLocale(prefs.locale);
document.documentElement.dataset.theme = prefs.theme;

export default mount(Editor, { target });
