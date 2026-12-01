import { describe, expect, it } from 'vitest';
import { looseDevanagari } from '../songs/normalize';
import { WordIndex, foldWord, markWords, queryTerms, type WordIndexFile } from './words';

// Invented text only (CLAUDE.md hard rule 10).

// The same small Bible as the importer's test (tools/bible-import/src/words.rs):
// GEN 1: "light light day", "", "day"; JHN 1: "word"; JHN 2: "light word".
const english: WordIndexFile = {
  books: ['GEN', 'JHN'],
  verses: [[3], [1, 1]],
  words: { light: '0,4', day: '0,2', word: '3,1' },
};

describe('word index', () => {
  const index = new WordIndex(english);

  it('finds the verses with every term, in Bible order', () => {
    expect(index.search(['light'], 10)).toEqual([0, 4]);
    expect(index.search(['light', 'word'], 10)).toEqual([4]);
    expect(index.search(['light', 'missing'], 10)).toEqual([]);
    expect(index.search([], 10)).toEqual([]);
  });

  it('matches words by their start', () => {
    expect(index.search(['li'], 10)).toEqual([0, 4]);
    expect(index.search(['wo', 'da'], 10)).toEqual([]);
  });

  it('stops at the limit', () => {
    expect(index.search(['light'], 1)).toEqual([0]);
  });

  it('turns verse numbers back into places, empty verse slots included', () => {
    expect(index.place(0)).toEqual({ book: 'GEN', chapter: 1, verse: 1 });
    expect(index.place(2)).toEqual({ book: 'GEN', chapter: 1, verse: 3 });
    expect(index.place(3)).toEqual({ book: 'JHN', chapter: 1, verse: 1 });
    expect(index.place(4)).toEqual({ book: 'JHN', chapter: 2, verse: 1 });
    expect(index.place(5)).toBeNull();
    expect(index.place(-1)).toBeNull();
  });
});

describe('folding, as in song search', () => {
  it('makes long and short vowel signs and chandrabindu equal', () => {
    expect(foldWord('नमूना')).toBe(foldWord('नमुना'));
    expect(foldWord('दीप')).toBe(foldWord('दिप'));
    expect(foldWord('हाँस')).toBe(foldWord('हांस'));
    expect(foldWord('LIGHT')).toBe('light');
  });

  it('folds a word exactly as looseDevanagari does (song search)', () => {
    // Random words from the Devanagari block, joiners, digits, and Latin letters.
    const pool = [
      ...Array.from({ length: 0x80 }, (_, i) => String.fromCharCode(0x0900 + i)),
      '\u200C', '\u200D', 'a', 'Z', '7', 'é',
    ];
    let seed = 1;
    const random = () => (seed = (seed * 48271) % 2147483647) / 2147483647;
    for (let n = 0; n < 2000; n++) {
      const length = 1 + Math.floor(random() * 6);
      // Start with a Devanagari letter, as the words in the index do.
      let word = String.fromCharCode(0x0915 + Math.floor(random() * 0x24));
      for (let i = 1; i < length; i++) word += pool[Math.floor(random() * pool.length)];
      expect(foldWord(word), JSON.stringify(word)).toBe(looseDevanagari(word).replace(/ /g, ''));
    }
  });

  it('merges spellings that fold to the same word', () => {
    const nepali: WordIndexFile = {
      books: ['JHN'],
      verses: [[3]],
      // नमूना in verse 0, नमुना in verses 1 and 2.
      words: { नमूना: '0', नमुना: '1,1' },
    };
    expect(new WordIndex(nepali).search(queryTerms('नमूना'), 10)).toEqual([0, 1, 2]);
  });

  it('splits a search into words and drops one-letter ones', () => {
    expect(queryTerms('प्रेम र  बाटो।')).toEqual([foldWord('प्रेम'), foldWord('बाटो')]);
    expect(queryTerms('a Lamp, the lamp')).toEqual(['lamp', 'the']);
    expect(queryTerms('  ')).toEqual([]);
  });

  it('finds a word with a postposition joined to it', () => {
    const nepali: WordIndexFile = { books: ['JHN'], verses: [[2]], words: { प्रेमको: '0', बाटो: '1' } };
    expect(new WordIndex(nepali).search(queryTerms('प्रेम'), 10)).toEqual([0]);
  });
});

describe('markWords', () => {
  it('marks the words that start with a term and keeps the rest as is', () => {
    expect(markWords('The light, and the Lights.', ['light'])).toEqual([
      { text: 'The ', mark: false },
      { text: 'light', mark: true },
      { text: ', and the ', mark: false },
      { text: 'Lights', mark: true },
      { text: '.', mark: false },
    ]);
  });

  it('marks Devanagari words whole, vowel signs included', () => {
    const pieces = markWords('नमूना पाठ, प्रेमको बाटो।', queryTerms('प्रेम'));
    expect(pieces).toEqual([
      { text: 'नमूना पाठ, ', mark: false },
      { text: 'प्रेमको', mark: true },
      { text: ' बाटो।', mark: false },
    ]);
  });

  it('gives back the whole text unmarked when nothing matches', () => {
    expect(markWords('one two', ['three'])).toEqual([{ text: 'one two', mark: false }]);
  });
});
