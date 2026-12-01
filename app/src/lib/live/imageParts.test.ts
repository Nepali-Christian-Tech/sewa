import { describe, expect, it } from 'vitest';
import { ImageAssembler, MAX_PARTS, PART_CHARS, isImagePart, splitImage } from './imageParts';
import { isLiveMessage } from './messages';

describe('sending an image in pieces (task 2d-02)', () => {
  it('cuts and puts back together, in any order and with repeats', () => {
    const text = 'A'.repeat(PART_CHARS) + 'B'.repeat(PART_CHARS) + 'C'.repeat(10);
    const parts = splitImage('i_ab12', text);
    expect(parts.map((p) => [p.index, p.count, p.data.length])).toEqual([
      [0, 3, PART_CHARS],
      [1, 3, PART_CHARS],
      [2, 3, 10],
    ]);
    const assembler = new ImageAssembler();
    expect(assembler.add(parts[2]!)).toBeNull();
    expect(assembler.add(parts[0]!)).toBeNull();
    expect(assembler.add(parts[0]!)).toBeNull(); // a repeat over the other path
    expect(assembler.add(parts[1]!)).toBe(text);
  });

  it('fits the largest image in the relay’s limit', () => {
    // 300 KB of JPEG as base64 is 400,000 characters.
    expect(splitImage('i_1', 'x'.repeat(400_000)).length).toBeLessThanOrEqual(MAX_PARTS);
    // Each piece as JSON stays well under the relay's 64 KB.
    const part = splitImage('i_1', 'x'.repeat(PART_CHARS))[0]!;
    expect(JSON.stringify(part).length).toBeLessThan(64 * 1024);
  });

  it('drops malformed pieces and requests', () => {
    const good = { type: 'image-part', id: 'i_ab12', index: 0, count: 1, data: 'QUJD' };
    expect(isImagePart(good)).toBe(true);
    expect(isLiveMessage(good)).toBe(true);
    expect(isLiveMessage({ ...good, index: 1 })).toBe(false);
    expect(isLiveMessage({ ...good, id: '../x' })).toBe(false);
    expect(isLiveMessage({ ...good, count: MAX_PARTS + 1 })).toBe(false);
    expect(isLiveMessage({ type: 'request-image', id: 'i_ab12' })).toBe(true);
    expect(isLiveMessage({ type: 'request-image', id: 42 })).toBe(false);
  });
});
