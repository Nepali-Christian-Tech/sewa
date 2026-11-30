// Jumping to a section with a chip or a shortcut key.
import type { Slide } from '../lib/lyrics';

type SlidePosition = Pick<Slide, 'sectionName' | 'indexInSection' | 'orderIndex'>;

export const matchVerse = (n: number) => (name: string) => name === `v${n}`;
export const matchKind = (kind: 'c' | 'b') => (name: string) => /^[a-z]\d+$/.test(name) && name[0] === kind;
export const matchName = (wanted: string) => (name: string) => name === wanted;

/**
 * Where a jump lands, or null if the song has no such section.
 *
 * - Already inside a matching section: back to the start of this pass
 *   ("sing the chorus again").
 * - Otherwise: the next pass of a matching section after the current
 *   slide, or the first one in the song if none comes later.
 */
export function jumpTarget(
  slides: SlidePosition[],
  current: number,
  matches: (sectionName: string) => boolean,
): number | null {
  const here = slides[current];
  if (here && matches(here.sectionName)) {
    return slides.findIndex((s) => s.orderIndex === here.orderIndex);
  }

  const starts: number[] = [];
  slides.forEach((s, i) => {
    if (s.indexInSection === 0 && matches(s.sectionName)) starts.push(i);
  });
  if (starts.length === 0) return null;
  return starts.find((i) => i > current) ?? starts[0] ?? null;
}

export interface Chip {
  name: string;
  label: string | null;
  /** The shortcut shown on the chip, if it has one. */
  key: string | null;
}

/** One chip per distinct section, in order of first appearance. */
export function sectionChips(slides: Pick<Slide, 'sectionName' | 'sectionLabel'>[]): Chip[] {
  const seen = new Set<string>();
  const chips: Chip[] = [];
  for (const slide of slides) {
    if (seen.has(slide.sectionName)) continue;
    seen.add(slide.sectionName);
    chips.push({ name: slide.sectionName, label: slide.sectionLabel, key: shortcutFor(slide.sectionName) });
  }
  return chips;
}

function shortcutFor(name: string): string | null {
  const verse = /^v([1-9])$/.exec(name);
  if (verse) return verse[1] ?? null;
  if (matchKind('c')(name)) return 'C';
  if (matchKind('b')(name)) return 'R';
  return null;
}
