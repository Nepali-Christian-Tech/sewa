import { describe, expect, it } from 'vitest';
import { preflight, type PreflightFacts } from './preflight';

const good: PreflightFacts = {
  outputOpen: true,
  songsOnDevice: 25,
  itemCount: 4,
  missingItems: [],
  fontsLoaded: true,
  storage: { usage: 10, quota: 100 },
  saveFailed: false,
};

const failing = (facts: PreflightFacts) =>
  preflight(facts)
    .filter((c) => !c.ok)
    .map((c) => c.id);

describe('preflight', () => {
  it('passes when everything is ready', () => {
    expect(failing(good)).toEqual([]);
    expect(preflight(good).find((c) => c.id === 'storage')?.percentUsed).toBe(10);
  });

  it('reports each problem on its own', () => {
    expect(failing({ ...good, outputOpen: false })).toEqual(['output']);
    expect(failing({ ...good, songsOnDevice: 0 })).toEqual(['library']);
    expect(failing({ ...good, fontsLoaded: false })).toEqual(['fonts']);
    expect(failing({ ...good, saveFailed: true })).toEqual(['storage']);
    expect(failing({ ...good, storage: { usage: 95, quota: 100 } })).toEqual(['storage']);
  });

  it('names the items that cannot be shown', () => {
    const items = preflight({ ...good, missingItems: ['Song A', 'यूहन्ना ३:१६'] }).find((c) => c.id === 'items');
    expect(items).toMatchObject({ ok: false, missing: ['Song A', 'यूहन्ना ३:१६'], count: 4 });
  });

  it('accepts a browser that cannot report storage', () => {
    const storage = preflight({ ...good, storage: null }).find((c) => c.id === 'storage');
    expect(storage).toEqual({ id: 'storage', ok: true });
  });
});
