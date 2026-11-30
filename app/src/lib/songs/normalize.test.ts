import { describe, expect, it } from 'vitest';
import { hasDevanagari, latinDigits, looseDevanagari, looseRoman } from './normalize';

describe('looseRoman', () => {
  it('lower-cases and removes punctuation and accents', () => {
    expect(looseRoman('  Prabhu, Mero!  ')).toBe('prabhu mero');
    expect(looseRoman('Prabhū')).toBe('prabhu');
  });

  it('treats common spelling variants as equal', () => {
    expect(looseRoman('chhori')).toBe(looseRoman('chori'));
    expect(looseRoman('yeshu')).toBe(looseRoman('yesu'));
    expect(looseRoman('naam')).toBe(looseRoman('nam'));
    expect(looseRoman('prabhoo')).toBe(looseRoman('prabho'));
    expect(looseRoman('bhagawan')).toBe(looseRoman('bhagavan'));
    expect(looseRoman('halleluyah')).toBe(looseRoman('haleluya'));
    expect(looseRoman('sachcha')).toBe(looseRoman('sacha'));
  });

  it('keeps sounds that really differ apart', () => {
    expect(looseRoman('prem')).not.toBe(looseRoman('prim'));
    expect(looseRoman('raja')).not.toBe(looseRoman('raj'));
  });
});

describe('looseDevanagari', () => {
  it('treats long and short vowel signs as equal', () => {
    expect(looseDevanagari('मीठो')).toBe(looseDevanagari('मिठो'));
    expect(looseDevanagari('येशू')).toBe(looseDevanagari('येशु'));
    expect(looseDevanagari('ईश्वर')).toBe(looseDevanagari('इश्वर'));
  });

  it('treats chandrabindu and anusvara as equal', () => {
    expect(looseDevanagari('गाउँ')).toBe(looseDevanagari('गाउं'));
  });

  it('drops zero-width joiners and punctuation', () => {
    expect(looseDevanagari('प्रभु‍।  मेरो,')).toBe('प्रभु मेरो');
  });

  it('turns Devanagari digits into Latin digits', () => {
    expect(looseDevanagari('पद १२')).toBe('पद 12');
  });
});

describe('helpers', () => {
  it('latinDigits', () => {
    expect(latinDigits('१२३')).toBe('123');
    expect(latinDigits('45')).toBe('45');
  });

  it('hasDevanagari', () => {
    expect(hasDevanagari('प्रभु')).toBe(true);
    expect(hasDevanagari('prabhu')).toBe(false);
  });
});
