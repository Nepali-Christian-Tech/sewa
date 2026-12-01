import { describe, expect, it } from 'vitest';
import type { Song } from '../lib/songs/types';
import {
  addToOrder,
  emptyForm,
  formChanged,
  formFromSong,
  moveInOrder,
  removeFromOrder,
  songFromForm,
} from './songForm';

// Invented text only (CLAUDE.md hard rule 10).
const song: Song = {
  id: 's_namuna',
  title: 'नमूना',
  titleRoman: 'Namuna',
  lang: 'ne',
  songbooks: [
    { name: 'Book A', entry: '12' },
    { name: 'Book B', entry: '3' },
  ],
  authors: ['A', 'B'],
  copyright: 'c',
  license: 'permission',
  tags: ['praise'],
  tuneUrl: 'https://example.org/tune',
  key: null,
  lyrics: 'पद १\nपङ्क्ति',
  lyricsRoman: 'Pad 1\nPangkti',
  order: ['v1'],
  version: 4,
  updatedAt: 'T',
};

describe('song form', () => {
  it('round-trips a song and keeps fields the form does not show', () => {
    const form = formFromSong(song);
    expect(form).toMatchObject({ songbook: 'Book A', number: '12', authors: 'A, B', lang: 'ne' });
    const back = songFromForm(form, song);
    expect(back).toMatchObject({
      id: 's_namuna',
      authors: ['A', 'B'],
      tags: ['praise'],
      tuneUrl: 'https://example.org/tune',
      key: null,
      lyricsRoman: 'Pad 1\nPangkti',
    });
    expect(back.songbooks).toEqual(song.songbooks);
  });

  it('reads authors from commas and leaves an empty romanized title to the server', () => {
    const form = { ...emptyForm(), title: 'नयाँ', authors: ' A ,, B ', titleRoman: '  ' };
    const out = songFromForm(form, null);
    expect(out.authors).toEqual(['A', 'B']);
    expect(out.titleRoman).toBeNull();
    expect(out.id).toBeUndefined();
    expect(out.songbooks).toEqual([]);
  });

  it('edits the tune link; an empty box means none (task 2b-02)', () => {
    const form = formFromSong(song);
    expect(form.tuneUrl).toBe('https://example.org/tune');
    expect(songFromForm({ ...form, tuneUrl: '  https://example.org/other ' }, song).tuneUrl).toBe('https://example.org/other');
    expect(songFromForm({ ...form, tuneUrl: '  ' }, song).tuneUrl).toBeNull();
  });

  it('shows tags and reads them back from commas (task 2b-01)', () => {
    expect(formFromSong(song).tags).toBe('praise');
    const form = { ...formFromSong(song), tags: ' Christmas, christmas ,, Children ' };
    expect(songFromForm(form, song).tags).toEqual(['Christmas', 'Children']);
    expect(songFromForm({ ...form, tags: '' }, song).tags).toEqual([]);
  });

  it('notices changes', () => {
    const form = formFromSong(song);
    expect(formChanged(form, formFromSong(song))).toBe(false);
    expect(formChanged({ ...form, lyrics: form.lyrics + '!' }, formFromSong(song))).toBe(true);
    expect(formChanged({ ...form, order: ['v1', 'c1'] }, formFromSong(song))).toBe(true);
  });
});

describe('order chips', () => {
  it('adds, removes, and moves without changing the input', () => {
    const order = ['v1', 'c1', 'v2'];
    expect(addToOrder(order, 'c1')).toEqual(['v1', 'c1', 'v2', 'c1']);
    expect(removeFromOrder(order, 1)).toEqual(['v1', 'v2']);
    expect(moveInOrder(order, 2, -1)).toEqual(['v1', 'v2', 'c1']);
    expect(moveInOrder(order, 0, 1)).toEqual(['c1', 'v1', 'v2']);
    expect(moveInOrder(order, 0, -1)).toBe(order);
    expect(moveInOrder(order, 2, 1)).toBe(order);
    expect(order).toEqual(['v1', 'c1', 'v2']);
  });
});
