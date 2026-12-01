import 'fake-indexeddb/auto';
import { IDBFactory } from 'fake-indexeddb';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { resetDbForTests } from '../db/db';
import type { FetchLike } from '../songs/library';
import { BibleLibrary } from './library';
import type { BibleManifest, BookFile, TranslationInfo } from './types';

beforeEach(() => {
  globalThis.indexedDB = new IDBFactory();
  resetDbForTests();
});

// Invented text only (CLAUDE.md hard rule 10).
const manifest: BibleManifest = {
  id: 't',
  name: 'Test',
  lang: 'ne',
  license: 'test',
  books: [{ id: 'JHN', name: 'यूहन्ना', nameEn: 'John', aliases: [], chapters: 1 }],
};
const john: BookFile = { book: 'JHN', chapters: [['one', 'two']] };

function server(files: Record<string, unknown>) {
  const state = { online: true, calls: [] as string[] };
  const fetcher: FetchLike = async (url) => {
    state.calls.push(url);
    if (!state.online) throw new TypeError('Failed to fetch');
    const body = files[url.replace('/base/', '')];
    return { ok: body !== undefined, status: body ? 200 : 404, json: async () => body };
  };
  return { state, fetcher };
}

describe('BibleLibrary', () => {
  it('fetches a book once, then serves it from memory', async () => {
    const { state, fetcher } = server({ 'bible/t/JHN.json': john });
    const library = new BibleLibrary('/base/', fetcher);
    const [a, b] = await Promise.all([library.book('t', 'JHN'), library.book('t', 'JHN')]);
    expect(a).toEqual(john);
    expect(b).toBe(a);
    expect(state.calls).toEqual(['/base/bible/t/JHN.json']);
  });

  it('keeps books on the device for the next visit, offline', async () => {
    const { state, fetcher } = server({ 'bible/t/JHN.json': john });
    await new BibleLibrary('/base/', fetcher).book('t', 'JHN');
    state.online = false;
    expect(await new BibleLibrary('/base/', fetcher).book('t', 'JHN')).toEqual(john);
  });

  it('rejects a missing or malformed book, and tries again later', async () => {
    const files: Record<string, unknown> = { 'bible/t/JHN.json': { book: 'JHN', chapters: 'nope' } };
    const { fetcher } = server(files);
    const library = new BibleLibrary('/base/', fetcher);
    await expect(library.book('t', 'JHN')).rejects.toThrow('unexpected shape');
    await expect(library.book('t', 'ROM')).rejects.toThrow('HTTP 404');
    files['bible/t/JHN.json'] = john;
    expect(await library.book('t', 'JHN')).toEqual(john);
  });

  it('loads the manifest from the server first, then from the device', async () => {
    const { state, fetcher } = server({ 'bible/t/manifest.json': manifest });
    expect(await new BibleLibrary('/base/', fetcher).manifest('t')).toEqual(manifest);
    state.online = false;
    expect(await new BibleLibrary('/base/', fetcher).manifest('t')).toEqual(manifest);
  });

  it('reports a changed manifest without waiting for it', async () => {
    const files: Record<string, unknown> = { 'bible/t/manifest.json': manifest };
    const { fetcher } = server(files);
    await new BibleLibrary('/base/', fetcher).manifest('t');

    const changed = { ...manifest, name: 'Corrected' };
    files['bible/t/manifest.json'] = changed;
    const onUpdate = vi.fn();
    expect(await new BibleLibrary('/base/', fetcher).manifest('t', onUpdate)).toEqual(manifest);
    await vi.waitFor(() => expect(onUpdate).toHaveBeenCalledWith(changed));
  });

  it('fails clearly with no manifest anywhere', async () => {
    const { state, fetcher } = server({});
    state.online = false;
    await expect(new BibleLibrary('/base/', fetcher).manifest('t')).rejects.toThrow('Failed to fetch');
  });

  it('lists the translations, and keeps the list for offline visits (task 2a-01)', async () => {
    const index: TranslationInfo[] = [
      { id: 't', name: 'Test', lang: 'ne' },
      { id: 't-en', name: 'Test (English)', lang: 'en' },
    ];
    const { state, fetcher } = server({ 'bible/index.json': index });
    expect(await new BibleLibrary('/base/', fetcher).translations()).toEqual(index);
    state.online = false;
    expect(await new BibleLibrary('/base/', fetcher).translations()).toEqual(index);
  });

  it('lists no translations when the index cannot be had, rather than failing', async () => {
    const { state, fetcher } = server({});
    state.online = false;
    expect(await new BibleLibrary('/base/', fetcher).translations()).toEqual([]);
  });

  it('loads a word index once, on first use (task 2a-02)', async () => {
    const words = { books: ['JHN'], verses: [[2]], words: { light: '1' } };
    const { state, fetcher } = server({ 'bible/t/words.json': words });
    const library = new BibleLibrary('/base/', fetcher);
    expect(state.calls).toEqual([]);
    const [a, b] = await Promise.all([library.words('t'), library.words('t')]);
    expect(b).toBe(a);
    expect(a.search(['light'], 5)).toEqual([1]);
    expect(state.calls).toEqual(['/base/bible/t/words.json']);
  });

  it('tries the word index again after a failed load', async () => {
    const { state, fetcher } = server({ 'bible/t/words.json': { books: [], verses: [], words: {} } });
    state.online = false;
    const library = new BibleLibrary('/base/', fetcher);
    await expect(library.words('t')).rejects.toThrow();
    state.online = true;
    await expect(library.words('t')).resolves.toBeDefined();
  });
});
