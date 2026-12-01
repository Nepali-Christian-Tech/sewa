// Room codes and the links built from them (tasks 1c-03 and 1c-04).
// Pure, so they are tested without a browser.

/** The letters the server makes codes from (server/src/relay.rs). */
export const CODE_LETTERS = 'ABCDEFGHJKMNPQRSTUVWXYZ23456789';
export const CODE_LENGTH = 6;

/** As typed on a phone: case, spaces, and dashes do not matter. */
export function normalizeCode(text: string): string {
  return text.replace(/[\s-]/g, '').toUpperCase();
}

export function isCode(text: string): boolean {
  const code = normalizeCode(text);
  return code.length === CODE_LENGTH && [...code].every((c) => CODE_LETTERS.includes(c));
}

/** "ABC123" → "ABC 123": easier to read out and type. */
export function spacedCode(code: string): string {
  return `${code.slice(0, 3)} ${code.slice(3)}`;
}

/** `#code=ABC123` → the code, `#join` → 'join', anything else → null. */
export function codeFromHash(hash: string): string | 'join' | null {
  if (hash === '#join') return 'join';
  const match = /^#code=([A-Za-z0-9 -]{6,12})$/.exec(decodeURIComponent(hash));
  return match?.[1] && isCode(match[1]) ? normalizeCode(match[1]) : null;
}

/** A page of the app next to the current one, with `#code=`. */
function pageLink(pageUrl: string, page: string, code: string): string {
  const url = new URL(page, new URL('./', pageUrl));
  url.hash = `code=${code}`;
  url.search = '';
  return url.toString();
}

/** What a screen opens to show the slides (view only). */
export function displayLink(pageUrl: string, code: string): string {
  return pageLink(pageUrl, 'output.html', code);
}

/** What a phone opens to control the slides (task 1c-04). */
export function remoteLink(pageUrl: string, code: string): string {
  return pageLink(pageUrl, 'remote.html', code);
}

/** What the congregation's phones open (task 2d-03): the follow code, on the follow page. */
export function followLink(pageUrl: string, code: string): string {
  return pageLink(pageUrl, 'follow.html', code);
}

/** What a stage screen opens (task 2c-02): the screen code, on the stage page. */
export function stageLink(pageUrl: string, code: string): string {
  return pageLink(pageUrl, 'stage.html', code);
}

/** Where a screen types a code itself. */
export function joinLink(pageUrl: string): string {
  const url = new URL('output.html', new URL('./', pageUrl));
  url.hash = 'join';
  url.search = '';
  return url.toString();
}
