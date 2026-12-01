// A song's tune link (task 2b-02): an optional web address where the tune
// can be heard, for whoever leads the singing. It is only ever opened by a
// click, in a new tab; never during presenting by itself, and never on the
// projector or other screens. Pure functions, unit tested.

/**
 * Is `text` a web address the song rules accept? The same rule as the
 * server (crates/songs `validate`): it starts with `http://` or
 * `https://`. It must also be an address the browser can open.
 */
export function isTuneUrl(text: string): boolean {
  const url = text.trim();
  if (!/^https?:\/\//.test(url)) return false;
  try {
    return new URL(url).hostname !== '';
  } catch {
    return false;
  }
}

/** The site's name to show beside the link: "youtube.com" for "https://www.youtube.com/...". */
export function tuneHost(url: string): string {
  try {
    return new URL(url.trim()).hostname.replace(/^www\./, '');
  } catch {
    return '';
  }
}
