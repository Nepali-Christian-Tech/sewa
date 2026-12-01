// The import readers through the real WASM build, and the zip reader.
// Invented sample text only (CLAUDE.md hard rule 10).
import { readFileSync } from 'node:fs';
import { beforeAll, describe, expect, it } from 'vitest';
import * as wasm from './pkg/formats_wasm';
import { createReader, decodeText, readImportFiles, type FormatReader } from './index';
import { readZip } from './zip';
import { crc32, fileName, makeZip as writeZip } from './zipWrite';

let reader: FormatReader;

beforeAll(() => {
  wasm.initSync({ module: readFileSync(new URL('./pkg/formats_wasm_bg.wasm', import.meta.url)) });
  reader = createReader(wasm);
});

const utf8 = (text: string) => new TextEncoder().encode(text);

async function deflate(bytes: Uint8Array): Promise<Uint8Array> {
  const stream = new Blob([bytes as BlobPart]).stream().pipeThrough(new CompressionStream('deflate-raw'));
  return new Uint8Array(await new Response(stream).arrayBuffer());
}

/** A minimal zip (no CRC: the reader does not check it). */
async function makeZip(files: { name: string; text: string; deflated?: boolean }[]): Promise<Uint8Array> {
  const parts: Uint8Array[] = [];
  const directory: Uint8Array[] = [];
  let offset = 0;
  for (const file of files) {
    const name = utf8(file.name);
    const plain = utf8(file.text);
    const data = file.deflated ? await deflate(plain) : plain;
    const local = new DataView(new ArrayBuffer(30));
    local.setUint32(0, 0x04034b50, true);
    local.setUint16(6, 0x800, true);
    local.setUint16(8, file.deflated ? 8 : 0, true);
    local.setUint32(18, data.length, true);
    local.setUint32(22, plain.length, true);
    local.setUint16(26, name.length, true);
    const entry = new DataView(new ArrayBuffer(46));
    entry.setUint32(0, 0x02014b50, true);
    entry.setUint16(8, 0x800, true);
    entry.setUint16(10, file.deflated ? 8 : 0, true);
    entry.setUint32(20, data.length, true);
    entry.setUint32(24, plain.length, true);
    entry.setUint16(28, name.length, true);
    entry.setUint32(42, offset, true);
    parts.push(new Uint8Array(local.buffer), name, data);
    directory.push(new Uint8Array(entry.buffer), name);
    offset += 30 + name.length + data.length;
  }
  const size = directory.reduce((n, p) => n + p.length, 0);
  const end = new DataView(new ArrayBuffer(22));
  end.setUint32(0, 0x06054b50, true);
  end.setUint16(8, files.length, true);
  end.setUint16(10, files.length, true);
  end.setUint32(12, size, true);
  end.setUint32(16, offset, true);
  const all = [...parts, ...directory, new Uint8Array(end.buffer)];
  const out = new Uint8Array(all.reduce((n, p) => n + p.length, 0));
  let at = 0;
  for (const p of all) {
    out.set(p, at);
    at += p.length;
  }
  return out;
}

const XML = `<?xml version="1.0"?><song xmlns="http://openlyrics.info/namespace/2009/song" version="0.9">
<properties><titles><title>Sample Song</title></titles><verseOrder>v1 c v1</verseOrder></properties>
<lyrics><verse name="v1"><lines>First sample<br/>line two</lines></verse><verse name="c"><lines>Chorus sample</lines></verse></lyrics></song>`;

describe('import readers (WASM)', () => {
  it('reads plain text and OpenLyrics into the Song shape', () => {
    const [song] = reader.plainText('title: नमूना\nlicense: whatever\n---\nपद १\nनमूना पङ्क्ति');
    expect(song?.song).toMatchObject({ id: 's_namuna', title: 'नमूना', lang: 'ne', license: 'unknown', titleRoman: 'Namuna', tuneUrl: null });
    const xml = reader.openLyrics(XML);
    expect(xml.song.lyrics).toBe('Verse 1\nFirst sample\nline two\n\nChorus\nChorus sample');
    expect(xml.song.order).toEqual(['v1', 'c1', 'v1']);
    expect(xml.problem).toBeNull();
    expect(() => reader.openLyrics('<song>')).toThrow();
  });

  it('decodes UTF-16 files with a byte order mark', () => {
    const text = 'नमूना';
    const bytes = new Uint8Array(2 + text.length * 2);
    bytes.set([0xff, 0xfe]);
    for (let i = 0; i < text.length; i++) new DataView(bytes.buffer).setUint16(2 + i * 2, text.charCodeAt(i), true);
    // The decoder drops the byte order mark itself.
    expect(decodeText(bytes)).toBe(text);
  });
});

describe('zip import', () => {
  it('reads stored and deflated entries, skipping folders and macOS extras', async () => {
    const zip = await makeZip([
      { name: 'songs/', text: '' },
      { name: 'songs/a.xml', text: XML, deflated: true },
      { name: 'songs/b.txt', text: 'Sample B\n\nOne line\n===\nSample C\n\nAnother', deflated: false },
      { name: '__MACOSX/songs/._a.xml', text: 'junk' },
      { name: 'notes.pdf', text: 'not a song' },
    ]);
    const entries = await readZip(zip);
    expect(entries.map((e) => e.name)).toEqual(['songs/a.xml', 'songs/b.txt', 'notes.pdf']);
    expect(new TextDecoder().decode(entries[0]?.bytes)).toBe(XML);

    const rows = await readImportFiles(reader, [
      { name: 'pack.zip', bytes: zip },
      { name: 'broken.zip', bytes: utf8('not a zip at all, sorry') },
      { name: 'picture.png', bytes: utf8('x') },
    ]);
    expect(rows.map((r) => [r.file, r.imported?.song.title ?? r.fileProblem])).toEqual([
      ['pack.zip/songs/a.xml', 'Sample Song'],
      ['pack.zip/songs/b.txt', 'Sample B'],
      ['pack.zip/songs/b.txt', 'Sample C'],
      ['broken.zip', 'badZip'],
      ['picture.png', 'unknownType'],
    ]);
  });
});

describe('export', () => {
  it('writes files the readers read back, and zips them', async () => {
    const [first] = reader.plainText('title: नमूना\nnumber: 3\nsongbook: Sample\n---\nपद १\nनमूना पङ्क्ति');
    const song = first!.song;
    const text = reader.writePlainText([song, song]);
    expect(reader.plainText(text).map((s) => s.song.title)).toEqual(['नमूना', 'नमूना']);
    const xml = reader.writeOpenLyrics(song, '2026-12-01T00:00:00Z');
    expect(reader.openLyrics(xml).song.songbooks).toEqual([{ name: 'Sample', entry: '3' }]);

    const zip = writeZip([
      { name: 'नमूना.xml', bytes: utf8(xml) },
      { name: 'b.txt', bytes: utf8(text) },
    ]);
    const entries = await readZip(zip);
    expect(entries.map((e) => e.name)).toEqual(['नमूना.xml', 'b.txt']);
    expect(new TextDecoder().decode(entries[0]?.bytes)).toBe(xml);
  });

  it('reads back an exported FreeShow show, and picks the reader by file type (task 2a-03)', async () => {
    const [first] = reader.plainText('title: नमूना\norder: v1 c1 v1\n---\nपद १\nपहिलो\nदोस्रो\n\nकोरस\nकोरस पङ्क्ति');
    const song = first!.song;
    const show = reader.writeFreeShow(song, 2, new Date(0));
    const rows = await readImportFiles(reader, [
      { name: 'sample.show', bytes: utf8(show) },
      { name: 'broken.show', bytes: utf8('{not json') },
      { name: 'other.project', bytes: utf8(JSON.stringify({ project: { shows: [] }, shows: {} })) },
    ]);
    expect(rows[0]?.imported?.song.lyrics).toBe(song.lyrics);
    expect(rows[0]?.imported?.song.order).toEqual(['v1', 'c1', 'v1']);
    expect(rows[1]?.fileProblem).toBe('notFreeShow');
    expect(rows[2]?.fileProblem).toBe('empty');
  });

  it('writes a FreeShow show: [id, show], sections as slides in song order (task 2a-04)', () => {
    const [first] = reader.plainText('title: नमूना\norder: v1 c1 v1\n---\nपद १\nपहिलो\nदोस्रो\nतेस्रो\n\nकोरस\nकोरस पङ्क्ति');
    const json = reader.writeFreeShow(first!.song, 2, new Date(1_700_000_000_000));
    // The parts of FreeShow's show shape this test reads.
    type ShowShape = {
      name: string;
      timestamps: { created: number };
      settings: { activeLayout: string };
      layouts: Record<string, { slides: { id: string }[] }>;
      slides: Record<string, { group: string | null; children?: string[]; items: { lines: { text: { value: string }[] }[] }[] }>;
    };
    const [id, show] = JSON.parse(json) as [string, ShowShape];
    expect(id).toMatch(/^webpresent-s_/);
    expect(show.name).toBe('नमूना');
    expect(show.timestamps.created).toBe(1_700_000_000_000);
    const layout = show.layouts[show.settings.activeLayout]!;
    const order = layout.slides.map((s) => show.slides[s.id]!.group);
    expect(order).toEqual(['पद १', 'कोरस', 'पद १']);
    // Three verse lines at two per slide: a parent slide and one child.
    const verse = show.slides[layout.slides[0]!.id]!;
    expect(verse.children).toHaveLength(1);
    expect(verse.items[0]!.lines.map((l) => l.text[0]!.value)).toEqual(['पहिलो', 'दोस्रो']);
  });

  it('reads ChordPro by its file name and writes it back with chords (task 2c-01)', async () => {
    const cho = '{title: Sample}\n{key: G}\n{start_of_verse}\n[G]First [C]line\n{end_of_verse}\n{start_of_chorus}\n[D]Chorus line\n{end_of_chorus}\n{chorus}\n';
    const [row] = await readImportFiles(reader, [{ name: 'sample.pro', bytes: utf8(cho) }]);
    const song = row?.imported?.song;
    expect(song?.lyrics).toBe('Verse 1\n[G]First [C]line\n\nChorus\n[D]Chorus line');
    expect(song?.key).toBe('G');
    expect(song?.order).toEqual(['v1', 'c1', 'c1']);
    const back = reader.chordPro(reader.writeChordPro(song!)).song;
    expect(back.lyrics).toBe(song?.lyrics);
    expect(back.order).toEqual(song?.order);
  });

  it('computes the standard CRC-32', () => {
    expect(crc32(utf8('123456789'))).toBe(0xcbf43926);
    expect(fileName('Prabhu, Mero Jyoti!')).toBe('prabhu-mero-jyoti');
    expect(fileName('नमूना')).toBe('song');
  });
});
