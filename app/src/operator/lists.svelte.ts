// The operator's service lists: which list is current, every change saved
// to IndexedDB at once, and an undo history for list edits.
import {
  addBible,
  addSong,
  copyList,
  createList,
  localDate,
  moveItem,
  removeItem,
  renameList,
  setTranspose,
  sortLists,
  updateSettings,
} from '../lib/lists/ops';
import { deleteList, loadCurrentId, loadLists, saveCurrentId, saveList } from '../lib/lists/store';
import type { Reference } from '../lib/bible/types';
import type { ListSettings, ServiceList } from '../lib/lists/types';

/** How many list edits Ctrl+Z can step back through. */
const UNDO_LIMIT = 30;

export interface Toast {
  /** Changes on every toast, so the same message twice restarts the timer. */
  id: number;
  message: string;
  canUndo: boolean;
}

export class ListsController {
  // $state.raw: lists are replaced, never edited in place (see ops.ts).
  lists = $state.raw<ServiceList[]>([]);
  currentId = $state<string | null>(null);
  current = $derived(this.lists.find((l) => l.id === this.currentId) ?? null);
  sorted = $derived(sortLists(this.lists));
  toast = $state.raw<Toast | null>(null);
  canUndo = $state(false);
  /**
   * The last save failed: 'full' when the device is out of space, else
   * 'failed'. Cleared by the next save that works. Shown in the footer,
   * because changes made meanwhile would be lost on reload.
   */
  saveProblem = $state<'full' | 'failed' | null>(null);

  /** Earlier versions of edited lists, newest last. */
  #undo: ServiceList[] = [];
  #toastId = 0;

  /**
   * Load saved lists. Creates a first list if there are none, and returns
   * true in that case: it is the first visit on this device.
   */
  async load(defaultTitle: string): Promise<boolean> {
    const [lists, currentId] = await Promise.all([loadLists(), loadCurrentId()]);
    if (lists.length === 0) {
      const first = createList(defaultTitle, localDate());
      this.lists = [first];
      this.select(first.id);
      void this.#persist(first);
      return true;
    }
    this.lists = lists;
    const current = lists.find((l) => l.id === currentId) ?? sortLists(lists)[0];
    if (current) this.select(current.id);
    return false;
  }

  /**
   * First run: fill the current, still empty list with a sample service,
   * so a new operator has something to present at once. Not undoable (it
   * is not the operator's own edit), and does nothing to a list that
   * already has items.
   */
  seedSample(title: string, songIds: string[], refs: Reference[]) {
    this.#edit((list) => {
      if (list.items.length > 0) return list;
      let next = renameList(list, title);
      for (const id of songIds) next = addSong(next, id);
      for (const ref of refs) next = addBible(next, ref);
      return next;
    }, false);
  }

  select(id: string) {
    this.currentId = id;
    void saveCurrentId(id).catch(logSaveError);
  }

  addSong(songId: string) {
    this.#edit((list) => addSong(list, songId));
  }

  /** Several songs at once (from the device song list, task 1d-06): one undo step. */
  addSongs(songIds: string[]) {
    if (songIds.length === 0) return;
    this.#edit((list) => songIds.reduce((next, id) => addSong(next, id), list));
  }

  addBible(ref: Reference) {
    this.#edit((list) => addBible(list, ref));
  }

  /** Remove an item; a toast with `toastMessage` offers Undo. */
  removeItem(itemId: string, toastMessage: string) {
    this.#edit((list) => removeItem(list, itemId));
    this.#showToast(toastMessage, true);
  }

  move(from: number, to: number) {
    this.#edit((list) => moveItem(list, from, to));
  }

  rename(title: string) {
    const trimmed = title.trim();
    if (trimmed && trimmed !== this.current?.title) this.#edit((list) => renameList(list, trimmed));
  }

  /** A song's chords moved for this service (task 2c-01); saved, not undoable, like a setting. */
  setTranspose(itemId: string, steps: number) {
    this.#edit((list) => setTranspose(list, itemId, steps), false);
  }

  /** Settings changes (lines per slide, ...) are saved but not undoable. */
  setSettings(change: Partial<ListSettings>) {
    this.#edit((list) => updateSettings(list, change), false);
  }

  /** A list received by link (task 1c-01), added and made current. */
  addReceived(list: ServiceList) {
    this.#addList(list);
  }

  /** New empty list for today, made current. */
  create(title: string) {
    this.#addList(createList(title, localDate()));
  }

  /**
   * Copy the current list as a new service dated today. If the original is
   * also dated today, the copy is titled `sameDayTitle` so the two can be
   * told apart in the list picker.
   */
  copyCurrent(sameDayTitle: (title: string) => string) {
    const original = this.current;
    if (!original) return;
    const today = localDate();
    const copy = copyList(original, today);
    this.#addList(original.date === today ? { ...copy, title: sameDayTitle(original.title) } : copy);
  }

  /** Delete a list (the caller has already asked for confirmation). */
  async remove(id: string, defaultTitle: string) {
    this.lists = this.lists.filter((l) => l.id !== id);
    // Undo entries for a deleted list must not bring it back silently.
    this.#undo = this.#undo.filter((l) => l.id !== id);
    this.canUndo = this.#undo.length > 0;
    await deleteList(id).catch(logSaveError);
    if (this.currentId === id) {
      const next = sortLists(this.lists)[0];
      if (next) this.select(next.id);
      else this.create(defaultTitle);
    }
  }

  /** Undo the last list edit (Ctrl+Z or the toast's Undo button). */
  undo() {
    const previous = this.#undo.pop();
    this.canUndo = this.#undo.length > 0;
    this.toast = null;
    if (!previous) return;
    this.#replace(previous);
    if (this.currentId !== previous.id) this.select(previous.id);
  }

  dismissToast() {
    this.toast = null;
  }

  #addList(list: ServiceList) {
    this.lists = [...this.lists, list];
    this.select(list.id);
    void this.#persist(list);
  }

  /** Apply a change to the current list, remember the old version, save. */
  #edit(change: (list: ServiceList) => ServiceList, undoable = true) {
    const before = this.current;
    if (!before) return;
    const after = change(before);
    if (after === before) return;
    if (undoable) {
      this.#undo.push(before);
      if (this.#undo.length > UNDO_LIMIT) this.#undo.shift();
      this.canUndo = true;
    }
    this.#replace(after);
  }

  #replace(list: ServiceList) {
    this.lists = this.lists.map((l) => (l.id === list.id ? list : l));
    void this.#persist(list);
  }

  #persist(list: ServiceList): Promise<void> {
    return saveList(list).then(
      () => {
        this.saveProblem = null;
      },
      (error: unknown) => {
        logSaveError(error);
        this.saveProblem = isQuotaError(error) ? 'full' : 'failed';
      },
    );
  }

  #showToast(message: string, canUndo: boolean) {
    this.#toastId += 1;
    this.toast = { id: this.#toastId, message, canUndo };
  }
}

function logSaveError(error: unknown) {
  console.error('Could not save to this device', error);
}

/** Browsers report a full disk as a DOMException named QuotaExceededError. */
export function isQuotaError(error: unknown): boolean {
  return typeof error === 'object' && error !== null && (error as { name?: unknown }).name === 'QuotaExceededError';
}
