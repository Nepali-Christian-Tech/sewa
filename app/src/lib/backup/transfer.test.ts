import 'fake-indexeddb/auto';
import { IDBFactory } from 'fake-indexeddb';
import { beforeEach, describe, expect, it } from 'vitest';
import { BibleLibrary, storeTranslations } from '../bible/library';
import type { BibleManifest, BookFile, TranslationInfo } from '../bible/types';
import type { WordIndexFile } from '../bible/words';
import { getAll, resetDbForTests } from '../db/db';
import type { FetchLike } from '../songs/library';
import { loadLocal, storeLibrary } from '../songs/library';
import type { SearchRow, Song } from '../songs/types';
import {
  applyTransfer,
  buildTransfer,
  fileText,
  isTransfer,
  libraryReplaces,
  planTransferHere,
  readTransfer,
  transferBlob,
} from './transfer';

// Invented text only (CLAUDE.md hard rule 10).
function freshDevice() {
  globalThis.indexedDB = new IDBFactory();
  resetDbForTests();
}

/** No network at all: every fetch fails, as on a church laptop with no internet. */
const offline: FetchLike = async () => {
  throw new TypeError('Failed to fetch');
};

const song = (id: string, title: string): Song => ({
  id,
  title,
  titleRoman: null,
  lang: 'en',
  songbooks: [],
  authors: [],
  copyright: '',
  license: 'permission',
  tags: [],
  tuneUrl: null,
  key: null,
  lyrics: `Verse 1\n${title} line`,
  lyricsRoman: null,
  order: [],
  version: 1,
  updatedAt: '2026-11-01T00:00:00Z',
});
const row = (s: Song): SearchRow => ({ id: s.id, t: s.title, tr: s.title.toLowerCase(), f: '', fr: '', n: [], l: 'en' });

const index: TranslationInfo[] = [{ id: 't', name: 'Test', lang: 'en' }];
const manifest: BibleManifest = {
  id: 't',
  name: 'Test',
  lang: 'en',
  license: 'test',
  books: [{ id: 'JHN', name: 'John', nameEn: 'John', aliases: [], chapters: 1 }],
};
const john: BookFile = { book: 'JHN', chapters: [['In the sample light', 'Another sample line']] };
const words: WordIndexFile = { books: ['JHN'], verses: [[2]], words: { light: '0', sample: '0,1' } };

/** A device that is online and up to date: library version 5 and the Bible. */
async function sourceDevice() {
  freshDevice();
  const songs = [song('s_a', 'Sample A'), song('s_b', 'Sample B')];
  await storeLibrary(5, songs.map(row), songs);
  await storeTranslations(index, [{ manifest, books: [john], words }]);
}

beforeEach(freshDevice);

describe('library transfer by USB (task 2b-05)', () => {
  it('carries the library, the Bible, and the backup to a device with no internet', async () => {
    await sourceDevice();
    const transfer = await buildTransfer(new BibleLibrary('/base/', offline), '2026-12-02T10:00:00Z');
    expect(transfer.library?.version).toBe(5);
    expect(transfer.bible.translations[0]?.books).toHaveLength(1);

    // Through the file: gzip, then read back.
    const { blob, name } = await transferBlob(transfer);
    expect(name).toBe('transfer-2026-12-02.json.gz');
    const bytes = new Uint8Array(await blob.arrayBuffer());
    expect([bytes[0], bytes[1]]).toEqual([0x1f, 0x8b]);
    const data: unknown = JSON.parse(await fileText(bytes));
    expect(isTransfer(data)).toBe(true);
    const read = readTransfer(data);
    if (!('transfer' in read)) throw new Error('expected a transfer');

    // The church laptop: opened the app once long ago (library version 3), now offline.
    freshDevice();
    await storeLibrary(3, [row(song('s_old', 'Old'))], [song('s_old', 'Old')]);
    const plan = await planTransferHere(read.transfer);
    expect(plan.library).toEqual({ version: 5, count: 2, replaces: true });
    expect(plan.translations).toEqual([{ name: 'Test', books: 1 }]);
    await applyTransfer(plan, read.transfer);

    expect((await loadLocal())?.version).toBe(5);
    expect((await getAll<Song>('songs')).map((s) => s.id).sort()).toEqual(['s_a', 's_b']);
    // The Bible and its word search work with no network at all.
    const bible = new BibleLibrary('/base/', offline);
    expect((await bible.manifest('t')).name).toBe('Test');
    expect(await bible.book('t', 'JHN')).toEqual(john);
    expect((await bible.words('t')).search(['light'], 5)).toEqual([0]);
    expect(await bible.translations()).toEqual(index);
  });

  it('never replaces a newer library with an older one', async () => {
    expect(libraryReplaces(5, 3)).toBe(true);
    expect(libraryReplaces(5, null)).toBe(true);
    expect(libraryReplaces(5, 5)).toBe(false);
    expect(libraryReplaces(4, 9)).toBe(false);

    await sourceDevice();
    const read = readTransfer(JSON.parse(JSON.stringify(await buildTransfer(new BibleLibrary('/base/', offline)))));
    if (!('transfer' in read)) throw new Error('expected a transfer');
    freshDevice();
    await storeLibrary(9, [row(song('s_new', 'Newer'))], [song('s_new', 'Newer')]);
    const plan = await planTransferHere(read.transfer);
    expect(plan.library?.replaces).toBe(false);
    await applyTransfer(plan, read.transfer);
    expect((await loadLocal())?.version).toBe(9);
  });

  it('refuses what is not a transfer, and a newer format', () => {
    expect(readTransfer({ format: 'webpresent-backup', formatVersion: 1 })).toEqual({ problem: 'notTransfer' });
    expect(readTransfer('junk')).toEqual({ problem: 'notTransfer' });
    expect(readTransfer({ format: 'webpresent-transfer', formatVersion: 99 })).toEqual({ problem: 'newerVersion' });
    expect(isTransfer({ format: 'webpresent-backup' })).toBe(false);
  });

  it('reads a plain backup file as text, unchanged', async () => {
    const text = '{"format":"webpresent-backup"}';
    expect(await fileText(new TextEncoder().encode(text))).toBe(text);
  });
});
