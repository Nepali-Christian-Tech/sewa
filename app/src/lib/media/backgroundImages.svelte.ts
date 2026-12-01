// Where a slide finds the church's own background image (task 2d-02): an
// image received from the operator over the relay (screens on other
// devices), or the one stored on this laptop (the operator and its own
// output window). Reactive, so a slide redraws when the image arrives.
import { SvelteMap } from 'svelte/reactivity';
import { ImageAssembler, type ImagePart } from '../live/imageParts';
import { base64ToBytes, storedImageUrl } from './images';

/** Image id → address to draw (an object URL), once known. */
const ready = new SvelteMap<string, string>();
const looking = new Set<string>();
const assembler = new ImageAssembler();

/**
 * The image's address, or null while it is not here (yet). The first call
 * for an id looks in this device's IndexedDB.
 */
export function backgroundImageUrl(id: string): string | null {
  const url = ready.get(id);
  if (url) return url;
  if (!looking.has(id)) {
    looking.add(id);
    void storedImageUrl(id).then((stored) => {
      if (stored && !ready.has(id)) ready.set(id, stored);
    });
  }
  return null;
}

/** True when the image is here, so a screen need not ask for it. */
export function hasBackgroundImage(id: string): boolean {
  return ready.has(id);
}

/** A piece of an image from the operator; the last one makes it ready. */
export function receiveImagePart(part: ImagePart): void {
  if (ready.has(part.id)) return;
  const whole = assembler.add(part);
  if (whole === null) return;
  try {
    const blob = new Blob([base64ToBytes(whole) as Uint8Array<ArrayBuffer>], { type: 'image/jpeg' });
    ready.set(part.id, URL.createObjectURL(blob));
  } catch {
    // Damaged on the way: the screen asks again with the next state.
  }
}
