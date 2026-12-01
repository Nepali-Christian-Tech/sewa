import { describe, expect, it } from 'vitest';
import { COMMON_KEYS, isSongKey } from './key';

describe('song keys', () => {
  it('accepts a root, an optional sharp or flat, and m for minor', () => {
    for (const key of ['G', 'Bb', 'F#', 'Am', 'C#m', 'Ebm', ' D ', ...COMMON_KEYS]) expect(isSongKey(key), key).toBe(true);
  });

  it('refuses anything else, as the server does', () => {
    for (const key of ['', 'H', 'g', 'Gmaj7', 'Bbb', 'C/E', 'Am7']) expect(isSongKey(key), key).toBe(false);
  });
});
