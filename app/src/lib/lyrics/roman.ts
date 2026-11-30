// Romanized lines for slides (docs/DESIGN.md: "Romanized lines, when on,
// sit under each Devanagari line"). Pure: the romanizer is passed in, so
// tests do not need the WASM.
import type { Slide } from './index';

/**
 * Slides with `roman` filled in, one romanized line per line.
 *
 * `fromSong` is the song's own `lyricsRoman` built into slides the same
 * way (same order, same lines per slide). It is used only when it has the
 * same shape as the lyrics, slide for slide and line for line; any
 * mismatch means it was edited out of step, and the automatic romanizer
 * is safer than showing the wrong words under a line.
 */
export function withRoman(slides: Slide[], fromSong: Slide[] | null, romanize: (line: string) => string): Slide[] {
  const usable =
    fromSong !== null &&
    fromSong.length === slides.length &&
    fromSong.every((s, i) => s.lines.length === slides[i]?.lines.length);
  return slides.map((slide, i) => ({
    ...slide,
    roman: usable ? (fromSong[i]?.lines ?? []) : slide.lines.map((line) => romanize(line)),
  }));
}
