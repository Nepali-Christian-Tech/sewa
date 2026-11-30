// QR codes for the device links (task 1c-03). The encoding (error
// correction, masks) comes from `qrcode-generator` (MIT, no dependencies,
// about 8 KB compressed). It is imported only when a QR code is first
// drawn, so it is not part of the operator screen's start-up download.

/** One SVG path drawing every dark module, in a square `size` modules wide. */
export interface QrPath {
  size: number;
  path: string;
}

/** Dark modules → an SVG path of unit squares (the quiet zone is left to the SVG). */
export function pathFromMatrix(isDark: (row: number, col: number) => boolean, count: number): QrPath {
  let path = '';
  for (let row = 0; row < count; row++) {
    for (let col = 0; col < count; col++) {
      if (isDark(row, col)) path += `M${col} ${row}h1v1h-1z`;
    }
  }
  return { size: count, path };
}

export async function qrPath(text: string): Promise<QrPath> {
  const { default: qrcode } = await import('qrcode-generator');
  // Type 0: the smallest size that fits. 'M': about 15% can be damaged and
  // still read, a good balance for a phone camera across a room.
  const code = qrcode(0, 'M');
  code.addData(text, 'Byte');
  code.make();
  return pathFromMatrix((r, c) => code.isDark(r, c), code.getModuleCount());
}
