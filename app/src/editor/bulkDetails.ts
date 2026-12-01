// "Set details" on several device songs at once (task 1d-06). Pure and
// unit tested. A field left empty (or license "keep") changes nothing, so
// one change can be made across songs that differ in everything else.
import type { Song } from '../lib/songs/types';

export interface DetailsChange {
  /** Songbook name; each song keeps its own number in that book. */
  songbook: string;
  license: Song['license'] | 'keep';
  /** Comma-separated, as typed. */
  authors: string;
  copyright: string;
}

export function emptyDetailsChange(): DetailsChange {
  return { songbook: '', license: 'keep', authors: '', copyright: '' };
}

/** True when the change would touch nothing. */
export function isEmptyChange(change: DetailsChange): boolean {
  return (
    change.songbook.trim() === '' &&
    change.license === 'keep' &&
    change.authors.trim() === '' &&
    change.copyright.trim() === ''
  );
}

/** The song with the change applied. Text is NFC (CLAUDE.md hard rule 2). */
export function applyDetails(song: Song, change: DetailsChange): Song {
  const nfc = (text: string) => text.trim().normalize('NFC');
  const next: Song = { ...song };
  const book = nfc(change.songbook);
  if (book) {
    const [first, ...rest] = song.songbooks;
    next.songbooks = [{ name: book, entry: first?.entry ?? '' }, ...rest];
  }
  if (change.license !== 'keep') next.license = change.license;
  const authors = change.authors
    .split(',')
    .map(nfc)
    .filter(Boolean);
  if (authors.length > 0) next.authors = authors;
  const copyright = nfc(change.copyright);
  if (copyright) next.copyright = copyright;
  return next;
}
