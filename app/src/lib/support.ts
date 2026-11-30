// Browser check before the app starts. These features are not optional:
// without them the output window cannot be driven, nothing can be saved,
// or slides cannot be built. Pure, so it can be tested with a fake window.

export type Feature = 'broadcastChannel' | 'indexedDb' | 'webAssembly' | 'containerQueries';

export interface FeatureHost {
  BroadcastChannel?: unknown;
  indexedDB?: unknown;
  WebAssembly?: unknown;
  CSS?: { supports?: (condition: string) => boolean };
}

/** The features this browser lacks; empty when it can run the app. */
export function missingFeatures(host: FeatureHost): Feature[] {
  const missing: Feature[] = [];
  if (typeof host.BroadcastChannel !== 'function') missing.push('broadcastChannel');
  if (!host.indexedDB) missing.push('indexedDb');
  if (typeof host.WebAssembly !== 'object' || host.WebAssembly === null) missing.push('webAssembly');
  if (!host.CSS?.supports?.('container-type: size')) missing.push('containerQueries');
  return missing;
}
