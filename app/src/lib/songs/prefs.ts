// Recent and favourite songs, kept on this device (IndexedDB `meta` store).
// Both are included in the full backup later (docs/DATA_SHAPES.md section 9).
import { get, put } from '../db/db';

const RECENT_KEY = 'songs.recent';
const FAVORITES_KEY = 'songs.favorites';
export const MAX_RECENT = 10;

/** Pure: put `id` first, drop older copies, keep at most `max`. */
export function pushRecent(recent: string[], id: string, max = MAX_RECENT): string[] {
  return [id, ...recent.filter((r) => r !== id)].slice(0, max);
}

/** Pure: add or remove `id`. */
export function toggleFavorite(favorites: string[], id: string): string[] {
  return favorites.includes(id) ? favorites.filter((f) => f !== id) : [...favorites, id];
}

export async function loadRecent(): Promise<string[]> {
  return (await get<string[]>('meta', RECENT_KEY)) ?? [];
}

export async function loadFavorites(): Promise<string[]> {
  return (await get<string[]>('meta', FAVORITES_KEY)) ?? [];
}

export function saveRecent(recent: string[]): Promise<void> {
  return put('meta', recent, RECENT_KEY);
}

export function saveFavorites(favorites: string[]): Promise<void> {
  return put('meta', favorites, FAVORITES_KEY);
}
