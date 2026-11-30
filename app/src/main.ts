import { mount } from 'svelte';
import './styles/fonts.css';
import './styles/tokens.css';
import './styles/base.css';
import App from './App.svelte';
import Unsupported from './Unsupported.svelte';
import { setLocale } from './lib/i18n/i18n.svelte';
import { loadPrefs } from './lib/settings/prefs';
import { missingFeatures, type FeatureHost } from './lib/support';

const target = document.getElementById('app');
if (!target) throw new Error('#app element missing from index.html');

// Saved language and theme apply before the first paint, so the screen
// does not flash the defaults.
const prefs = loadPrefs();
setLocale(prefs.locale);
document.documentElement.dataset.theme = prefs.theme;

// An old browser gets a clear message instead of a half-working app.
const missing = missingFeatures(window as unknown as FeatureHost);

export default missing.length > 0 ? mount(Unsupported, { target, props: { missing } }) : mount(App, { target });
