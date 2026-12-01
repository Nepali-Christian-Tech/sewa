import { afterEach, describe, expect, it } from 'vitest';
import { current } from '../i18n/i18n.svelte';
import { displayDate } from './displayDate';

describe('dates as shown', () => {
  // The language itself (setLocale also changes the page, which tests do not have).
  afterEach(() => (current.locale = 'ne'));

  it('adds the Bikram Sambat date in the Nepali interface', () => {
    current.locale = 'ne';
    expect(displayDate('2024-01-15')).toBe('२०२४-०१-१५ (१ माघ २०८०)');
    expect(displayDate('2024-01-15T22:10:00Z')).toBe('२०२४-०१-१५ (१ माघ २०८०)');
  });

  it('shows only the English date outside the table', () => {
    current.locale = 'ne';
    expect(displayDate('2035-06-01')).toBe('२०३५-०६-०१');
  });

  it('leaves the English interface as it was', () => {
    current.locale = 'en';
    expect(displayDate('2024-01-15')).toBe('2024-01-15');
  });
});
