import { describe, expect, it } from 'vitest';
import { base64ToBytes, bytesToBase64, fitWithin } from './images';

describe('own background images (task 2d-02)', () => {
  it('fits a picture within full HD, never larger', () => {
    expect(fitWithin(4000, 3000)).toEqual({ width: 1440, height: 1080 });
    expect(fitWithin(3840, 1080)).toEqual({ width: 1920, height: 540 });
    expect(fitWithin(800, 600)).toEqual({ width: 800, height: 600 });
  });

  it('turns bytes into base64 and back, for large images too', () => {
    const bytes = new Uint8Array(100_000).map((_, i) => i % 251);
    expect(base64ToBytes(bytesToBase64(bytes))).toEqual(bytes);
  });
});
