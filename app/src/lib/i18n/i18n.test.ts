import { describe, expect, it } from 'vitest';
import { en } from './en';
import { ne } from './ne';
import { format, toDevanagariDigits } from './i18n.svelte';

describe('translation files', () => {
  it('have the same keys', () => {
    expect(Object.keys(ne).sort()).toEqual(Object.keys(en).sort());
  });

  it('have no empty strings', () => {
    for (const value of [...Object.values(en), ...Object.values(ne)]) {
      expect(value.trim()).not.toBe('');
    }
  });
});

describe('format', () => {
  it('fills placeholders', () => {
    expect(format('नमस्ते, {name}', { name: 'राम' })).toBe('नमस्ते, राम');
  });

  it('leaves unknown placeholders alone', () => {
    expect(format('{a} {b}', { a: 1 })).toBe('1 {b}');
  });

  it('returns the template when there are no params', () => {
    expect(format('{a}')).toBe('{a}');
  });
});

describe('toDevanagariDigits', () => {
  it('converts every Latin digit', () => {
    expect(toDevanagariDigits('पद 1234567890')).toBe('पद १२३४५६७८९०');
  });
});
