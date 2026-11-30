//! Roman typing (task 1b-05): type `prabhu`, get प्रभु.
//!
//! The editor converts each word when it is finished (at a space or a new
//! line). The scheme is the usual phonetic one for Nepali, with capitals
//! for the sounds English does not tell apart:
//!
//! | Type | Get | Type | Get |
//! |---|---|---|---|
//! | `a` `aa` | अ आ (ा) | `T` `Th` `D` `Dh` `N` | ट ठ ड ढ ण |
//! | `i` `ii`/`ee` | इ ई | `t` `th` `d` `dh` `n` | त थ द ध न |
//! | `u` `uu`/`oo` | उ ऊ | `ch` `chh` | च छ |
//! | `e` `ai` `o` `au` | ए ऐ ओ औ | `sh` `Sh` `s` | श ष स |
//! | `R` | ऋ (ृ) | `ksh`/`x` `gy` | क्ष ज्ञ |
//! | `M` `~` `H` | ं ँ ः | `w`/`v`, `f`/`ph` | व, फ |
//! | `NG` `NY` | ङ ञ | `|` | । |
//!
//! Two consonants together are joined (`pr` → प्र). A word that ends in a
//! consonant keeps its plain form (`raam` → राम), as Nepali is read.

/// Consonants, longest spellings first so `chh` wins over `ch` over `c`.
const CONSONANTS: &[(&str, &str)] = &[
    ("ksh", "क्ष"),
    ("chh", "छ"),
    ("shh", "ष"),
    ("kh", "ख"),
    ("gh", "घ"),
    ("gy", "ज्ञ"),
    ("ch", "च"),
    ("jh", "झ"),
    ("Th", "ठ"),
    ("Dh", "ढ"),
    ("th", "थ"),
    ("dh", "ध"),
    ("ph", "फ"),
    ("bh", "भ"),
    ("Sh", "ष"),
    ("sh", "श"),
    ("NG", "ङ"),
    ("NY", "ञ"),
    ("k", "क"),
    ("g", "ग"),
    ("j", "ज"),
    ("T", "ट"),
    ("D", "ड"),
    ("N", "ण"),
    ("t", "त"),
    ("d", "द"),
    ("n", "न"),
    ("p", "प"),
    ("f", "फ"),
    ("b", "ब"),
    ("m", "म"),
    ("y", "य"),
    ("r", "र"),
    ("l", "ल"),
    ("w", "व"),
    ("v", "व"),
    ("s", "स"),
    ("h", "ह"),
    ("x", "क्ष"),
    ("z", "ज़"),
    ("q", "क़"),
];

/// Vowels: (spelling, letter on its own, sign after a consonant).
const VOWELS: &[(&str, &str, &str)] = &[
    ("aa", "आ", "ा"),
    ("ai", "ऐ", "ै"),
    ("au", "औ", "ौ"),
    ("ou", "औ", "ौ"),
    ("ii", "ई", "ी"),
    ("ee", "ई", "ी"),
    ("uu", "ऊ", "ू"),
    ("oo", "ऊ", "ू"),
    ("A", "आ", "ा"),
    ("I", "ई", "ी"),
    ("U", "ऊ", "ू"),
    ("R", "ऋ", "ृ"),
    ("a", "अ", ""),
    ("i", "इ", "ि"),
    ("u", "उ", "ु"),
    ("e", "ए", "े"),
    ("o", "ओ", "ो"),
];

const MARKS: &[(&str, &str)] = &[("M", "ं"), ("~", "ँ"), ("H", "ः"), ("|", "।")];

/// Converts one romanized word (or any text) to Devanagari. Characters the
/// scheme does not use (digits, punctuation, Devanagari) are kept.
pub fn devanagari_from_roman(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 3);
    // True right after a consonant that has no vowel yet.
    let mut open_consonant = false;
    let mut rest = text;

    while !rest.is_empty() {
        if let Some((spelling, letter)) = CONSONANTS.iter().find(|(s, _)| rest.starts_with(s)) {
            if open_consonant {
                out.push('्'); // join to the consonant before: प + ् + र = प्र
            }
            out.push_str(letter);
            open_consonant = true;
            rest = &rest[spelling.len()..];
            continue;
        }
        if let Some((spelling, alone, sign)) = VOWELS.iter().find(|(s, _, _)| rest.starts_with(s)) {
            out.push_str(if open_consonant { sign } else { alone });
            open_consonant = false;
            rest = &rest[spelling.len()..];
            continue;
        }
        if let Some((spelling, mark)) = MARKS.iter().find(|(s, _)| rest.starts_with(s)) {
            out.push_str(mark);
            open_consonant = false;
            rest = &rest[spelling.len()..];
            continue;
        }
        // Anything else is copied as it is. `chars().next()` takes one
        // whole character, however many bytes it has.
        let c = rest.chars().next().expect("rest is not empty");
        out.push(c);
        open_consonant = false;
        rest = &rest[c.len_utf8()..];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everyday_words() {
        let cases = [
            ("prabhu", "प्रभु"),
            ("namaste", "नमस्ते"),
            ("yeshuu", "येशू"),
            ("mahimaa", "महिमा"),
            ("aatmaa", "आत्मा"),
            ("shaanti", "शान्ति"),
            ("ram", "रम"),
            ("raam", "राम"),
            ("kRpaa", "कृपा"),
            ("gyaan", "ज्ञान"),
            ("kshamaa", "क्षमा"),
            ("chhaa", "छा"),
            ("saMsaar", "संसार"),
            ("naya~", "नयँ"),
        ];
        for (roman, expected) in cases {
            assert_eq!(devanagari_from_roman(roman), expected, "{roman}");
        }
    }

    #[test]
    fn capitals_for_retroflex_sounds() {
        assert_eq!(devanagari_from_roman("Tika"), "टिक");
        assert_eq!(devanagari_from_roman("DhuNgaa"), "ढुण्गा");
        assert_eq!(devanagari_from_roman("Shat"), "षत");
    }

    #[test]
    fn keeps_everything_else() {
        assert_eq!(devanagari_from_roman("12, प्रभु!"), "12, प्रभु!");
        assert_eq!(devanagari_from_roman("ho|"), "हो।");
        assert_eq!(devanagari_from_roman(""), "");
    }
}
