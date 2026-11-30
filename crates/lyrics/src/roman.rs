//! Romanization: Devanagari Nepali written in plain Latin letters, the way
//! Nepali speakers usually type it ("तपाईंको प्रेम महान छ" → "Tapainko prem
//! mahan chha"). Used for the romanized line under each lyric line when a
//! song has no hand-written `lyricsRoman`, and by the song importer for
//! romanized titles.
//!
//! The rules are simple on purpose. No accents (ā, ś): the line must be
//! easy to read aloud for someone who cannot read Devanagari.
//!
//! - Long and short vowels are written the same: आ and अ are both `a`,
//!   ई and इ are both `i`.
//! - A consonant carries an `a` unless a vowel sign or a virama (्)
//!   follows it. At the end of a word that `a` is dropped (प्रेम → prem),
//!   except in one-letter words (छ → chha) and after a joined consonant
//!   (सत्य → satya, गर्छ → garchha), where Nepali still says it.
//! - Anusvara (ं) is `m` before p, ph, b, bh, m and `n` elsewhere.
//!   Chandrabindu (ँ) is `n` inside a word and dropped at the end of one
//!   (नयाँ → naya).
//! - Everything that is not Devanagari is copied as it is.

/// Romanizes one line or a whole text, line by line. The first letter of
/// every line is a capital, as in a written sentence.
pub fn romanize(text: &str) -> String {
    text.split('\n')
        .map(romanize_line)
        .collect::<Vec<_>>()
        .join("\n")
}

fn romanize_line(line: &str) -> String {
    // Collect the characters once so we can look ahead and behind.
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::with_capacity(line.len());
    // Letters written so far in the current word, to spot one-letter words.
    let mut letters_in_word = 0;

    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];

        if let Some(consonant) = consonant(c) {
            let mut sound = consonant;
            let mut next = i + 1;
            // A nukta (़) changes the sound: ज़ → z, फ़ → f.
            if chars.get(next) == Some(&NUKTA) {
                sound = with_nukta(c).unwrap_or(sound);
                next += 1;
            }
            // ज्ञ is said "gya".
            if c == 'ज' && chars.get(next) == Some(&VIRAMA) && chars.get(next + 1) == Some(&'ञ')
            {
                out.push_str("gy");
                letters_in_word += 1;
                let (vowel, used) = vowel_after(&chars, next + 2, letters_in_word, true);
                out.push_str(&vowel);
                i = next + 2 + used;
                continue;
            }
            out.push_str(sound);
            letters_in_word += 1;
            let after_joined = i > 0 && chars[i - 1] == VIRAMA;
            let (vowel, used) = vowel_after(&chars, next, letters_in_word, after_joined);
            out.push_str(&vowel);
            i = next + used;
            continue;
        }

        if let Some(vowel) = independent_vowel(c) {
            out.push_str(vowel);
            letters_in_word += 1;
            i += 1;
            continue;
        }

        match c {
            ANUSVARA => {
                let labial = chars.get(i + 1).is_some_and(|n| "पफबभम".contains(*n));
                out.push(if labial { 'm' } else { 'n' });
            }
            CHANDRABINDU => {
                if !is_word_end(&chars, i + 1) {
                    out.push('n');
                }
            }
            VISARGA => out.push('h'),
            'ॐ' => out.push_str("om"),
            '।' | '॥' => {
                out.push('.');
                letters_in_word = 0;
            }
            '०'..='९' => {
                let digit = c as u32 - '०' as u32;
                out.push(char::from_digit(digit, 10).unwrap_or(c));
            }
            // A stray mark with no consonant before it: leave it out.
            VIRAMA | NUKTA | '\u{200C}' | '\u{200D}' => {}
            _ if is_vowel_sign(c) => {}
            _ => {
                out.push(c);
                if !is_devanagari(c) {
                    letters_in_word = 0;
                }
            }
        }
        i += 1;
    }

    capitalize_first(&out)
}

/// The vowel heard after a consonant, and how many characters it used.
///
/// `at` is the index just after the consonant (and its nukta).
fn vowel_after(
    chars: &[char],
    at: usize,
    letters_in_word: usize,
    after_joined: bool,
) -> (String, usize) {
    match chars.get(at) {
        Some(&VIRAMA) => (String::new(), 1),
        Some(&sign) if is_vowel_sign(sign) => (vowel_sign(sign).to_string(), 1),
        _ => {
            // The inherent `a`. At the end of a word it is silent, except
            // in a one-letter word or after a joined consonant.
            let silent = is_word_end(chars, at) && letters_in_word > 1 && !after_joined;
            (
                if silent {
                    String::new()
                } else {
                    "a".to_string()
                },
                0,
            )
        }
    }
}

/// True when no more letters of this word follow position `at`. Marks
/// that belong to the last letter (anusvara, chandrabindu, visarga) do
/// not count as more letters.
fn is_word_end(chars: &[char], at: usize) -> bool {
    let mut j = at;
    while let Some(&c) = chars.get(j) {
        if matches!(c, ANUSVARA | CHANDRABINDU | VISARGA) {
            j += 1;
            continue;
        }
        return !(consonant(c).is_some() || independent_vowel(c).is_some());
    }
    true
}

fn capitalize_first(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

const VIRAMA: char = '\u{094D}';
const NUKTA: char = '\u{093C}';
const ANUSVARA: char = '\u{0902}';
const CHANDRABINDU: char = '\u{0901}';
const VISARGA: char = '\u{0903}';

fn is_devanagari(c: char) -> bool {
    ('\u{0900}'..='\u{097F}').contains(&c)
}

fn consonant(c: char) -> Option<&'static str> {
    Some(match c {
        'क' => "k",
        'ख' => "kh",
        'ग' => "g",
        'घ' => "gh",
        'ङ' => "ng",
        'च' => "ch",
        'छ' => "chh",
        'ज' => "j",
        'झ' => "jh",
        'ञ' => "n",
        'ट' => "t",
        'ठ' => "th",
        'ड' => "d",
        'ढ' => "dh",
        'ण' => "n",
        'त' => "t",
        'थ' => "th",
        'द' => "d",
        'ध' => "dh",
        'न' => "n",
        'प' => "p",
        'फ' => "ph",
        'ब' => "b",
        'भ' => "bh",
        'म' => "m",
        'य' => "y",
        'र' => "r",
        'ल' => "l",
        'व' => "w",
        'श' => "sh",
        'ष' => "sh",
        'स' => "s",
        'ह' => "h",
        // Precomposed nukta letters. NFC splits these into letter + nukta
        // (handled by `with_nukta`), but text that skipped NFC may have them.
        '\u{0958}' => "q",
        '\u{0959}' => "kh",
        '\u{095A}' => "g",
        '\u{095B}' => "z",
        '\u{095C}' => "r",
        '\u{095D}' => "rh",
        '\u{095E}' => "f",
        '\u{095F}' => "y",
        _ => return None,
    })
}

fn with_nukta(c: char) -> Option<&'static str> {
    Some(match c {
        'क' => "q",
        'ज' => "z",
        'ड' => "r",
        'ढ' => "rh",
        'फ' => "f",
        _ => return None,
    })
}

fn independent_vowel(c: char) -> Option<&'static str> {
    Some(match c {
        'अ' | 'आ' => "a",
        'इ' | 'ई' => "i",
        'उ' | 'ऊ' => "u",
        'ऋ' => "ri",
        'ए' | 'ऍ' => "e",
        'ऐ' => "ai",
        'ओ' | 'ऑ' => "o",
        'औ' => "au",
        _ => return None,
    })
}

fn is_vowel_sign(c: char) -> bool {
    ('\u{093E}'..='\u{094C}').contains(&c) || c == '\u{0962}' || c == '\u{0963}'
}

fn vowel_sign(c: char) -> &'static str {
    match c {
        'ा' => "a",
        'ि' | 'ी' => "i",
        'ु' | 'ू' => "u",
        'ृ' | 'ॄ' => "ri",
        'े' | 'ॅ' => "e",
        'ै' => "ai",
        'ो' | 'ॉ' => "o",
        'ौ' => "au",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Invented sample lines only (CLAUDE.md hard rule 10).

    #[test]
    fn common_words() {
        let cases = [
            ("तपाईंको प्रेम महान छ", "Tapainko prem mahan chha"),
            ("हरेक बिहान नयाँ छ", "Harek bihan naya chha"),
            ("मेरो साथ", "Mero sath"),
            ("करुणा", "Karuna"),
            ("येशू", "Yeshu"),
            ("आउँछु", "Aunchhu"),
            ("संसार", "Sansar"),
            ("सम्बन्ध", "Sambandha"),
        ];
        for (input, expected) in cases {
            assert_eq!(romanize(input), expected, "{input}");
        }
    }

    #[test]
    fn inherent_a_is_kept_after_joined_consonants_and_in_one_letter_words() {
        assert_eq!(romanize("सत्य"), "Satya");
        assert_eq!(romanize("गर्छ"), "Garchha");
        assert_eq!(romanize("हुनुहुन्छ"), "Hunuhunchha");
        assert_eq!(romanize("ख्रीष्ट"), "Khrishta");
        assert_eq!(romanize("म र छ"), "Ma ra chha");
    }

    #[test]
    fn special_letters() {
        assert_eq!(romanize("ज्ञान"), "Gyan");
        assert_eq!(romanize("क्षमा"), "Kshama");
        assert_eq!(romanize("ज\u{093C}मिन"), "Zamin"); // ज + nukta
        assert_eq!(romanize("\u{095B}मिन"), "Zamin"); // precomposed ज़
        assert_eq!(romanize("दुःख"), "Duhkh");
    }

    #[test]
    fn punctuation_digits_and_latin_pass_through() {
        assert_eq!(romanize("गीत १२।"), "Git 12.");
        assert_eq!(romanize("Hallelujah, हल्लेलूयाह!"), "Hallelujah, halleluyah!");
        assert_eq!(romanize(""), "");
    }

    #[test]
    fn each_line_starts_with_a_capital() {
        assert_eq!(romanize("मेरो साथ\nनयाँ गीत"), "Mero sath\nNaya git");
    }
}
