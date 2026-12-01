import { mount } from 'svelte';
import '../styles/fonts.css';
import '../styles/tokens.css';
import '../styles/base.css';
import Follow from './Follow.svelte';
import { setLocale } from '../lib/i18n/i18n.svelte';
import { loadPrefs } from '../lib/settings/prefs';

const target = document.getElementById('app');
if (!target) throw new Error('#app element missing from follow.html');

// A phone uses the language saved on it (the app's default when none).
setLocale(loadPrefs().locale);

export default mount(Follow, { target });
