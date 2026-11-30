//! Recognising section label lines such as `Verse 1`, `C:`, or `पद १`.

/// The kinds of section a song can have. The single-letter code is the
/// OpenLyrics prefix used in section names (`v1`, `c1`, ...).
///
/// `#[derive(...)]` asks the compiler to write common trait implementations
/// for us: `Debug` for `{:?}` printing, `Clone`/`Copy` so the value can be
/// duplicated freely (it is just a small number), `PartialEq`/`Eq` for `==`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionKind {
    Verse,
    Chorus,
    PreChorus,
    Bridge,
    Ending,
    Intro,
}

impl SectionKind {
    /// The OpenLyrics prefix letter.
    pub fn code(self) -> char {
        match self {
            SectionKind::Verse => 'v',
            SectionKind::Chorus => 'c',
            SectionKind::PreChorus => 'p',
            SectionKind::Bridge => 'b',
            SectionKind::Ending => 'e',
            SectionKind::Intro => 'i',
        }
    }
}

/// A recognised label: its kind and its number, if one was written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Label {
    pub kind: SectionKind,
    pub number: Option<u32>,
}

/// Words that name a section, compared after lower-casing.
/// To support another spelling, add it here and add a test.
const WORDS: &[(&str, SectionKind)] = &[
    ("verse", SectionKind::Verse),
    ("v", SectionKind::Verse),
    ("पद", SectionKind::Verse),
    ("chorus", SectionKind::Chorus),
    ("c", SectionKind::Chorus),
    ("कोरस", SectionKind::Chorus),
    ("pre-chorus", SectionKind::PreChorus),
    ("prechorus", SectionKind::PreChorus),
    ("pre chorus", SectionKind::PreChorus),
    ("bridge", SectionKind::Bridge),
    ("b", SectionKind::Bridge),
    ("ending", SectionKind::Ending),
    ("intro", SectionKind::Intro),
];

/// If `line` is only a section label, return it. Otherwise `None`.
///
/// Rules: case is ignored, a trailing colon is ignored, and an optional
/// number in Latin or Devanagari digits may follow, with or without a space
/// (`Verse 2`, `V2`, `पद २`).
///
/// `&str` is a borrowed view of text owned by someone else. The function
/// only reads it, so it does not need to own a copy.
pub fn parse_label(line: &str) -> Option<Label> {
    let text = line.trim().trim_end_matches([':', '：']).trim_end();
    if text.is_empty() {
        return None;
    }

    let (word, number) = split_trailing_number(text);
    let word = word.trim_end().to_lowercase();

    // `iter().find(...)` returns `Option<&(&str, SectionKind)>`; the `?`
    // returns `None` from this function early when nothing matched.
    let &(_, kind) = WORDS.iter().find(|(w, _)| *w == word)?;
    Some(Label { kind, number })
}

/// Split `"Verse 12"` into `("Verse ", Some(12))`. Accepts Latin `0-9`
/// and Devanagari `०-९` digits. Returns `(text, None)` if there is no
/// trailing number.
fn split_trailing_number(text: &str) -> (&str, Option<u32>) {
    let mut value: u32 = 0;
    let mut place: u32 = 1;
    let mut start = text.len();

    // Walk backwards over characters. `char_indices` gives byte positions,
    // which matter because Devanagari characters take 3 bytes each.
    for (index, ch) in text.char_indices().rev() {
        match digit_value(ch) {
            Some(d) => {
                // checked_* returns None on overflow instead of panicking,
                // so an absurdly long number is simply "not a label number".
                let Some(add) = d.checked_mul(place) else {
                    return (text, None);
                };
                let Some(sum) = value.checked_add(add) else {
                    return (text, None);
                };
                value = sum;
                place = place.saturating_mul(10);
                start = index;
            }
            None => break,
        }
    }

    if start == text.len() {
        (text, None)
    } else {
        (&text[..start], Some(value))
    }
}

fn digit_value(ch: char) -> Option<u32> {
    match ch {
        '0'..='9' => Some(ch as u32 - '0' as u32),
        '०'..='९' => Some(ch as u32 - '०' as u32),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn label(kind: SectionKind, number: Option<u32>) -> Option<Label> {
        Some(Label { kind, number })
    }

    #[test]
    fn english_labels() {
        assert_eq!(parse_label("Verse 1"), label(SectionKind::Verse, Some(1)));
        assert_eq!(parse_label("verse 2:"), label(SectionKind::Verse, Some(2)));
        assert_eq!(parse_label("V1"), label(SectionKind::Verse, Some(1)));
        assert_eq!(parse_label("Chorus"), label(SectionKind::Chorus, None));
        assert_eq!(parse_label("C"), label(SectionKind::Chorus, None));
        assert_eq!(parse_label("chorus 2"), label(SectionKind::Chorus, Some(2)));
        assert_eq!(parse_label("Bridge:"), label(SectionKind::Bridge, None));
        assert_eq!(parse_label("B"), label(SectionKind::Bridge, None));
        assert_eq!(
            parse_label("Pre-chorus"),
            label(SectionKind::PreChorus, None)
        );
        assert_eq!(parse_label("Ending"), label(SectionKind::Ending, None));
        assert_eq!(parse_label("Intro"), label(SectionKind::Intro, None));
    }

    #[test]
    fn nepali_labels() {
        assert_eq!(parse_label("पद १"), label(SectionKind::Verse, Some(1)));
        assert_eq!(parse_label("पद १२"), label(SectionKind::Verse, Some(12)));
        assert_eq!(parse_label("पद 3"), label(SectionKind::Verse, Some(3)));
        assert_eq!(parse_label("कोरस"), label(SectionKind::Chorus, None));
        assert_eq!(parse_label("कोरस:"), label(SectionKind::Chorus, None));
    }

    #[test]
    fn surrounding_space_is_ignored() {
        assert_eq!(
            parse_label("  Chorus :  "),
            label(SectionKind::Chorus, None)
        );
    }

    #[test]
    fn lyric_lines_are_not_labels() {
        assert_eq!(parse_label("प्रभु तपाईं महान हुनुहुन्छ"), None);
        assert_eq!(parse_label("Chorus of angels sing"), None);
        assert_eq!(parse_label("Verses"), None);
        assert_eq!(parse_label(""), None);
        assert_eq!(parse_label("123"), None);
    }

    #[test]
    fn huge_numbers_do_not_panic() {
        assert_eq!(parse_label("Verse 99999999999999999999"), None);
    }

    #[test]
    fn codes() {
        assert_eq!(SectionKind::PreChorus.code(), 'p');
        assert_eq!(SectionKind::Verse.code(), 'v');
    }
}
