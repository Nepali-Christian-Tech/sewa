import 'fake-indexeddb/auto';
import { IDBFactory } from 'fake-indexeddb';
import { beforeEach, describe, expect, it } from 'vitest';
import { resetDbForTests } from '../db/db';
import { MAX_VIDEO_BYTES, MAX_VIDEOS, addVideo, checkVideo, listVideos, removeVideo } from './videos';

beforeEach(() => {
  globalThis.indexedDB = new IDBFactory();
  resetDbForTests();
});

describe('video backgrounds (task 2d-01)', () => {
  it('accepts only videos, within the size and count limits', () => {
    expect(checkVideo({ type: 'video/mp4', size: 1000 }, 0)).toBeNull();
    expect(checkVideo({ type: 'image/png', size: 1000 }, 0)).toBe('notVideo');
    expect(checkVideo({ type: 'video/webm', size: MAX_VIDEO_BYTES + 1 }, 0)).toBe('tooBig');
    expect(checkVideo({ type: 'video/mp4', size: 1000 }, MAX_VIDEOS)).toBe('tooMany');
  });

  it('stores a video on this device, lists it without the file, and removes it', async () => {
    const file = new File([new Uint8Array([1, 2, 3])], 'loop.mp4', { type: 'video/mp4' });
    const added = await addVideo(file, '2026-12-02T10:00:00.000Z');
    expect('id' in added).toBe(true);
    const list = await listVideos();
    expect(list).toEqual([
      { id: (added as { id: string }).id, name: 'loop.mp4', type: 'video/mp4', size: 3, addedAt: '2026-12-02T10:00:00.000Z' },
    ]);
    expect(await addVideo(new File(['x'], 'a.txt', { type: 'text/plain' }))).toEqual({ error: 'notVideo' });
    await removeVideo(list[0]!.id);
    expect(await listVideos()).toEqual([]);
  });
});
