import { localDigits, t, type MessageKey } from '../lib/i18n/i18n.svelte';

const KIND_KEYS: Record<string, MessageKey> = {
  v: 'section.v',
  c: 'section.c',
  p: 'section.p',
  b: 'section.b',
  e: 'section.e',
  i: 'section.i',
};

/**
 * What to call a section on screen: the label as the editor wrote it, or,
 * for the implied first verse (label null), a translated "Verse 1".
 */
export function sectionTitle(name: string, label: string | null): string {
  if (label) return label;
  const match = /^([a-z])(\d+)$/.exec(name);
  const key = match ? KIND_KEYS[match[1] ?? ''] : undefined;
  return key ? t(key, { n: localDigits(match?.[2] ?? '') }) : name;
}
