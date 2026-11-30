import { describe, expect, it } from 'vitest';
import { liveStatus } from './live.svelte';

describe('liveStatus', () => {
  it('says not presenting whenever no output is connected', () => {
    expect(liveStatus(false, 'none', true)).toBe('notPresenting');
    expect(liveStatus(false, 'black', true)).toBe('notPresenting');
  });

  it('follows the hide state when an output is connected', () => {
    expect(liveStatus(true, 'none', true)).toBe('textShowing');
    expect(liveStatus(true, 'clear', true)).toBe('textCleared');
    expect(liveStatus(true, 'black', true)).toBe('black');
  });

  it('never says text is showing when no slide has been chosen', () => {
    expect(liveStatus(true, 'none', false)).toBe('noSlide');
    expect(liveStatus(true, 'black', false)).toBe('black');
  });
});
