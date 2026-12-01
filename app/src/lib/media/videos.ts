// Video backgrounds (task 2d-01): video files chosen on the operator's
// laptop, kept in IndexedDB (the `media` store) so a service never needs
// the network or the original file again (hard rule 1).
//
// They stay on this device: a video is never sent to remote screens, put
// in a backup, or shared with a list. The output window on this laptop
// reads the file from IndexedDB itself, by id.
import { del, get, getAll, put } from '../db/db';

/** A stored video. `blob` is the file itself. */
export interface StoredVideo {
  id: string;
  name: string;
  type: string;
  size: number;
  addedAt: string;
  blob: Blob;
}

/** What the background picker shows (no file data). */
export type VideoInfo = Omit<StoredVideo, 'blob'>;

/** Bigger files fill a cheap laptop's disk and are slow to play on old CPUs. */
export const MAX_VIDEO_BYTES = 500 * 1024 * 1024;
/** Enough for a church's few loops; each one can be large. */
export const MAX_VIDEOS = 12;

export type AddVideoError = 'notVideo' | 'tooBig' | 'tooMany' | 'full';

/** Pure: can this file be added, given how many videos are stored? */
export function checkVideo(file: { type: string; size: number }, stored: number): AddVideoError | null {
  if (!file.type.startsWith('video/')) return 'notVideo';
  if (file.size > MAX_VIDEO_BYTES) return 'tooBig';
  if (stored >= MAX_VIDEOS) return 'tooMany';
  return null;
}

function newVideoId(): string {
  const bytes = crypto.getRandomValues(new Uint8Array(8));
  return 'v_' + Array.from(bytes, (b) => b.toString(16).padStart(2, '0')).join('');
}

export async function listVideos(): Promise<VideoInfo[]> {
  // The `media` store also holds the church's own images (task 2d-02).
  const all = (await getAll<StoredVideo>('media')).filter((m) => m.type.startsWith('video/'));
  return all
    .map(({ blob: _blob, ...info }) => info)
    .sort((a, b) => a.addedAt.localeCompare(b.addedAt));
}

/** Stores a chosen file; returns its id, or why it was not stored. */
export async function addVideo(file: File, now = new Date().toISOString()): Promise<{ id: string } | { error: AddVideoError }> {
  const stored = (await listVideos()).length;
  const problem = checkVideo(file, stored);
  if (problem) return { error: problem };
  // Ask the browser not to clear the site's storage when the disk is low.
  void navigator.storage?.persist?.().catch(() => false);
  const video: StoredVideo = { id: newVideoId(), name: file.name, type: file.type, size: file.size, addedAt: now, blob: file };
  try {
    await put('media', video);
  } catch {
    // Most often the disk or the browser's storage quota is full.
    return { error: 'full' };
  }
  return { id: video.id };
}

export async function removeVideo(id: string): Promise<void> {
  urls.get(id)?.then((url) => url && URL.revokeObjectURL(url));
  urls.delete(id);
  await del('media', id);
}

// One object URL per video for the life of the page, so changing slides
// never reloads the video.
const urls = new Map<string, Promise<string | null>>();

/** A playable address for a stored video, or null when it is not on this device. */
export function videoUrl(id: string): Promise<string | null> {
  let url = urls.get(id);
  if (!url) {
    url = get<StoredVideo>('media', id).then((v) => (v ? URL.createObjectURL(v.blob) : null)).catch(() => null);
    urls.set(id, url);
  }
  return url;
}
