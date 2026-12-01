// Pure service-list operations. Each returns a new list and never changes
// its input, which makes undo simple: keep the old object.
import { newId } from '../live/id';
import type { Reference } from '../bible/types';
import { DEFAULT_SETTINGS, type BibleItem, type ListItem, type ListSettings, type ServiceList, type SongItem } from './types';

const nowIso = () => new Date().toISOString();

/** Today's date in local time as YYYY-MM-DD (not UTC, which can be a day off in Nepal). */
export function localDate(date = new Date()): string {
  const y = date.getFullYear();
  const m = String(date.getMonth() + 1).padStart(2, '0');
  const d = String(date.getDate()).padStart(2, '0');
  return `${y}-${m}-${d}`;
}

export function newListId(): string {
  return `l_${newId(12)}`;
}

export function newItemId(): string {
  return `i_${newId(8)}`;
}

export function createList(title: string, date: string, id = newListId(), now = nowIso()): ServiceList {
  return { id, title, date, items: [], settings: { ...DEFAULT_SETTINGS }, updatedAt: now };
}

export function addSong(
  list: ServiceList,
  songId: string,
  itemId = newItemId(),
  now = nowIso(),
  library: SongItem['library'] = songId.startsWith('d_') ? 'device' : 'public',
): ServiceList {
  const item: SongItem = { id: itemId, type: 'song', songId, library, order: null };
  return { ...list, items: [...list.items, item], updatedAt: now };
}

export function addBible(list: ServiceList, ref: Reference, itemId = newItemId(), now = nowIso()): ServiceList {
  const item: BibleItem = { id: itemId, type: 'bible', ref: { ...ref } };
  return { ...list, items: [...list.items, item], updatedAt: now };
}

export function removeItem(list: ServiceList, itemId: string, now = nowIso()): ServiceList {
  return { ...list, items: list.items.filter((i) => i.id !== itemId), updatedAt: now };
}

/** Move the item at `from` to position `to`. Out-of-range moves change nothing. */
export function moveItem(list: ServiceList, from: number, to: number, now = nowIso()): ServiceList {
  const n = list.items.length;
  if (from < 0 || from >= n || to < 0 || to >= n || from === to) return list;
  const items = [...list.items];
  const [moved] = items.splice(from, 1);
  if (moved) items.splice(to, 0, moved);
  return { ...list, items, updatedAt: now };
}

/**
 * Moves a song's chords for this service (task 2c-01), kept between -11
 * and 11 semitones. Zero removes it, so the item stays as it was.
 */
export function setTranspose(list: ServiceList, itemId: string, steps: number, now = nowIso()): ServiceList {
  const clamped = Math.max(-11, Math.min(11, Math.round(steps)));
  const items = list.items.map((item) => {
    if (item.id !== itemId || item.type !== 'song') return item;
    const { transpose: _old, ...rest } = item;
    return clamped === 0 ? rest : { ...rest, transpose: clamped };
  });
  return { ...list, items, updatedAt: now };
}

export function renameList(list: ServiceList, title: string, now = nowIso()): ServiceList {
  return { ...list, title, updatedAt: now };
}

export function updateSettings(list: ServiceList, change: Partial<ListSettings>, now = nowIso()): ServiceList {
  return { ...list, settings: { ...list.settings, ...change }, updatedAt: now };
}

/**
 * "Copy a previous service": same songs and settings, a new id, new item
 * ids, and a new date.
 */
export function copyList(list: ServiceList, date: string, id = newListId(), now = nowIso()): ServiceList {
  return {
    ...list,
    id,
    date,
    items: list.items.map((item) => ({ ...item, id: newItemId() })),
    settings: { ...list.settings },
    updatedAt: now,
  };
}

/** The item after `itemId`, or null at the end (or if `itemId` is not in the list). */
export function itemAfter(list: ServiceList, itemId: string): ListItem | null {
  const index = list.items.findIndex((i) => i.id === itemId);
  if (index === -1) return null;
  return list.items[index + 1] ?? null;
}

/** Newest service first, then most recently edited. */
export function sortLists(lists: ServiceList[]): ServiceList[] {
  return [...lists].sort((a, b) => b.date.localeCompare(a.date) || b.updatedAt.localeCompare(a.updatedAt));
}
