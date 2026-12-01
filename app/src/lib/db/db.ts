// The one IndexedDB wrapper for the app (CLAUDE.md: "IndexedDB through one
// small wrapper module"). Every read and write in the app goes through here.
//
// Stores:
//   meta   key → value. Small records: library version, search index,
//          recent and favourite song ids.
//   songs  Song objects by `id` (the downloaded public library).
//   lists  Service lists by `id` (since version 2).
//   bible  Bible book files by "<translation>/<BOOK>" (since version 3).
//   deviceSongs  Songs made on this device only, by `id` (d_...), since
//          version 4. They never leave the device except in an export
//          (CLAUDE.md hard rule 4).
//   media  Video backgrounds chosen on this laptop, by `id` (v_...), since
//          version 5 (task 2d-01). Never backed up or sent anywhere.
// Later tasks add stores by raising DB_VERSION and extending `upgrade`.
// Each step only adds; a browser on any older version upgrades in order.

const DB_NAME = 'webpresent';
const DB_VERSION = 5;

export type StoreName = 'meta' | 'songs' | 'lists' | 'bible' | 'deviceSongs' | 'media';

function upgrade(db: IDBDatabase, oldVersion: number) {
  if (oldVersion < 1) {
    db.createObjectStore('meta');
    db.createObjectStore('songs', { keyPath: 'id' });
  }
  if (oldVersion < 2) {
    db.createObjectStore('lists', { keyPath: 'id' });
  }
  if (oldVersion < 3) {
    db.createObjectStore('bible');
  }
  if (oldVersion < 4) {
    db.createObjectStore('deviceSongs', { keyPath: 'id' });
  }
  if (oldVersion < 5) {
    db.createObjectStore('media', { keyPath: 'id' });
  }
}

let opening: Promise<IDBDatabase> | null = null;

function openDb(): Promise<IDBDatabase> {
  opening ??= new Promise((resolve, reject) => {
    const request = indexedDB.open(DB_NAME, DB_VERSION);
    request.onupgradeneeded = (event) => upgrade(request.result, event.oldVersion);
    request.onsuccess = () => {
      const db = request.result;
      // A newer version of the app (another window, after an update) wants
      // to upgrade the database: step aside, or that window waits for ever.
      // The next read or write here opens it again.
      db.onversionchange = () => {
        db.close();
        opening = null;
      };
      resolve(db);
    };
    request.onerror = () => {
      opening = null;
      reject(request.error);
    };
    // Another window of an older version holds the database open. The open
    // carries on by itself once that window lets go (or is closed), so
    // only say so; failing here would leave this window without its data.
    request.onblocked = () => console.warn('IndexedDB upgrade waits for another open window of the app to close');
  });
  return opening;
}

/** Wrap one IDBRequest in a promise. */
function done<T>(request: IDBRequest<T>): Promise<T> {
  return new Promise((resolve, reject) => {
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
}

/** Resolve when a transaction commits; reject if it fails or aborts (for example, storage full). */
function committed(tx: IDBTransaction): Promise<void> {
  return new Promise((resolve, reject) => {
    tx.oncomplete = () => resolve();
    tx.onerror = () => reject(tx.error);
    tx.onabort = () => reject(tx.error ?? new Error('IndexedDB transaction aborted'));
  });
}

export async function get<T>(store: StoreName, key: IDBValidKey): Promise<T | undefined> {
  const db = await openDb();
  return (await done(db.transaction(store).objectStore(store).get(key))) as T | undefined;
}

export async function getAll<T>(store: StoreName): Promise<T[]> {
  const db = await openDb();
  return (await done(db.transaction(store).objectStore(store).getAll())) as T[];
}

export async function del(store: StoreName, key: IDBValidKey): Promise<void> {
  const db = await openDb();
  const tx = db.transaction(store, 'readwrite');
  tx.objectStore(store).delete(key);
  return committed(tx);
}

/** Put one value. Pass `key` only for stores without a keyPath (`meta`). */
export async function put(store: StoreName, value: unknown, key?: IDBValidKey): Promise<void> {
  const db = await openDb();
  const tx = db.transaction(store, 'readwrite');
  tx.objectStore(store).put(value, key);
  return committed(tx);
}

/**
 * Run several writes in one transaction: they all happen or none do.
 * `write` receives the open stores and must queue its requests synchronously.
 */
export async function writeTogether(
  stores: StoreName[],
  write: (open: Record<StoreName, IDBObjectStore>) => void,
): Promise<void> {
  const db = await openDb();
  const tx = db.transaction(stores, 'readwrite');
  const open = {} as Record<StoreName, IDBObjectStore>;
  for (const name of stores) open[name] = tx.objectStore(name);
  write(open);
  return committed(tx);
}

/** Tests only: forget the open connection so a fresh fake database can be used. */
export function resetDbForTests() {
  opening = null;
}
