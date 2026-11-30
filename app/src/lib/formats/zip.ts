// Reading .zip files for import (task 1b-07), with no library: the zip
// layout is simple, and the browser's DecompressionStream does the
// inflating. Only what song zips use is supported: stored and deflated
// entries, no encryption, no Zip64 (over 4 GB).
//
// Layout (APPNOTE.TXT): the "end of central directory" record at the end
// points to a list of entries (the central directory); each entry points to
// a local header, which is followed by the file's data.

export interface ZipEntry {
  name: string;
  bytes: Uint8Array;
}

export class ZipError extends Error {}

/** Guards against "zip bombs": small files that unpack to gigabytes. */
export const MAX_ENTRIES = 2000;
export const MAX_TOTAL_BYTES = 64 * 1024 * 1024;

const END_SIGNATURE = 0x06054b50;
const ENTRY_SIGNATURE = 0x02014b50;
const LOCAL_SIGNATURE = 0x04034b50;

/** Every file in the zip (folders and macOS `__MACOSX` extras left out). */
export async function readZip(data: Uint8Array): Promise<ZipEntry[]> {
  const view = new DataView(data.buffer, data.byteOffset, data.byteLength);
  const end = findEnd(view);
  const count = view.getUint16(end + 10, true);
  let offset = view.getUint32(end + 16, true);
  if (count > MAX_ENTRIES) throw new ZipError('too many files');

  const entries: ZipEntry[] = [];
  let total = 0;
  for (let i = 0; i < count; i++) {
    if (offset + 46 > data.length || view.getUint32(offset, true) !== ENTRY_SIGNATURE) {
      throw new ZipError('broken directory');
    }
    const flags = view.getUint16(offset + 8, true);
    const method = view.getUint16(offset + 10, true);
    const compressedSize = view.getUint32(offset + 20, true);
    const size = view.getUint32(offset + 24, true);
    const nameLength = view.getUint16(offset + 28, true);
    const extraLength = view.getUint16(offset + 30, true);
    const commentLength = view.getUint16(offset + 32, true);
    const localOffset = view.getUint32(offset + 42, true);
    // Bit 11: the name is UTF-8. Older tools wrote code page 437; reading
    // it as UTF-8 keeps ASCII names right, which is what matters.
    const name = new TextDecoder().decode(data.subarray(offset + 46, offset + 46 + nameLength));
    offset += 46 + nameLength + extraLength + commentLength;

    if (name.endsWith('/') || name.startsWith('__MACOSX/') || name.split('/').pop()?.startsWith('._')) continue;
    if (flags & 1) throw new ZipError('encrypted');
    if (compressedSize === 0xffffffff || size === 0xffffffff) throw new ZipError('zip64');
    total += size;
    if (total > MAX_TOTAL_BYTES) throw new ZipError('too big');

    if (view.getUint32(localOffset, true) !== LOCAL_SIGNATURE) throw new ZipError('broken entry');
    const start = localOffset + 30 + view.getUint16(localOffset + 26, true) + view.getUint16(localOffset + 28, true);
    const raw = data.subarray(start, start + compressedSize);
    let bytes: Uint8Array;
    if (method === 0) bytes = raw;
    else if (method === 8) bytes = await inflate(raw, size);
    else throw new ZipError('unsupported compression');
    entries.push({ name, bytes });
  }
  return entries;
}

/** The end record is the last 22 bytes, unless the zip has a comment. */
function findEnd(view: DataView): number {
  const last = view.byteLength - 22;
  for (let i = last; i >= 0 && i >= last - 0xffff; i--) {
    if (view.getUint32(i, true) === END_SIGNATURE) return i;
  }
  throw new ZipError('not a zip');
}

/** Raw deflate (no zlib header), stopping if it grows past what the zip said. */
async function inflate(raw: Uint8Array, expected: number): Promise<Uint8Array> {
  const stream = new Blob([raw as BlobPart]).stream().pipeThrough(new DecompressionStream('deflate-raw'));
  const reader = stream.getReader();
  const chunks: Uint8Array[] = [];
  let length = 0;
  for (;;) {
    const { done, value } = await reader.read();
    if (done) break;
    length += value.length;
    if (length > expected) {
      await reader.cancel();
      throw new ZipError('size mismatch');
    }
    chunks.push(value);
  }
  const out = new Uint8Array(length);
  let at = 0;
  for (const chunk of chunks) {
    out.set(chunk, at);
    at += chunk.length;
  }
  return out;
}
