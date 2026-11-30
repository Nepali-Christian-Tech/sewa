import { describe, expect, it } from 'vitest';
import { missingFeatures, type FeatureHost } from './support';

const modern: FeatureHost = {
  BroadcastChannel: class {},
  indexedDB: {},
  WebAssembly: {},
  CSS: { supports: () => true },
};

describe('missingFeatures', () => {
  it('accepts a modern browser', () => {
    expect(missingFeatures(modern)).toEqual([]);
  });

  it('lists everything an old browser lacks', () => {
    expect(missingFeatures({})).toEqual(['broadcastChannel', 'indexedDb', 'webAssembly', 'containerQueries']);
    expect(missingFeatures({ ...modern, CSS: { supports: () => false } })).toEqual(['containerQueries']);
  });
});
