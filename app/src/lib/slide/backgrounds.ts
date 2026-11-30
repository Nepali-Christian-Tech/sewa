// Built-in slide backgrounds (docs/DESIGN.md section 1): four colours and
// a few bundled images. Images live in public/backgrounds and are small
// SVGs. Paths are relative, so both the operator page and the output
// window resolve them from the same folder.
import type { MessageKey } from '../i18n/i18n.svelte';
import type { Background } from '../live/messages';

export interface BuiltInBackground {
  background: Background;
  name: MessageKey;
  /** Colour for the swatch itself (images show a thumbnail instead). */
  swatch: string;
}

export const BACKGROUNDS: BuiltInBackground[] = [
  { background: { type: 'color', value: '#16233f' }, name: 'background.navy', swatch: '#16233f' },
  { background: { type: 'color', value: '#000000' }, name: 'background.black', swatch: '#000000' },
  { background: { type: 'color', value: '#12382e' }, name: 'background.forest', swatch: '#12382e' },
  { background: { type: 'color', value: '#4a1626' }, name: 'background.maroon', swatch: '#4a1626' },
  { background: { type: 'image', value: 'backgrounds/dawn.svg' }, name: 'background.dawn', swatch: '#7a4a5a' },
  { background: { type: 'image', value: 'backgrounds/mountains.svg' }, name: 'background.mountains', swatch: '#3b5a80' },
  { background: { type: 'image', value: 'backgrounds/light.svg' }, name: 'background.light', swatch: '#8a6a45' },
  { background: { type: 'image', value: 'backgrounds/waves.svg' }, name: 'background.waves', swatch: '#14485a' },
];

export function sameBackground(a: Background, b: Background): boolean {
  return a.type === b.type && a.value === b.value;
}

/** Load the bundled images early, so changing background never waits for one. */
export function preloadBackgrounds(): void {
  for (const { background } of BACKGROUNDS) {
    if (background.type === 'image') new Image().src = background.value;
  }
}
