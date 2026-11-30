// Service lists in IndexedDB. Saved on every change.
import { del, get, getAll, put } from '../db/db';
import type { ServiceList } from './types';

const CURRENT_KEY = 'lists.currentId';

export function loadLists(): Promise<ServiceList[]> {
  return getAll<ServiceList>('lists');
}

export function saveList(list: ServiceList): Promise<void> {
  return put('lists', list);
}

export function deleteList(id: string): Promise<void> {
  return del('lists', id);
}

export async function loadCurrentId(): Promise<string | null> {
  return (await get<string>('meta', CURRENT_KEY)) ?? null;
}

export function saveCurrentId(id: string): Promise<void> {
  return put('meta', id, CURRENT_KEY);
}
