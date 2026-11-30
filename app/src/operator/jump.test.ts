import { describe, expect, it } from 'vitest';
import { jumpTarget, matchKind, matchName, matchVerse, sectionChips } from './jump';

// Order v1 c1 v2 c1, two slides per section pass.
const slides = [
  { sectionName: 'v1', sectionLabel: null, indexInSection: 0, orderIndex: 0 },
  { sectionName: 'v1', sectionLabel: null, indexInSection: 1, orderIndex: 0 },
  { sectionName: 'c1', sectionLabel: 'कोरस', indexInSection: 0, orderIndex: 1 },
  { sectionName: 'c1', sectionLabel: 'कोरस', indexInSection: 1, orderIndex: 1 },
  { sectionName: 'v2', sectionLabel: 'पद २', indexInSection: 0, orderIndex: 2 },
  { sectionName: 'v2', sectionLabel: 'पद २', indexInSection: 1, orderIndex: 2 },
  { sectionName: 'c1', sectionLabel: 'कोरस', indexInSection: 0, orderIndex: 3 },
  { sectionName: 'c1', sectionLabel: 'कोरस', indexInSection: 1, orderIndex: 3 },
];

describe('jumpTarget', () => {
  it('goes to the next pass of the chorus', () => {
    expect(jumpTarget(slides, 1, matchKind('c'))).toBe(2);
    expect(jumpTarget(slides, 5, matchKind('c'))).toBe(6);
  });

  it('restarts the current pass when already in it', () => {
    expect(jumpTarget(slides, 3, matchKind('c'))).toBe(2);
    expect(jumpTarget(slides, 7, matchKind('c'))).toBe(6);
  });

  it('wraps to the first pass when none comes later', () => {
    expect(jumpTarget(slides, 7, matchVerse(1))).toBe(0);
  });

  it('jumps to a verse by number', () => {
    expect(jumpTarget(slides, 0, matchVerse(2))).toBe(4);
  });

  it('returns null when the song has no such section', () => {
    expect(jumpTarget(slides, 0, matchKind('b'))).toBeNull();
    expect(jumpTarget(slides, 0, matchVerse(9))).toBeNull();
    expect(jumpTarget([], 0, matchVerse(1))).toBeNull();
  });

  it('chorus matching does not catch other kinds', () => {
    expect(matchKind('c')('v1')).toBe(false);
    expect(matchKind('c')('c12')).toBe(true);
    expect(matchName('v2')('v2')).toBe(true);
  });
});

describe('sectionChips', () => {
  it('lists each section once with its shortcut', () => {
    expect(sectionChips(slides)).toEqual([
      { name: 'v1', label: null, key: '1' },
      { name: 'c1', label: 'कोरस', key: 'C' },
      { name: 'v2', label: 'पद २', key: '2' },
    ]);
  });

  it('gives bridges R and others no key', () => {
    const chips = sectionChips([
      { sectionName: 'b1', sectionLabel: 'Bridge' },
      { sectionName: 'e1', sectionLabel: 'Ending' },
      { sectionName: 'v12', sectionLabel: 'Verse 12' },
    ]);
    expect(chips.map((c) => c.key)).toEqual(['R', null, null]);
  });
});
