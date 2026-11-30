import { mount } from 'svelte';
import '../styles/fonts.css';
import '../styles/tokens.css';
import '../styles/base.css';
import Output from './Output.svelte';

const target = document.getElementById('app');
if (!target) throw new Error('#app element missing from output.html');

export default mount(Output, { target });
