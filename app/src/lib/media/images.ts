// A church's own background images (task 2d-02). Chosen on the operator's
// laptop, made smaller in the browser (no library: a canvas), and kept in
// IndexedDB with the videos (the `media` store). Remote screens receive
// them in pieces over the relay (lib/live/imageParts.ts).
import { del, get, getAll, put } from '../db/db';

export interface StoredImage {
  id: string;
  name: string;
  type: 'image/jpeg';
  size: number;
  addedAt: string;
  blob: Blob;
}

export type ImageInfo = Omit<StoredImage, 'blob'>;

/** Largest picture kept: a full HD projector shows no more. */
export const MAX_WIDTH = 1920;
export const MAX_HEIGHT = 1080;
/** Largest file kept, so every screen gets it in a few seconds even on mobile data. */
export const MAX_IMAGE_BYTES = 300 * 1024;
export const MAX_IMAGES = 24;

export type AddImageError = 'notImage' | 'unreadable' | 'tooMany' | 'full';

/** Pure: the size to draw an image so it fits within the limits, never made larger. */
export function fitWithin(width: number, height: number, maxW = MAX_WIDTH, maxH = MAX_HEIGHT): { width: number; height: number } {
  const scale = Math.min(1, maxW / width, maxH / height);
  return { width: Math.max(1, Math.round(width * scale)), height: Math.max(1, Math.round(height * scale)) };
}

function newImageId(): string {
  const bytes = crypto.getRandomValues(new Uint8Array(8));
  return 'i_' + Array.from(bytes, (b) => b.toString(16).padStart(2, '0')).join('');
}

function toJpeg(canvas: HTMLCanvasElement, quality: number): Promise<Blob | null> {
  return new Promise((resolve) => canvas.toBlob(resolve, 'image/jpeg', quality));
}

/**
 * Draws the picture at most 1920×1080 and saves it as JPEG, lowering the
 * quality (then the size) until the file is at most 300 KB.
 */
async function shrink(file: File): Promise<Blob | null> {
  let bitmap: ImageBitmap;
  try {
    bitmap = await createImageBitmap(file);
  } catch {
    return null;
  }
  let { width, height } = fitWithin(bitmap.width, bitmap.height);
  const canvas = document.createElement('canvas');
  for (let attempt = 0; attempt < 4; attempt++) {
    canvas.width = width;
    canvas.height = height;
    canvas.getContext('2d')?.drawImage(bitmap, 0, 0, width, height);
    for (const quality of [0.82, 0.7, 0.55]) {
      const blob = await toJpeg(canvas, quality);
      if (blob && blob.size <= MAX_IMAGE_BYTES) {
        bitmap.close();
        return blob;
      }
    }
    width = Math.round(width * 0.75);
    height = Math.round(height * 0.75);
  }
  bitmap.close();
  return null;
}

export async function listImages(): Promise<ImageInfo[]> {
  const all = (await getAll<StoredImage>('media')).filter((m) => m.type.startsWith('image/'));
  return all.map(({ blob: _blob, ...info }) => info).sort((a, b) => a.addedAt.localeCompare(b.addedAt));
}

/** Stores a chosen picture, made smaller; returns its id, or why not. */
export async function addImage(file: File, now = new Date().toISOString()): Promise<{ id: string } | { error: AddImageError }> {
  if (!file.type.startsWith('image/')) return { error: 'notImage' };
  if ((await listImages()).length >= MAX_IMAGES) return { error: 'tooMany' };
  const blob = await shrink(file);
  if (!blob) return { error: 'unreadable' };
  const image: StoredImage = { id: newImageId(), name: file.name, type: 'image/jpeg', size: blob.size, addedAt: now, blob };
  try {
    await put('media', image);
  } catch {
    return { error: 'full' };
  }
  return { id: image.id };
}

export async function removeImage(id: string): Promise<void> {
  urls.get(id)?.then((url) => url && URL.revokeObjectURL(url));
  urls.delete(id);
  await del('media', id);
}

const urls = new Map<string, Promise<string | null>>();

/** A displayable address for an image stored on this device, or null. */
export function storedImageUrl(id: string): Promise<string | null> {
  let url = urls.get(id);
  if (!url) {
    url = get<StoredImage>('media', id).then((m) => (m ? URL.createObjectURL(m.blob) : null)).catch(() => null);
    urls.set(id, url);
  }
  return url;
}

/** The stored image as base64 (no `data:` prefix), to send to remote screens. */
export async function imageBase64(id: string): Promise<string | null> {
  const image = await get<StoredImage>('media', id).catch(() => undefined);
  if (!image) return null;
  const bytes = new Uint8Array(await image.blob.arrayBuffer());
  return bytesToBase64(bytes);
}

/** Pure: bytes to base64, in chunks so a large image does not overflow the call stack. */
export function bytesToBase64(bytes: Uint8Array): string {
  let text = '';
  for (let i = 0; i < bytes.length; i += 0x8000) {
    text += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  }
  return btoa(text);
}

/** Pure: base64 back to bytes. */
export function base64ToBytes(base64: string): Uint8Array {
  const text = atob(base64);
  const bytes = new Uint8Array(text.length);
  for (let i = 0; i < text.length; i++) bytes[i] = text.charCodeAt(i);
  return bytes;
}
