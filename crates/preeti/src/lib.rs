//! Preeti to Unicode.
//!
//! Preeti is an old Nepali font that draws Devanagari shapes in place of
//! Latin letters: the text is really `k|e'`, shown as प्रभु. Copy it out of
//! an old document and the Latin letters come with it. The app never
//! stores such text (CLAUDE.md hard rule 2); this converts it.
//!
//! Conversion has two steps:
//! 1. Each Preeti character becomes its Devanagari letter or sign (a table).
//! 2. A few signs are moved, because Preeti stores them in the order they
//!    are drawn, not the order they are spoken:
//!    - ि (short i) is typed before its consonant; Unicode puts it after.
//!    - र् as a reph (the hook above) is typed after its syllable; Unicode
//!      puts it before.
//!    - Some letters are typed as "half letter + ा" (`if` for ष); that pair
//!      is one full letter.
//!    - Vowels made of two pieces are joined (अ + ा = आ, ा + े = ो).

/// Converts Preeti-encoded text to Unicode Devanagari. Text that is not
/// Preeti (English words, numbers) is converted too, so call this only on
/// text known or detected to be Preeti (see [`looks_like_preeti`]).
pub fn convert(text: &str) -> String {
    let mut mapped = String::with_capacity(text.len() * 3);
    for c in text.chars() {
        match map_char(c) {
            Some(devanagari) => mapped.push_str(devanagari),
            // Windows line ends: keep only the \n.
            None if c == '\r' => {}
            // Spaces, new lines, and anything Preeti does not use stay as they are.
            None => mapped.push(c),
        }
    }
    reorder(&mapped)
}

/// Stands for a reph (the `{` key) until it is moved into place. A private
/// use character, so it can never be confused with a real र्.
const REPH: char = '\u{E000}';

/// The Devanagari for one Preeti character, or None if it has no meaning
/// in Preeti and should be kept as it is.
fn map_char(c: char) -> Option<&'static str> {
    // `match` on a char compiles to a fast lookup. Letters, then signs.
    Some(match c {
        'a' => "ब",
        'b' => "द",
        'c' => "अ",
        'd' => "म",
        'e' => "भ",
        'f' => "ा",
        'g' => "न",
        'h' => "ज",
        'i' => "ष्",
        'j' => "व",
        'k' => "प",
        'l' => "ि",
        'm' => "ः",
        'n' => "ल",
        'o' => "य",
        'p' => "उ",
        'q' => "त्र",
        'r' => "च",
        's' => "क",
        't' => "त",
        'u' => "ग",
        'v' => "ख",
        'w' => "ध",
        'x' => "ह",
        'y' => "थ",
        'z' => "श",
        'A' => "ब्",
        'B' => "द्य",
        'C' => "ऋ",
        'D' => "म्",
        'E' => "भ्",
        'F' => "ँ",
        'G' => "न्",
        'H' => "ज्",
        'I' => "क्ष्",
        'J' => "व्",
        'K' => "प्",
        'L' => "ी",
        'M' => "ड्ड",
        'N' => "ल्",
        'O' => "इ",
        'P' => "ए",
        'Q' => "त्त",
        'R' => "च्",
        'S' => "क्",
        'T' => "त्",
        'U' => "ग्",
        'V' => "ख्",
        'W' => "ध्",
        'X' => "ह्",
        'Y' => "थ्",
        'Z' => "श्",
        '0' => "०",
        '1' => "१",
        '2' => "२",
        '3' => "३",
        '4' => "४",
        '5' => "५",
        '6' => "६",
        '7' => "७",
        '8' => "८",
        '9' => "९",
        '!' => "ज्ञ",
        '@' => "द्द",
        '#' => "घ",
        '$' => "द्ध",
        '%' => "छ",
        '^' => "ट",
        '&' => "ठ",
        '*' => "ड",
        '(' => "ढ",
        ')' => "ण्",
        '-' => "(",
        '_' => ")",
        '+' => "ं",
        '=' => ".",
        '[' => "ृ",
        ']' => "े",
        '{' => "\u{E000}",
        '}' => "ै",
        '\\' => "्",
        '|' => "्र",
        ';' => "स",
        ':' => "स्",
        '\'' => "ु",
        '"' => "ू",
        '<' => "?",
        '>' => "श्र",
        '.' => "।",
        '/' => "र",
        '?' => "रु",
        '`' => "ञ",
        '~' => "ञ्",
        // Characters typed with Alt or AltGr in the Preeti keyboard.
        '¡' => "ज्ञ्",
        '¢' => "द्घ",
        '£' => "घ्",
        '¤' => "झ्",
        '§' => "ट्ट",
        '©' => "र",
        'ª' => "ङ",
        '«' => "्र",
        '®' => "+",
        '°' => "ङ्क",
        '±' => "सं",
        '¶' => "ठ्ठ",
        'º' => "फ्",
        '»' => "्र",
        '¿' => "रू",
        'Å' => "ह्य",
        'Ë' => "ङ्ग",
        'Ì' => "न्न",
        'Í' => "ङ्क",
        'Î' => "ङ्ख",
        'Ø' => "्य",
        'Ù' => ";",
        'Ú' => "ू",
        'Û' => "!",
        'Ý' => "ट्ठ",
        'å' => "द्व",
        'ç' => "ॐ",
        '÷' => "/",
        '˜' => "ऽ",
        '›' => "द्र",
        '‰' => "झ्",
        'ˆ' => "फ्",
        'Œ' => "त्त्",
        'œ' => "त्र्",
        'š' => "घ्",
        '‡' => "ट्ट",
        '†' => "!",
        _ => return None,
    })
}

const VIRAMA: char = '्';
/// Dependent vowel signs and marks that sit on a consonant.
const SIGNS: &str = "ािीुूृेैोौंःँ";

fn reorder(text: &str) -> String {
    // 1. Joined forms that are typed in two pieces. Order matters: "इर्"
    //    must become ई before the reph rule sees its र्.
    let mut s = text
        .replace("्ा", "")
        .replace("इ\u{E000}", "ई")
        .replace("अा", "आ")
        .replace("आे", "ओ")
        .replace("आै", "औ")
        .replace("एे", "ऐ")
        .replace("ाे", "ो")
        .replace("ाै", "ौ");

    // 2. ि goes after its consonant cluster (all half letters and the full one).
    s = move_short_i(&s);

    // 3. A reph goes before the syllable it was typed after.
    move_reph(&s)
}

/// "ि" + cluster → cluster + "ि". A cluster is any number of
/// "consonant + ्" pairs followed by one full consonant.
fn move_short_i(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        // A "let chain": both must hold, and `end` is only bound when they do.
        if chars[i] == 'ि'
            && let Some(end) = cluster_end(&chars, i + 1)
        {
            out.extend(&chars[i + 1..end]);
            out.push('ि');
            i = end;
            continue;
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

/// The index just after the consonant cluster that starts at `start`, if
/// one does: (consonant ्)* consonant [nukta].
fn cluster_end(chars: &[char], start: usize) -> Option<usize> {
    let mut i = start;
    loop {
        let c = *chars.get(i)?;
        if !is_consonant(c) {
            return None;
        }
        i += 1;
        if chars.get(i) == Some(&'़') {
            i += 1;
        }
        if chars.get(i) == Some(&VIRAMA) && chars.get(i + 1).is_some_and(|&n| is_consonant(n)) {
            i += 1;
            continue;
        }
        return Some(i);
    }
}

/// syllable + reph → "र्" + syllable, where the syllable is a consonant
/// cluster with its vowel signs, or an independent vowel. A reph with no
/// syllable before it (a typing slip) becomes a plain र्.
fn move_reph(text: &str) -> String {
    let mut out: Vec<char> = Vec::with_capacity(text.len());
    for c in text.chars() {
        if c != REPH {
            out.push(c);
            continue;
        }
        let at = syllable_start(&out).unwrap_or(out.len());
        out.splice(at..at, ['र', VIRAMA]);
    }
    out.into_iter().collect()
}

/// Where the syllable that ends at the end of `before` starts.
fn syllable_start(before: &[char]) -> Option<usize> {
    let mut i = before.len();
    // Vowel signs at the end.
    while i > 0 && SIGNS.contains(before[i - 1]) {
        i -= 1;
    }
    if i == 0 {
        return None;
    }
    let last = before[i - 1];
    if !(is_consonant(last) || is_vowel(last)) {
        return None;
    }
    i -= 1;
    // Half letters joined before it: "consonant ्" pairs.
    while i >= 2 && before[i - 1] == VIRAMA && is_consonant(before[i - 2]) {
        i -= 2;
    }
    Some(i)
}

fn is_consonant(c: char) -> bool {
    ('\u{0915}'..='\u{0939}').contains(&c) || ('\u{0958}'..='\u{095F}').contains(&c)
}

fn is_vowel(c: char) -> bool {
    ('अ'..='औ').contains(&c)
}

/// Does this look like Preeti text rather than English or Unicode Nepali?
///
/// Preeti text has no Devanagari and is full of characters English rarely
/// uses inside words: `f` and `]` as vowel signs, `{` `|` `'` mid-word.
/// The check counts letters that only make sense as Preeti and the words
/// that contain them.
pub fn looks_like_preeti(text: &str) -> bool {
    if text.chars().any(|c| ('\u{0900}'..='\u{097F}').contains(&c)) {
        return false;
    }
    // Words with at least one letter (skip lone punctuation and numbers).
    let words: Vec<&str> = text
        .split_whitespace()
        .filter(|w| w.chars().any(|c| c.is_ascii_alphabetic()))
        .collect();
    if words.is_empty() {
        return false;
    }
    // In Preeti these are everyday vowel signs and letters (] = े, { = reph,
    // | = ्र, ; = स, / = र, + = ं, [ = ृ, \ = ्). English words almost
    // never contain them.
    let preeti_word = |w: &str| w.chars().any(|c| "]}{|\\[;/+".contains(c));
    let count = words.iter().filter(|w| preeti_word(w)).count();
    // A quarter of the words is far above what English text ever has
    // (an occasional "and/or"), and far below what any Preeti line has.
    count * 4 >= words.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Invented words and phrases only (CLAUDE.md hard rule 10). Each
    // Preeti string below is how the word is typed on the Preeti keyboard.

    #[test]
    fn letters_and_signs() {
        assert_eq!(convert("gd:t]"), "नमस्ते");
        assert_eq!(convert("k|e'"), "प्रभु");
        assert_eq!(convert("d]/f]"), "मेरो");
        assert_eq!(convert("cfdf"), "आमा");
        assert_eq!(convert("cf]v/"), "ओखर");
    }

    #[test]
    fn short_i_moves_after_the_whole_cluster() {
        assert_eq!(convert("ls"), "कि");
        assert_eq!(convert("Hof]lt"), "ज्योति");
        assert_eq!(convert("zlSt"), "शक्ति");
    }

    #[test]
    fn reph_moves_before_its_syllable() {
        assert_eq!(convert("wd{"), "धर्म");
        assert_eq!(convert("kj{"), "पर्व");
        // The syllable keeps its vowel sign: व + र्षा.
        assert_eq!(convert("jiff{"), "वर्षा");
        assert_eq!(convert("k\")f{"), "पूर्ण");
        // Followed by more text, the reph still belongs to the syllable before it.
        assert_eq!(convert("wd{ sfo{"), "धर्म कार्य");
    }

    #[test]
    fn two_piece_letters_and_vowels() {
        assert_eq!(convert("if"), "ष");
        assert_eq!(convert("O{Zj/"), "ईश्वर");
        assert_eq!(convert("cfTdf"), "आत्मा");
        assert_eq!(convert("P]gf"), "ऐना");
        assert_eq!(convert(">L"), "श्री");
        assert_eq!(convert(";+;f/"), "संसार");
    }

    #[test]
    fn keeps_what_preeti_does_not_use() {
        assert_eq!(convert("k|e' ×"), "प्रभु ×");
    }

    #[test]
    fn digits_punctuation_and_lines() {
        assert_eq!(convert("! @ ."), "ज्ञ द्द ।");
        assert_eq!(convert("123"), "१२३");
        assert_eq!(convert("k|e'\r\ngd:t]"), "प्रभु\nनमस्ते");
    }

    #[test]
    fn detects_preeti_but_not_english_or_unicode() {
        assert!(looks_like_preeti("k|e' d]/f] Hof]lt x'g'x'G5"));
        assert!(looks_like_preeti("gd:t] ;+;f/"));
        assert!(!looks_like_preeti(
            "Morning light is breaking over every hill"
        ));
        assert!(!looks_like_preeti("प्रभु मेरो ज्योति"));
        assert!(!looks_like_preeti(""));
    }
}
