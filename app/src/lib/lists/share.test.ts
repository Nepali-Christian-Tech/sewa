import { describe, expect, it } from 'vitest';
import { DEFAULT_SETTINGS, type ServiceList } from './types';
import { fromShared, sharedIdFromHash, shareLink, toShared, whatsappLink } from './share';

// Invented sample text only (CLAUDE.md hard rule 10).
const list: ServiceList = {
  id: 'l_1',
  title: 'नमूना सेवा',
  date: '2026-12-06',
  items: [
    { id: 'i_1', type: 'song', songId: 's_namuna', library: 'public', order: null },
    { id: 'i_2', type: 'song', songId: 'd_mero-abc', library: 'device', order: ['v1', 'c1'] },
    { id: 'i_3', type: 'song', songId: 's_gone', library: 'public', order: null, title: 'Came with a title' },
    { id: 'i_4', type: 'bible', ref: { translation: 'sample', book: 'PSA', chapter: 23, verseStart: 1, verseEnd: 6 } },
  ],
  settings: { ...DEFAULT_SETTINGS, linesPerSlide: 4 },
  updatedAt: 'T',
};

const titles: Record<string, string> = { s_namuna: 'नमूना', 'd_mero-abc': 'मेरो गीत' };
const titleOf = (id: string, fallback?: string) => titles[id] ?? fallback ?? '?';

describe('sharing a list', () => {
  it('sends ids and titles only', () => {
    const shared = toShared(list, titleOf);
    expect(shared.items).toEqual([
      { type: 'song', songId: 's_namuna', library: 'public', title: 'नमूना', order: null },
      { type: 'song', songId: 'd_mero-abc', library: 'device', title: 'मेरो गीत', order: ['v1', 'c1'] },
      { type: 'song', songId: 's_gone', library: 'public', title: 'Came with a title', order: null },
      { type: 'bible', ref: list.items[3] && list.items[3].type === 'bible' ? list.items[3].ref : null },
    ]);
    expect(Object.keys(shared)).toEqual(['title', 'date', 'items', 'settings']);
    expect(shared.settings.linesPerSlide).toBe(4);
  });

  it('never shares a video background, a file on this laptop (task 2d-01)', () => {
    const withVideo = { ...list, settings: { ...list.settings, background: { type: 'video' as const, value: 'v_1' } } };
    expect(toShared(withVideo, titleOf).settings.background).toEqual(DEFAULT_SETTINGS.background);
    const withImage = { ...list, settings: { ...list.settings, background: { type: 'image' as const, value: 'backgrounds/dawn.svg' } } };
    expect(toShared(withImage, titleOf).settings.background).toEqual({ type: 'image', value: 'backgrounds/dawn.svg' });
  });

  it('turns a received list into a new local list', () => {
    const local = fromShared(toShared(list, titleOf), 'NOW');
    expect(local.id).not.toBe('l_1');
    expect(local.id).toMatch(/^l_/);
    expect(new Set(local.items.map((i) => i.id)).size).toBe(4);
    expect(local.items[1]).toMatchObject({ type: 'song', songId: 'd_mero-abc', library: 'device', title: 'मेरो गीत' });
    expect(local.updatedAt).toBe('NOW');
  });

  it('makes and reads links', () => {
    expect(shareLink('https://example.org/app/#old', 'abc234defg')).toBe('https://example.org/app/#list=abc234defg');
    expect(sharedIdFromHash('#list=abc234defg')).toBe('abc234defg');
    expect(sharedIdFromHash('#list=../x')).toBeNull();
    expect(sharedIdFromHash('')).toBeNull();
    expect(whatsappLink('नमूना https://x/#list=a')).toBe(
      `https://wa.me/?text=${encodeURIComponent('नमूना https://x/#list=a')}`,
    );
  });
});

describe('own background images (task 2d-02)', () => {
  it('are not shared with a list', () => {
    const withImage = { ...list, settings: { ...list.settings, background: { type: 'custom' as const, value: 'i_ab' } } };
    expect(toShared(withImage, titleOf).settings.background).toEqual(DEFAULT_SETTINGS.background);
  });
});
