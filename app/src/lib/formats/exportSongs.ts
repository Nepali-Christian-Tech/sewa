// Exporting songs as a file (task 1b-08, shared with the device list's
// bulk Export in task 1d-06): plain text, or OpenLyrics (one .xml, or a
// .zip of them). The file is downloaded; nothing goes over the network
// (CLAUDE.md hard rule 4).
import { loadFormats } from './index';
import { fileName, makeZip } from './zipWrite';
import { downloadFile } from '../download';
import type { Song } from '../songs/types';

/** Downloads the songs in `format` and returns the file name. */
export async function exportSongs(songs: Song[], format: 'text' | 'openlyrics', now = new Date()): Promise<string> {
  const formats = await loadFormats();
  const day = now.toISOString().slice(0, 10);
  if (format === 'text') {
    const name = `songs-${day}.txt`;
    downloadFile(name, new Blob([formats.writePlainText(songs)], { type: 'text/plain;charset=utf-8' }));
    return name;
  }
  const encoder = new TextEncoder();
  const used = new Set<string>();
  const files = songs.map((song) => {
    // A readable, unique name: number and romanized title.
    let base = fileName([song.songbooks[0]?.entry, song.titleRoman ?? song.id.replace(/^[sd]_/, '')].filter(Boolean).join(' '));
    for (let n = 2; used.has(base); n++) base = `${fileName(song.titleRoman ?? song.id)}-${n}`;
    used.add(base);
    return { name: `${base}.xml`, bytes: encoder.encode(formats.writeOpenLyrics(song, now.toISOString())) };
  });
  if (files.length === 1 && files[0]) {
    downloadFile(files[0].name, new Blob([files[0].bytes as BlobPart], { type: 'application/xml' }));
    return files[0].name;
  }
  const name = `songs-openlyrics-${day}.zip`;
  downloadFile(name, new Blob([makeZip(files, now) as BlobPart], { type: 'application/zip' }));
  return name;
}
