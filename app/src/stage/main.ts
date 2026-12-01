import { mount } from 'svelte';
import '../styles/fonts.css';
import '../styles/tokens.css';
import '../styles/base.css';
import Stage from './Stage.svelte';
import { setLocale } from '../lib/i18n/i18n.svelte';
import { loadPrefs } from '../lib/settings/prefs';

const target = document.getElementById('app');
if (!target) throw new Error('#app element missing from stage.html');

// The labels use the operator's language on this laptop (another screen: its own setting).
setLocale(loadPrefs().locale);

export default mount(Stage, { target });
