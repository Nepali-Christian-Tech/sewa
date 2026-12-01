// A church's own background image sent to screens on other devices (task
// 2d-02). The relay takes messages up to 64 KB (server/src/relay.rs), so
// the image (at most 300 KB, see lib/media/images.ts) goes as base64
// pieces, and each screen puts them back together. Pure, unit tested.

/** Characters of base64 per piece: about 40 KB, well under the relay's 64 KB. */
export const PART_CHARS = 40_000;
/** At most this many pieces: 300 KB of JPEG is about 400,000 base64 characters. */
export const MAX_PARTS = 12;

export interface ImagePart {
  type: 'image-part';
  /** The image's id (`i_` and hex), as in the background. */
  id: string;
  index: number;
  count: number;
  /** This piece of the image's base64 text. */
  data: string;
}

/** Cuts an image's base64 text into pieces to send. */
export function splitImage(id: string, base64: string): ImagePart[] {
  const count = Math.max(1, Math.ceil(base64.length / PART_CHARS));
  return Array.from({ length: count }, (_, index) => ({
    type: 'image-part' as const,
    id,
    index,
    count,
    data: base64.slice(index * PART_CHARS, (index + 1) * PART_CHARS),
  }));
}

/**
 * Collects pieces as they arrive, in any order and with repeats (the same
 * image can come over the relay and a direct link). `add` returns the
 * whole base64 text once every piece of that image is in, else null.
 */
export class ImageAssembler {
  #parts = new Map<string, { count: number; pieces: (string | undefined)[] }>();

  add(part: ImagePart): string | null {
    let entry = this.#parts.get(part.id);
    if (!entry || entry.count !== part.count) {
      entry = { count: part.count, pieces: new Array<string | undefined>(part.count) };
      this.#parts.set(part.id, entry);
    }
    entry.pieces[part.index] = part.data;
    for (let i = 0; i < entry.count; i++) if (entry.pieces[i] === undefined) return null;
    this.#parts.delete(part.id);
    return entry.pieces.join('');
  }
}

/** Light check of a received piece, so a malformed one is dropped. */
export function isImagePart(value: Record<string, unknown>): boolean {
  const { id, index, count, data } = value;
  return (
    typeof id === 'string' &&
    /^i_[0-9a-f]{1,32}$/.test(id) &&
    Number.isInteger(count) &&
    (count as number) >= 1 &&
    (count as number) <= MAX_PARTS &&
    Number.isInteger(index) &&
    (index as number) >= 0 &&
    (index as number) < (count as number) &&
    typeof data === 'string' &&
    data.length <= PART_CHARS
  );
}
