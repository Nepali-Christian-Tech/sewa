import { describe, expect, it } from 'vitest';
import { isTuneUrl, tuneHost } from './tune';

describe('tune links', () => {
  it('accepts http and https addresses, as the server does', () => {
    expect(isTuneUrl('https://example.org/tune/12')).toBe(true);
    expect(isTuneUrl('  http://example.org  ')).toBe(true);
  });

  it('refuses anything else', () => {
    for (const bad of ['', 'example.org', 'javascript:alert(1)', 'ftp://example.org', 'HTTPS://example.org', 'https://', 'mailto:a@example.org']) {
      expect(isTuneUrl(bad), bad).toBe(false);
    }
  });

  it('names the site', () => {
    expect(tuneHost('https://www.example.org/watch?v=1')).toBe('example.org');
    expect(tuneHost('http://music.example.net')).toBe('music.example.net');
    expect(tuneHost('not a link')).toBe('');
  });
});
