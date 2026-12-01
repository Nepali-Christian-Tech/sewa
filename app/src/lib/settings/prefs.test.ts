import { describe, expect, it } from 'vitest';
import { DEFAULT_PREFS, loadPrefs, savePrefs, type SmallStorage } from './prefs';

function memory(): SmallStorage & { data: Record<string, string> } {
  const data: Record<string, string> = {};
  return { data, getItem: (k) => data[k] ?? null, setItem: (k, v) => void (data[k] = v) };
}

describe('interface prefs', () => {
  it('starts with the defaults', () => {
    expect(loadPrefs(memory())).toEqual(DEFAULT_PREFS);
    expect(loadPrefs(null)).toEqual(DEFAULT_PREFS);
  });

  it('saves and loads', () => {
    const store = memory();
    const prefs = {
      theme: 'light',
      focus: true,
      liveCollapsed: true,
      locale: 'en',
      tipsDismissed: true,
      secondTranslation: 'sample-en',
    } as const;
    savePrefs(prefs, store);
    expect(loadPrefs(store)).toEqual(prefs);
  });

  it('ignores broken or unknown values', () => {
    const store = memory();
    store.data['webpresent.ui'] = '{not json';
    expect(loadPrefs(store)).toEqual(DEFAULT_PREFS);
    store.data['webpresent.ui'] = JSON.stringify({ theme: 'pink', focus: 'yes', locale: 'fr', secondTranslation: 7 });
    expect(loadPrefs(store)).toEqual(DEFAULT_PREFS);
  });

  it('never throws when storage refuses', () => {
    const refusing: SmallStorage = {
      getItem: () => {
        throw new Error('blocked');
      },
      setItem: () => {
        throw new Error('full');
      },
    };
    expect(loadPrefs(refusing)).toEqual(DEFAULT_PREFS);
    expect(() => savePrefs(DEFAULT_PREFS, refusing)).not.toThrow();
  });
});
