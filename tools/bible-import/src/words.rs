//! The word index for Bible keyword search (task 2a-02): `words.json` in
//! each translation's folder. It maps every word to the verses it is in.
//!
//! Words are stored as written (NFC, lower case), not folded: the app
//! folds them with the same function as song search when it loads the
//! index, so the folding rules live in one place only.
//!
//! A verse is a number counted through the whole translation: book by
//! book in manifest order, chapter by chapter, every verse slot counted
//! (also empty ones), starting at 0. `verses` gives each chapter's verse
//! count, which is all the app needs to turn a number back into a
//! reference. Each word's list is sorted and delta-encoded (the first
//! number, then the gaps), which keeps the numbers small and the file
//! well compressed. The list is written as one text, `"3,2,7"`, not a JSON
//! array: a browser reads tens of thousands of short texts much faster
//! than hundreds of thousands of numbers, and the app splits a word's
//! text only when a search needs it.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::BookFile;

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct WordIndex {
    /// Book codes in manifest order.
    pub books: Vec<String>,
    /// For each book, the number of verse slots in each chapter.
    pub verses: Vec<Vec<u32>>,
    /// Word → delta-encoded verse numbers as text, `"3,2,7"`. A BTreeMap
    /// keeps the keys sorted, so the same input always gives the same file.
    pub words: BTreeMap<String, String>,
}

/// Is `c` part of a word? Letters and digits in any script, the Devanagari
/// block (its vowel signs and virama are marks, not letters) except the
/// dandas, and the zero-width joiners used inside Devanagari words.
/// The app's tokenizer (app/src/lib/bible/words.ts) uses the same rule.
pub fn is_word_char(c: char) -> bool {
    c.is_alphanumeric()
        || (('\u{0900}'..='\u{097F}').contains(&c) && c != '\u{0964}' && c != '\u{0965}')
        || c == '\u{200C}'
        || c == '\u{200D}'
}

/// The words of a verse, lower case. One-letter words are left out: they
/// are too common to search for and would only make the file bigger.
///
/// Returning `impl Iterator` lets the caller walk the words without a
/// list being built; the `'_` says the iterator borrows from `text`.
pub fn words(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split(|c: char| !is_word_char(c))
        .filter(|w| w.chars().count() > 1)
        .map(str::to_lowercase)
}

/// Builds the index for a translation's books, in manifest order.
pub fn build_word_index(books: &[BookFile]) -> WordIndex {
    // Word → verse numbers, each added once per verse, in order.
    let mut found: BTreeMap<String, Vec<u32>> = BTreeMap::new();
    let mut verses = Vec::with_capacity(books.len());
    let mut number: u32 = 0;
    for book in books {
        let mut counts = Vec::with_capacity(book.chapters.len());
        for chapter in &book.chapters {
            counts.push(chapter.len() as u32);
            for text in chapter {
                for word in words(text) {
                    let list = found.entry(word).or_default();
                    // Verses arrive in order, so a repeat in this verse is the last entry.
                    if list.last() != Some(&number) {
                        list.push(number);
                    }
                }
                number += 1;
            }
        }
        verses.push(counts);
    }
    let words = found
        .into_iter()
        .map(|(word, list)| (word, delta_encode(&list)))
        .collect();
    WordIndex {
        books: books.iter().map(|b| b.book.clone()).collect(),
        verses,
        words,
    }
}

/// [3, 5, 12] → "3,2,7". The list must be sorted.
fn delta_encode(sorted: &[u32]) -> String {
    let mut previous = 0;
    let gaps: Vec<String> = sorted
        .iter()
        .map(|&n| {
            let gap = n - previous;
            previous = n;
            gap.to_string()
        })
        .collect();
    gaps.join(",")
}

#[cfg(test)]
mod tests {
    use super::*;

    // Invented text only (CLAUDE.md hard rule 10).
    fn book(code: &str, chapters: &[&[&str]]) -> BookFile {
        BookFile {
            book: code.into(),
            chapters: chapters
                .iter()
                .map(|c| c.iter().map(|v| v.to_string()).collect())
                .collect(),
        }
    }

    #[test]
    fn splits_devanagari_and_english_words() {
        let nepali: Vec<_> = words("नमूना पाठ, प्रेमको बाटो। र अर्को॥").collect();
        // The vowel signs and virama stay inside words; dandas and commas split;
        // the one-letter word र is left out.
        assert_eq!(nepali, ["नमूना", "पाठ", "प्रेमको", "बाटो", "अर्को"]);
        let english: Vec<_> = words("Sample Text: the LIGHT, a lamp.").collect();
        assert_eq!(english, ["sample", "text", "the", "light", "lamp"]);
    }

    #[test]
    fn keeps_zero_width_joiners_inside_words() {
        let joined: Vec<_> = words("क्\u{200D}ष नमूना").collect();
        assert_eq!(joined, ["क्\u{200D}ष", "नमूना"]);
    }

    #[test]
    fn indexes_each_verse_once_and_counts_every_slot() {
        let books = [
            book("GEN", &[&["light light day", "", "day"]]),
            book("JHN", &[&["word"], &["light word"]]),
        ];
        let index = build_word_index(&books);
        assert_eq!(index.books, ["GEN", "JHN"]);
        // The empty verse 1:2 still counts, so numbers match verse positions.
        assert_eq!(index.verses, [vec![3], vec![1, 1]]);
        // light: verses 0 and 4 → "0,4"; day: 0 and 2 → "0,2"; word: 3 and 4 → "3,1".
        assert_eq!(index.words["light"], "0,4");
        assert_eq!(index.words["day"], "0,2");
        assert_eq!(index.words["word"], "3,1");
        assert_eq!(index.words.len(), 3);
    }
}
