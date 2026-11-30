import { mount } from 'svelte';
import '../styles/fonts.css';
import '../styles/tokens.css';
import '../styles/base.css';
import Output from './Output.svelte';
import { setLocale } from '../lib/i18n/i18n.svelte';
import { loadPrefs } from '../lib/settings/prefs';

const target = document.getElementById('app');
if (!target) throw new Error('#app element missing from output.html');

// The fullscreen hint uses the operator's language.
setLocale(loadPrefs().locale);

export default mount(Output, { target });
