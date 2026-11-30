import { describe, expect, it } from 'vitest';
import { codeFromHash, displayLink, isCode, joinLink, normalizeCode, spacedCode } from './codes';
import { qrPath } from '../qr/qr';

describe('room codes', () => {
  it('forgives how a code is typed', () => {
    expect(normalizeCode(' kp9-xek ')).toBe('KP9XEK');
    expect(isCode('kp9 xek')).toBe(true);
    expect(isCode('KP9XE')).toBe(false);
    expect(isCode('KP9XE0')).toBe(false); // 0 is never used
    expect(spacedCode('KP9XEK')).toBe('KP9 XEK');
  });

  it('reads the code from the address', () => {
    expect(codeFromHash('#code=kp9xek')).toBe('KP9XEK');
    expect(codeFromHash('#code=KP9%20XEK')).toBe('KP9XEK');
    expect(codeFromHash('#join')).toBe('join');
    expect(codeFromHash('#code=nope')).toBeNull();
    expect(codeFromHash('')).toBeNull();
  });

  it('builds links next to the current page', () => {
    expect(displayLink('https://example.org/app/index.html#list=x', 'KP9XEK')).toBe(
      'https://example.org/app/output.html#code=KP9XEK',
    );
    expect(joinLink('http://127.0.0.1:8787/')).toBe('http://127.0.0.1:8787/output.html#join');
  });

  it('draws a QR code', async () => {
    const qr = await qrPath('https://example.org/output.html#code=KP9XEK');
    expect(qr.size).toBeGreaterThanOrEqual(21);
    // The top-left finder pattern's corner is always dark.
    expect(qr.path.startsWith('M0 0h1v1h-1z')).toBe(true);
  });
});
