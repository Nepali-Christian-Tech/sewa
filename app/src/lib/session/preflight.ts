// Pre-service check (docs/DESIGN.md section 4): output open, library
// cached, every list item loads, fonts loaded, storage healthy.
// Pure: the dialog gathers the facts, this decides what passes.

export type CheckId = 'output' | 'library' | 'items' | 'fonts' | 'storage';

export interface CheckResult {
  id: CheckId;
  ok: boolean;
  /** Titles of list items that cannot be shown (the `items` check only). */
  missing?: string[];
  /** Share of storage used, 0 to 100, when the browser reports it. */
  percentUsed?: number;
  /** Count shown in the message: songs on the device, or items in the list. */
  count?: number;
}

export interface PreflightFacts {
  outputOpen: boolean;
  songsOnDevice: number;
  itemCount: number;
  /** Titles of items whose song or Bible book is not on this device. */
  missingItems: string[];
  fontsLoaded: boolean;
  /** From navigator.storage.estimate(), or null when the browser has none. */
  storage: { usage: number; quota: number } | null;
  /** The last save failed (see ListsController.saveProblem). */
  saveFailed: boolean;
}

/** Storage counts as nearly full from this share used. */
export const STORAGE_WARN_AT = 0.9;

export function preflight(facts: PreflightFacts): CheckResult[] {
  const share = facts.storage && facts.storage.quota > 0 ? facts.storage.usage / facts.storage.quota : null;
  return [
    { id: 'output', ok: facts.outputOpen },
    { id: 'library', ok: facts.songsOnDevice > 0, count: facts.songsOnDevice },
    { id: 'items', ok: facts.missingItems.length === 0, missing: facts.missingItems, count: facts.itemCount },
    { id: 'fonts', ok: facts.fontsLoaded },
    {
      id: 'storage',
      ok: !facts.saveFailed && (share === null || share < STORAGE_WARN_AT),
      ...(share === null ? {} : { percentUsed: Math.round(share * 100) }),
    },
  ];
}
