// Bible files: the manifest and one file per book, fetched the first time
// they are needed and kept on this device (IndexedDB) and in memory.
//
// Showing a passage must not wait for the network (CLAUDE.md hard rule 1).
// So the page loads a book as soon as a passage is added to the list or
// opened, and the tiles appear only once the book is here; clicking a tile
// then never fetches. Task 1a-12 also stores every book for offline use.
import { get, put, writeTogether } from '../db/db';
import type { FetchLike } from '../songs/library';
import type { BibleManifest, BookFile, TranslationInfo } from './types';
import { WordIndex, type WordIndexFile } from './words';

/**
 * The translation the app uses: the Biblica Open Nepali Contemporary
 * Version (CC BY-SA 4.0, data/bible/npioncb). The invented "sample"
 * translations are for development only and are not shipped.
 */
export const DEFAULT_TRANSLATION = 'npioncb';

const manifestKey = (translation: string) => `bible.manifest.${translation}`;
const INDEX_KEY = 'bible.index';
const bookKey = (translation: string, book: string) => `${translation}/${book}`;
/** The word index kept on this device (task 2b-05), in the `bible` store beside the books. */
const wordsKey = (translation: string) => `${translation}/words`;

/** A whole translation, as a transfer file carries it (task 2b-05). */
export interface StoredTranslation {
  manifest: BibleManifest;
  books: BookFile[];
  /** The keyword index (task 2a-02), when there is one. */
  words: WordIndexFile | null;
}

/**
 * Keeps translations and the list of translations on this device, from a
 * transfer file, so a church with no internet has them (task 2b-05).
 */
export async function storeTranslations(index: TranslationInfo[], translations: StoredTranslation[]): Promise<void> {
  await writeTogether(['meta', 'bible'], (stores) => {
    stores.meta.put(index, INDEX_KEY);
    for (const { manifest, books, words } of translations) {
      stores.meta.put(manifest, manifestKey(manifest.id));
      for (const book of books) stores.bible.put(book, bookKey(manifest.id, book.book));
      if (words) stores.bible.put(words, wordsKey(manifest.id));
    }
  });
}

export class BibleLibrary {
  readonly #baseUrl: string;
  readonly #fetcher: FetchLike;
  /** Books in memory, or the promise of one being loaded (so two callers share one fetch). */
  readonly #books = new Map<string, Promise<BookFile>>();
  /** Word indexes in memory, by translation (task 2a-02). */
  readonly #words = new Map<string, Promise<WordIndex>>();

  constructor(baseUrl: string, fetcher: FetchLike = (url, init) => fetch(url, init)) {
    this.#baseUrl = baseUrl;
    this.#fetcher = fetcher;
  }

  /**
   * The manifest from this device at once if there is one, else from the
   * server. `onUpdate` is called if the server's copy differs, so a
   * corrected manifest is picked up without blocking the start.
   */
  async manifest(translation: string, onUpdate?: (manifest: BibleManifest) => void): Promise<BibleManifest> {
    const local = await get<BibleManifest>('meta', manifestKey(translation)).catch(() => undefined);
    const remote = this.#fetchJson<BibleManifest>(`bible/${translation}/manifest.json`).then(async (fetched) => {
      if (!isManifest(fetched)) throw new Error(`bible/${translation}/manifest.json has an unexpected shape`);
      await put('meta', fetched, manifestKey(translation));
      return fetched;
    });
    if (!local) return remote;
    remote
      .then((fetched) => {
        if (JSON.stringify(fetched) !== JSON.stringify(local)) onUpdate?.(fetched);
      })
      .catch((error: unknown) => console.warn('Bible manifest check failed; using the copy on this device', error));
    return local;
  }

  /**
   * The translations there are (task 2a-01), like `manifest`: this
   * device's copy at once if there is one, the server's on `onUpdate`.
   * Empty when neither is reachable, so the choice simply is not offered.
   */
  async translations(onUpdate?: (list: TranslationInfo[]) => void): Promise<TranslationInfo[]> {
    const local = await get<TranslationInfo[]>('meta', INDEX_KEY).catch(() => undefined);
    const remote = this.#fetchJson<TranslationInfo[]>('bible/index.json').then(async (fetched) => {
      if (!isIndex(fetched)) throw new Error('bible/index.json has an unexpected shape');
      await put('meta', fetched, INDEX_KEY);
      return fetched;
    });
    if (!local) return remote.catch(() => []);
    remote
      .then((fetched) => {
        if (JSON.stringify(fetched) !== JSON.stringify(local)) onUpdate?.(fetched);
      })
      .catch((error: unknown) => console.warn('Bible index check failed; using the copy on this device', error));
    return local;
  }

  /** One book: memory, then this device, then the server. */
  book(translation: string, book: string): Promise<BookFile> {
    const key = bookKey(translation, book);
    let loading = this.#books.get(key);
    if (!loading) {
      loading = this.#loadBook(translation, book);
      // A failed load is forgotten, so the next attempt tries again.
      loading.catch(() => this.#books.delete(key));
      this.#books.set(key, loading);
    }
    return loading;
  }

  /**
   * A translation's word index for keyword search (task 2a-02), fetched
   * the first time a word search runs and kept in memory. It is not kept
   * in IndexedDB: the offline download (service worker) already holds it.
   */
  words(translation: string): Promise<WordIndex> {
    let loading = this.#words.get(translation);
    if (!loading) {
      loading = this.wordsFile(translation).then((file) => new WordIndex(file));
      // A failed load is forgotten, so the next search tries again.
      loading.catch(() => this.#words.delete(translation));
      this.#words.set(translation, loading);
    }
    return loading;
  }

  /**
   * The word index file itself: from this device when a transfer file put
   * it there (task 2b-05), else from the server (or the offline cache).
   */
  async wordsFile(translation: string): Promise<WordIndexFile> {
    const stored = await get<WordIndexFile>('bible', wordsKey(translation)).catch(() => undefined);
    if (stored && isWordIndex(stored)) return stored;
    const file = await this.#fetchJson<WordIndexFile>(`bible/${translation}/words.json`);
    if (!isWordIndex(file)) throw new Error(`bible/${translation}/words.json has an unexpected shape`);
    return file;
  }

  async #loadBook(translation: string, book: string): Promise<BookFile> {
    const key = bookKey(translation, book);
    const stored = await get<BookFile>('bible', key).catch(() => undefined);
    if (stored) return stored;
    const fetched = await this.#fetchJson<BookFile>(`bible/${translation}/${book}.json`);
    if (!isBookFile(fetched) || fetched.book !== book) {
      throw new Error(`bible/${translation}/${book}.json has an unexpected shape`);
    }
    // Saving is best effort: the book still works from memory if storage is full.
    await put('bible', fetched, key).catch((error: unknown) => console.warn('Could not keep Bible book', error));
    return fetched;
  }

  async #fetchJson<T>(path: string): Promise<T> {
    const response = await this.#fetcher(`${this.#baseUrl}${path}`);
    if (!response.ok) throw new Error(`${path}: HTTP ${response.status}`);
    return (await response.json()) as T;
  }
}

function isManifest(value: unknown): value is BibleManifest {
  const v = value as Partial<BibleManifest> | null;
  return typeof v === 'object' && v !== null && typeof v.id === 'string' && Array.isArray(v.books);
}

function isWordIndex(value: unknown): value is WordIndexFile {
  const v = value as Partial<WordIndexFile> | null;
  return (
    typeof v === 'object' &&
    v !== null &&
    Array.isArray(v.books) &&
    Array.isArray(v.verses) &&
    typeof v.words === 'object' &&
    v.words !== null
  );
}

function isIndex(value: unknown): value is TranslationInfo[] {
  return (
    Array.isArray(value) &&
    value.every((t: Partial<TranslationInfo> | null) => typeof t?.id === 'string' && typeof t.name === 'string')
  );
}

function isBookFile(value: unknown): value is BookFile {
  const v = value as Partial<BookFile> | null;
  return (
    typeof v === 'object' &&
    v !== null &&
    typeof v.book === 'string' &&
    Array.isArray(v.chapters) &&
    v.chapters.every((c) => Array.isArray(c))
  );
}
