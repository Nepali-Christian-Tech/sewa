// Exporting songs as a file (task 1b-08, shared with the device list's
// bulk Export in task 1d-06): plain text, OpenLyrics (one .xml, or a .zip
// of them), FreeShow (one .show, or a .zip of them; task 2a-04), or
// ChordPro with chords (one .cho, or a .zip of them; task 2c-01). The
// file is downloaded; nothing goes over the network (CLAUDE.md hard rule 4).
import { loadFormats } from './index';
import { fileName, makeZip } from './zipWrite';
import { downloadFile } from '../download';
import { loadCurrentId, loadLists } from '../lists/store';
import { DEFAULT_SETTINGS } from '../lists/types';
import type { Song } from '../songs/types';

export type ExportFormat = 'text' | 'openlyrics' | 'freeshow' | 'chordpro';

/**
 * The operator's lines per slide: the current service list's on this
 * device, so a FreeShow export splits songs the way this app shows them.
 * The default (2) when there is no list, or storage cannot be read.
 */
export async function operatorLinesPerSlide(): Promise<number> {
  try {
    const [currentId, lists] = await Promise.all([loadCurrentId(), loadLists()]);
    const current = lists.find((l) => l.id === currentId) ?? lists[0];
    return current?.settings.linesPerSlide ?? DEFAULT_SETTINGS.linesPerSlide;
  } catch {
    return DEFAULT_SETTINGS.linesPerSlide;
  }
}

/** Downloads the songs in `format` and returns the file name. */
export async function exportSongs(songs: Song[], format: ExportFormat, now = new Date()): Promise<string> {
  const formats = await loadFormats();
  const day = now.toISOString().slice(0, 10);
  if (format === 'text') {
    const name = `songs-${day}.txt`;
    downloadFile(name, new Blob([formats.writePlainText(songs)], { type: 'text/plain;charset=utf-8' }));
    return name;
  }

  // One file per song: OpenLyrics, FreeShow, or ChordPro.
  const linesPerSlide = format === 'freeshow' ? await operatorLinesPerSlide() : 0;
  const extension = { openlyrics: 'xml', freeshow: 'show', chordpro: 'cho' }[format];
  const type = { openlyrics: 'application/xml', freeshow: 'application/json', chordpro: 'text/plain;charset=utf-8' }[format];
  const write = (song: Song) =>
    format === 'freeshow'
      ? formats.writeFreeShow(song, linesPerSlide, now)
      : format === 'chordpro'
        ? formats.writeChordPro(song)
        : formats.writeOpenLyrics(song, now.toISOString());

  const encoder = new TextEncoder();
  const used = new Set<string>();
  const files = songs.map((song) => {
    // A readable, unique name: number and romanized title.
    let base = fileName([song.songbooks[0]?.entry, song.titleRoman ?? song.id.replace(/^[sd]_/, '')].filter(Boolean).join(' '));
    for (let n = 2; used.has(base); n++) base = `${fileName(song.titleRoman ?? song.id)}-${n}`;
    used.add(base);
    return { name: `${base}.${extension}`, bytes: encoder.encode(write(song)) };
  });
  if (files.length === 1 && files[0]) {
    downloadFile(files[0].name, new Blob([files[0].bytes as BlobPart], { type }));
    return files[0].name;
  }
  const name = `songs-${format}-${day}.zip`;
  downloadFile(name, new Blob([makeZip(files, now) as BlobPart], { type: 'application/zip' }));
  return name;
}
