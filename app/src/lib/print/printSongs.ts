// Printing songs from an editor list (task 2b-03): the device songs and
// the shared library. Kept apart from job.ts so the print page itself does
// not load the lyrics engine.
import { loadLyrics } from '../lyrics';
import type { Song } from '../songs/types';
import { openPrint } from './job';
import { songSheet } from './sheet';

/** Opens the print page for these songs. Call it from a click; `songs` may read them first. */
export function printSongs(title: string, songs: () => Song[] | Promise<Song[]>): Promise<boolean> {
  return openPrint(async () => {
    const [engine, list] = await Promise.all([loadLyrics(), songs()]);
    return { title, sheets: list.map((song) => songSheet(song, engine.parse(song.lyrics))) };
  });
}
