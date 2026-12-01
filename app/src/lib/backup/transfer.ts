// Library transfer by USB (task 2b-05): one file with the full backup,
// the public song library, and every Bible translation, for a church
// without internet. A device that has opened the app once (so the app
// itself is in its offline cache) loads the file and has everything up
// to date, with no network at all.
//
// The file is the JSON below, gzip-compressed by the browser's own
// CompressionStream (a few megabytes with a whole Bible). Loading it
// merges the backup as a restore does; the library is replaced only by a
// newer one; the Bible translations are stored on the device.
import { getAll } from '../db/db';
import { BibleLibrary, storeTranslations, type StoredTranslation } from '../bible/library';
import type { TranslationInfo } from '../bible/types';
import { loadLocal, storeLibrary } from '../songs/library';
import type { SearchRow, Song } from '../songs/types';
import { applyRestore, buildBackup, planRestoreHere, readBackup, type Backup, type RestorePlan } from './backup';

export const TRANSFER_FORMAT = 'webpresent-transfer';
export const TRANSFER_VERSION = 1;

export interface Transfer {
  format: typeof TRANSFER_FORMAT;
  formatVersion: number;
  exportedAt: string;
  backup: Backup;
  /** The public song library, or null if this device has none yet. */
  library: { version: number; rows: SearchRow[]; songs: Song[] } | null;
  bible: { index: TranslationInfo[]; translations: StoredTranslation[] };
}

/**
 * Everything for a transfer, from this device: the backup, the library in
 * IndexedDB, and every translation in the list (its books from this
 * device, or from the offline cache or server, which also keeps them here).
 */
export async function buildTransfer(bible: BibleLibrary, now = new Date().toISOString()): Promise<Transfer> {
  const [backup, local, songs, index] = await Promise.all([
    buildBackup(now),
    loadLocal(),
    getAll<Song>('songs'),
    bible.translations(),
  ]);
  const translations: StoredTranslation[] = [];
  for (const info of index) {
    const manifest = await bible.manifest(info.id);
    const books = await Promise.all(manifest.books.map((b) => bible.book(info.id, b.id)));
    const words = await bible.wordsFile(info.id).catch(() => null);
    translations.push({ manifest, books, words });
  }
  return {
    format: TRANSFER_FORMAT,
    formatVersion: TRANSFER_VERSION,
    exportedAt: now,
    backup,
    library: local ? { version: local.version, rows: local.rows, songs } : null,
    bible: { index, translations },
  };
}

/** The transfer as a gzip file to download. */
export async function transferBlob(transfer: Transfer): Promise<{ blob: Blob; name: string }> {
  const json = new Blob([JSON.stringify(transfer)], { type: 'application/json' });
  const gzip = await new Response(json.stream().pipeThrough(new CompressionStream('gzip'))).blob();
  return { blob: new Blob([gzip], { type: 'application/gzip' }), name: `transfer-${transfer.exportedAt.slice(0, 10)}.json.gz` };
}

/** The text of a chosen file: unzipped when it is gzip (a transfer), as is otherwise (a backup). */
export async function fileText(bytes: Uint8Array): Promise<string> {
  if (bytes[0] === 0x1f && bytes[1] === 0x8b) {
    const stream = new Blob([bytes as BlobPart]).stream().pipeThrough(new DecompressionStream('gzip'));
    return new Response(stream).text();
  }
  return new TextDecoder().decode(bytes);
}

export type TransferProblem = 'notTransfer' | 'newerVersion';

const isObject = (value: unknown): value is Record<string, unknown> =>
  typeof value === 'object' && value !== null && !Array.isArray(value);

/** Is this parsed JSON a transfer file (as opposed to a plain backup)? */
export function isTransfer(data: unknown): boolean {
  return isObject(data) && data.format === TRANSFER_FORMAT;
}

/**
 * Reads a transfer file's JSON. Its backup goes through the backup's own
 * checks; the library and Bible are kept only when they have the right shape.
 */
export function readTransfer(data: unknown): { transfer: Transfer; skipped: number } | { problem: TransferProblem } {
  if (!isObject(data) || data.format !== TRANSFER_FORMAT) return { problem: 'notTransfer' };
  if (typeof data.formatVersion !== 'number' || data.formatVersion > TRANSFER_VERSION) return { problem: 'newerVersion' };
  const read = readBackup(JSON.stringify(data.backup ?? {}));
  if (!('backup' in read)) return { problem: 'notTransfer' };

  const lib = isObject(data.library) ? data.library : null;
  const library =
    lib && typeof lib.version === 'number' && Array.isArray(lib.rows) && Array.isArray(lib.songs)
      ? { version: lib.version, rows: lib.rows as SearchRow[], songs: lib.songs as Song[] }
      : null;

  const bible = isObject(data.bible) ? data.bible : {};
  const index = (Array.isArray(bible.index) ? bible.index : []).filter(
    (t): t is TranslationInfo => isObject(t) && typeof t.id === 'string' && typeof t.name === 'string',
  );
  const translations = (Array.isArray(bible.translations) ? bible.translations : []).filter(
    (t): t is StoredTranslation =>
      isObject(t) && isObject(t.manifest) && typeof t.manifest.id === 'string' && Array.isArray(t.books),
  );
  return {
    transfer: {
      format: TRANSFER_FORMAT,
      formatVersion: TRANSFER_VERSION,
      exportedAt: typeof data.exportedAt === 'string' ? data.exportedAt : '',
      backup: read.backup,
      library,
      bible: { index, translations },
    },
    skipped: read.skipped,
  };
}

export interface TransferPlan {
  restore: RestorePlan;
  /** The file's library, and whether it replaces the one here (only a newer one does). */
  library: { version: number; count: number; replaces: boolean } | null;
  translations: { name: string; books: number }[];
}

/** Pure: whether the file's library replaces the one here. */
export function libraryReplaces(fileVersion: number, hereVersion: number | null): boolean {
  return hereVersion === null || fileVersion > hereVersion;
}

/** Reads what is here and plans the transfer. Nothing is written yet. */
export async function planTransferHere(transfer: Transfer): Promise<TransferPlan> {
  const [restore, local] = await Promise.all([planRestoreHere(transfer.backup), loadLocal()]);
  const lib = transfer.library;
  return {
    restore,
    library: lib ? { version: lib.version, count: lib.songs.length, replaces: libraryReplaces(lib.version, local?.version ?? null) } : null,
    translations: transfer.bible.translations.map((t) => ({ name: t.manifest.name, books: t.books.length })),
  };
}

/** Writes the plan: the backup's merge, a newer library, and the translations. */
export async function applyTransfer(plan: TransferPlan, transfer: Transfer): Promise<void> {
  await applyRestore(plan.restore);
  if (transfer.library && plan.library?.replaces) {
    await storeLibrary(transfer.library.version, transfer.library.rows, transfer.library.songs);
  }
  if (transfer.bible.translations.length > 0) {
    await storeTranslations(transfer.bible.index, transfer.bible.translations);
  }
}
