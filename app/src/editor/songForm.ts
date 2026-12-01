// The song editor's form: plain fields the inputs bind to, and the
// conversions to and from the Song the server stores. Pure, so it can be
// unit tested without a browser.
import type { SongInput } from '../lib/api/client';
import { parseTags } from '../lib/songs/tags';
import type { Song } from '../lib/songs/types';

export interface SongForm {
  title: string;
  titleRoman: string;
  lang: 'ne' | 'en';
  songbook: string;
  number: string;
  /** Comma-separated, as typed. */
  authors: string;
  copyright: string;
  license: Song['license'];
  /** Comma-separated, as typed (task 2b-01). */
  tags: string;
  /** A web address for hearing the tune, or empty (task 2b-02). */
  tuneUrl: string;
  /** The key the chords are written in (task 2c-01), or empty. */
  key: string;
  lyrics: string;
  /** Section names in performance order; empty means "as written". */
  order: string[];
}

export function emptyForm(): SongForm {
  return {
    title: '',
    titleRoman: '',
    lang: 'ne',
    songbook: '',
    number: '',
    authors: '',
    copyright: '',
    license: 'unknown',
    tags: '',
    tuneUrl: '',
    key: '',
    lyrics: '',
    order: [],
  };
}

export function formFromSong(song: Song): SongForm {
  return {
    title: song.title,
    titleRoman: song.titleRoman ?? '',
    lang: song.lang === 'en' ? 'en' : 'ne',
    songbook: song.songbooks[0]?.name ?? '',
    number: song.songbooks[0]?.entry ?? '',
    authors: song.authors.join(', '),
    copyright: song.copyright,
    license: song.license,
    tags: song.tags.join(', '),
    tuneUrl: song.tuneUrl ?? '',
    key: song.key ?? '',
    lyrics: song.lyrics,
    order: [...song.order],
  };
}

/**
 * The song to send. Fields the form does not show (
 * romanized lyrics, further songbooks) are kept from `original`, so
 * saving never drops them.
 */
export function songFromForm(form: SongForm, original: Song | null): Partial<SongInput> {
  const songbooks =
    form.songbook.trim() || form.number.trim()
      ? [{ name: form.songbook.trim(), entry: form.number.trim() }, ...(original?.songbooks.slice(1) ?? [])]
      : (original?.songbooks.slice(1) ?? []);
  return {
    ...(original ? { id: original.id } : {}),
    title: form.title,
    titleRoman: form.titleRoman.trim() === '' ? null : form.titleRoman,
    lang: form.lang,
    songbooks,
    authors: form.authors
      .split(',')
      .map((a) => a.trim())
      .filter((a) => a !== ''),
    copyright: form.copyright,
    license: form.license,
    tags: parseTags(form.tags),
    tuneUrl: form.tuneUrl.trim() === '' ? null : form.tuneUrl.trim(),
    key: form.key.trim() === '' ? null : form.key.trim(),
    lyrics: form.lyrics,
    lyricsRoman: original?.lyricsRoman ?? null,
    order: form.order,
  };
}

/** Has anything been changed since `saved`? */
export function formChanged(form: SongForm, saved: SongForm): boolean {
  return JSON.stringify(form) !== JSON.stringify(saved);
}

// Song order chips. Each returns a new array; the input is not changed.

export function addToOrder(order: string[], name: string): string[] {
  return [...order, name];
}

export function removeFromOrder(order: string[], index: number): string[] {
  return order.filter((_, i) => i !== index);
}

/** Move the chip at `index` one place left (-1) or right (+1). */
export function moveInOrder(order: string[], index: number, step: -1 | 1): string[] {
  const target = index + step;
  if (index < 0 || index >= order.length || target < 0 || target >= order.length) return order;
  const next = [...order];
  const [chip] = next.splice(index, 1);
  if (chip !== undefined) next.splice(target, 0, chip);
  return next;
}
