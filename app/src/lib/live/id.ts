/**
 * Short random id. Uses crypto.getRandomValues, which (unlike
 * crypto.randomUUID) also works on plain http, for example a LAN address.
 */
export function newId(length = 10): string {
  const alphabet = 'abcdefghijklmnopqrstuvwxyz0123456789';
  const bytes = crypto.getRandomValues(new Uint8Array(length));
  let id = '';
  for (const byte of bytes) id += alphabet[byte % alphabet.length];
  return id;
}
