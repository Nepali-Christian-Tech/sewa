import type { ListItem } from './types';
import { describe, expect, it } from 'vitest';
import {
  addBible,
  addSong,
  copyList,
  createList,
  itemAfter,
  localDate,
  moveItem,
  removeItem,
  renameList,
  setTranspose,
  sortLists,
  updateSettings,
} from './ops';

/** The song id of a song item; Bible items have none. */
const songIdOf = (i: ListItem | undefined) => (i?.type === 'song' ? i.songId : null);

const T = '2026-11-30T10:00:00.000Z';

function sample() {
  let list = createList('शनिबारको सेवा', '2026-12-05', 'l_1', T);
  list = addSong(list, 's_a', 'i1', T);
  list = addSong(list, 's_b', 'i2', T);
  list = addSong(list, 's_c', 'i3', T);
  return list;
}

const ids = (list: { items: { id: string }[] }) => list.items.map((i) => i.id);

describe('list operations', () => {
  it('creates an empty list with default settings', () => {
    const list = createList('Service', '2026-12-05', 'l_x', T);
    expect(list).toMatchObject({ id: 'l_x', title: 'Service', date: '2026-12-05', items: [] });
    expect(list.settings.linesPerSlide).toBe(2);
  });

  it('adds songs at the end as public-library items', () => {
    const list = sample();
    expect(ids(list)).toEqual(['i1', 'i2', 'i3']);
    expect(list.items[0]).toEqual({ id: 'i1', type: 'song', songId: 's_a', library: 'public', order: null });
  });

  it('adds a Bible passage as its own copy of the reference', () => {
    const ref = { translation: 't', book: 'JHN', chapter: 3, verseStart: 16, verseEnd: 18 };
    const list = addBible(sample(), ref, 'i4', T);
    expect(list.items[3]).toEqual({ id: 'i4', type: 'bible', ref });
    expect(list.items[3]?.type === 'bible' && list.items[3].ref).not.toBe(ref);
    expect(itemAfter(list, 'i3')?.id).toBe('i4');
  });

  it('removes an item without touching the original', () => {
    const before = sample();
    const after = removeItem(before, 'i2');
    expect(ids(after)).toEqual(['i1', 'i3']);
    expect(ids(before)).toEqual(['i1', 'i2', 'i3']);
  });

  it('moves items up, down, and across', () => {
    expect(ids(moveItem(sample(), 0, 2))).toEqual(['i2', 'i3', 'i1']);
    expect(ids(moveItem(sample(), 2, 0))).toEqual(['i3', 'i1', 'i2']);
    expect(ids(moveItem(sample(), 1, 0))).toEqual(['i2', 'i1', 'i3']);
  });

  it('ignores moves out of range', () => {
    const list = sample();
    expect(moveItem(list, 0, -1)).toBe(list);
    expect(moveItem(list, 2, 3)).toBe(list);
    expect(moveItem(list, 1, 1)).toBe(list);
  });

  it('renames and changes settings', () => {
    expect(renameList(sample(), 'आइतबार').title).toBe('आइतबार');
    const changed = updateSettings(sample(), { linesPerSlide: 4 });
    expect(changed.settings.linesPerSlide).toBe(4);
    expect(changed.settings.textScale).toBe(1);
  });

  it('copies a previous service with new ids and date', () => {
    const original = sample();
    const copy = copyList(original, '2026-12-12', 'l_2');
    expect(copy.id).toBe('l_2');
    expect(copy.date).toBe('2026-12-12');
    expect(copy.items.map(songIdOf)).toEqual(['s_a', 's_b', 's_c']);
    expect(copy.items.map((i) => i.id)).not.toContain('i1');
    expect(copy.settings).not.toBe(original.settings);
  });

  it('finds the next item', () => {
    expect(itemAfter(sample(), 'i1')?.id).toBe('i2');
    expect(itemAfter(sample(), 'i3')).toBeNull();
    expect(itemAfter(sample(), 'nope')).toBeNull();
  });

  it('sorts newest service first', () => {
    const a = createList('A', '2026-11-01', 'a', T);
    const b = createList('B', '2026-12-01', 'b', T);
    const c = createList('C', '2026-12-01', 'c', '2026-12-02T00:00:00.000Z');
    expect(sortLists([a, b, c]).map((l) => l.id)).toEqual(['c', 'b', 'a']);
  });

  it('uses the local date', () => {
    expect(localDate(new Date(2026, 0, 5, 23, 59))).toBe('2026-01-05');
  });
});

describe('transposing a song for the service (task 2c-01)', () => {
  it('keeps the steps on the item, within an octave, and drops zero', () => {
    const list = addSong(createList('T', '2026-12-02', 'l1', 'a'), 's_x', 'i1', 'b');
    const up = setTranspose(list, 'i1', 2, 'c');
    expect(up.items[0]).toMatchObject({ songId: 's_x', transpose: 2 });
    expect(setTranspose(list, 'i1', 30, 'c').items[0]).toMatchObject({ transpose: 11 });
    expect(setTranspose(list, 'i1', -30, 'c').items[0]).toMatchObject({ transpose: -11 });
    const back = setTranspose(up, 'i1', 0, 'd');
    expect('transpose' in back.items[0]!).toBe(false);
    expect(setTranspose(list, 'nope', 2, 'c').items).toEqual(list.items);
  });
});

