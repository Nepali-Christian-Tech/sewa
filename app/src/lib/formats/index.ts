// Importing and exporting song files (tasks 1b-07 and 1b-08). The readers
// and writers are Rust (crates/formats), built to a WASM file that only the
// import and export screens load.
//
// A file becomes rows for the preview table: one per song, or one with a
// file error when the file cannot be read at all.
import init, * as wasm from './pkg/formats_wasm';
import type { Song } from '../songs/types';
import { readZip, ZipError } from './zip';

export type ImportWarning =
  | { kind: 'convertedFromPreeti' }
  | { kind: 'titleFromFirstLine' }
  | { kind: 'unknownField'; name: string }
  | { kind: 'unknownOrderName'; name: string }
  | { kind: 'otherLanguageSkipped'; lang: string }
  | { kind: 'verseTypeChanged'; name: string }
  | { kind: 'freeShowDropped'; media: boolean; chords: boolean; notes: boolean }
  | { kind: 'looksLikeScripture' };

/** As crates/formats `Imported`. */
export interface Imported {
  song: Song;
  warnings: ImportWarning[];
  problem: { field: string; code: string } | null;
}

export type FileProblem = 'badXml' | 'notOpenLyrics' | 'notFreeShow' | 'unknownType' | 'badZip' | 'zipTooBig' | 'empty';

export type ImportRow =
  | { file: string; imported: Imported; fileProblem?: undefined }
  | { file: string; imported?: undefined; fileProblem: FileProblem };

export interface FormatReader {
  plainText(text: string): Imported[];
  openLyrics(xml: string): Imported;
  /** The song in a ChordPro file (task 2c-01). */
  chordPro(text: string): Imported;
  /** One song as a ChordPro file (task 2c-01). */
  writeChordPro(song: Song): string;
  /** Every song in a FreeShow `.show` or `.project` file (task 2a-03); throws if it is not one. */
  freeShow(json: string): Imported[];
  /** Songs as one plain-text file (songs separated by `===`). */
  writePlainText(songs: Song[]): string;
  /** One song as an OpenLyrics 0.9 file. */
  writeOpenLyrics(song: Song, modified: string): string;
  /**
   * One song as a FreeShow `.show` file (task 2a-04): JSON `[id, show]`,
   * slides built with `linesPerSlide`.
   */
  writeFreeShow(song: Song, linesPerSlide: number, created: Date): string;
}

export function createReader(exports: typeof wasm): FormatReader {
  return {
    // NFC on the way in too, so Preeti detection and the rules see one form.
    plainText: (text) => (exports.readPlainText(text.normalize('NFC')) as Imported[]).map(tidy),
    openLyrics: (xml) => tidy(exports.readOpenLyrics(xml.normalize('NFC')) as Imported),
    chordPro: (text) => tidy(exports.readChordPro(text.normalize('NFC')) as Imported),
    writeChordPro: (song) => exports.writeChordPro(song),
    // The browser parses the JSON; Rust checks its shape and reads the songs.
    freeShow: (json) => (exports.readFreeShow(JSON.parse(json.normalize('NFC'))) as Imported[]).map(tidy),
    writePlainText: (songs) => exports.writePlainText(songs),
    writeOpenLyrics: (song, modified) => exports.writeOpenLyrics(song, modified),
    writeFreeShow: (song, linesPerSlide, created) => {
      // Rust builds the show; the browser's own JSON writer saves bundling one in the WASM.
      const { id, show } = exports.writeFreeShow(song, linesPerSlide, created.getTime()) as { id: string; show: unknown };
      return JSON.stringify([id, show]);
    },
  };
}

const LICENSES: Song['license'][] = ['public-domain', 'permission', 'unknown'];

/** The plain-text header may name any license; the app knows three. */
function tidy(imported: Imported): Imported {
  const license = LICENSES.includes(imported.song.license) ? imported.song.license : 'unknown';
  return { ...imported, song: { ...imported.song, license } };
}

let loading: Promise<FormatReader> | null = null;

export function loadFormats(): Promise<FormatReader> {
  loading ??= init().then(() => createReader(wasm));
  return loading;
}

/** Text from a file: UTF-8, or UTF-16 when it starts with a byte order mark. */
export function decodeText(bytes: Uint8Array): string {
  if (bytes[0] === 0xff && bytes[1] === 0xfe) return new TextDecoder('utf-16le').decode(bytes);
  if (bytes[0] === 0xfe && bytes[1] === 0xff) return new TextDecoder('utf-16be').decode(bytes);
  return new TextDecoder('utf-8').decode(bytes);
}

/** ChordPro file names (task 2c-01). */
const CHORDPRO = ['cho', 'chordpro', 'chopro', 'crd', 'pro'];

function extension(name: string): string {
  return name.toLowerCase().split('.').pop() ?? '';
}

/** One file (or one file inside a zip) to rows. */
function readOne(reader: FormatReader, name: string, bytes: Uint8Array): ImportRow[] {
  const ext = extension(name);
  if (ext === 'txt') {
    const songs = reader.plainText(decodeText(bytes));
    if (songs.length === 0) return [{ file: name, fileProblem: 'empty' }];
    return songs.map((imported) => ({ file: name, imported }));
  }
  if (ext === 'xml') {
    try {
      return [{ file: name, imported: reader.openLyrics(decodeText(bytes)) }];
    } catch (error) {
      const text = error instanceof Error ? error.message : '';
      return [{ file: name, fileProblem: text.startsWith('not an OpenLyrics') ? 'notOpenLyrics' : 'badXml' }];
    }
  }
  if (CHORDPRO.includes(ext)) {
    const imported = reader.chordPro(decodeText(bytes));
    if (imported.song.lyrics.trim() === '') return [{ file: name, fileProblem: 'empty' }];
    return [{ file: name, imported }];
  }
  if (ext === 'show' || ext === 'project') {
    try {
      const songs = reader.freeShow(decodeText(bytes));
      if (songs.length === 0) return [{ file: name, fileProblem: 'empty' }];
      return songs.map((imported) => ({ file: name, imported }));
    } catch {
      return [{ file: name, fileProblem: 'notFreeShow' }];
    }
  }
  return [{ file: name, fileProblem: 'unknownType' }];
}

/** Every song in the chosen files. Zips are opened and read file by file. */
export async function readImportFiles(
  reader: FormatReader,
  files: { name: string; bytes: Uint8Array }[],
): Promise<ImportRow[]> {
  const rows: ImportRow[] = [];
  for (const file of files) {
    if (extension(file.name) !== 'zip') {
      rows.push(...readOne(reader, file.name, file.bytes));
      continue;
    }
    try {
      const entries = await readZip(file.bytes);
      const songs = entries.filter((e) => ['txt', 'xml', 'show', 'project', ...CHORDPRO].includes(extension(e.name)));
      if (songs.length === 0) rows.push({ file: file.name, fileProblem: 'empty' });
      for (const entry of songs) rows.push(...readOne(reader, `${file.name}/${entry.name}`, entry.bytes));
    } catch (error) {
      const tooBig = error instanceof ZipError && error.message === 'too big';
      rows.push({ file: file.name, fileProblem: tooBig ? 'zipTooBig' : 'badZip' });
    }
  }
  return rows;
}
