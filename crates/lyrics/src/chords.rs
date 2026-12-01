//! Chords written inline in ChordPro style (task 2c-01):
//! `[G]Amazing [D/F#]grace`. A bracket is a chord only when it holds a
//! chord name; any other bracket (`[Chorus]`, `[x2]`) stays text.
//!
//! The parser takes chords out of each line, so slides and search see
//! chord-free text, and keeps them beside it for the stage screen.
//! Transposing by semitones is here too, for the stage screen and printed
//! sheets.

/// One chord on a line: where it falls in the chord-free text (a count of
/// characters, not bytes) and its name.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct ChordAt {
    pub at: usize,
    pub chord: String,
}

/// The letters that may follow a root in a chord name: `m`, `maj`, `min`,
/// `dim`, `aug`, `sus`, `add`, `M`, digits, `+`, `-`, `#`, `b`, and
/// brackets (`7(b9)`). A word like "Chorus" or "Bridge" has other letters,
/// so it is not a chord.
const QUALITY: &str = "majinsdugM0123456789+-#b()";

/// `G`, `Bb`, `F#` and the rest of the string, or None.
fn split_root(text: &str) -> Option<(&str, &str)> {
    let first = text.chars().next()?;
    if !('A'..='G').contains(&first) {
        return None;
    }
    let len = match text[1..].chars().next() {
        Some('#' | 'b') => 2,
        _ => 1,
    };
    Some(text.split_at(len))
}

/// Is `text` (what is inside the brackets) a chord name?
pub fn is_chord(text: &str) -> bool {
    if text.is_empty() || text.len() > 16 {
        return false;
    }
    let (main, bass) = match text.split_once('/') {
        Some((main, bass)) => (main, Some(bass)),
        None => (text, None),
    };
    let Some((_, quality)) = split_root(main) else {
        return false;
    };
    if !quality.chars().all(|c| QUALITY.contains(c)) {
        return false;
    }
    match bass {
        None => true,
        Some(bass) => split_root(bass).is_some_and(|(_, rest)| rest.is_empty()),
    }
}

/// A line's chord-free text and its chords. Brackets that are not chords
/// stay in the text. Spaces left at the ends are trimmed, and chord
/// positions are kept within the trimmed text.
pub fn split_chords(line: &str) -> (String, Vec<ChordAt>) {
    let mut text = String::with_capacity(line.len());
    let mut chords = Vec::new();
    let mut rest = line;
    while let Some(open) = rest.find('[') {
        let Some(close) = rest[open..].find(']') else {
            break;
        };
        let inside = &rest[open + 1..open + close];
        text.push_str(&rest[..open]);
        if is_chord(inside) {
            chords.push(ChordAt {
                at: text.chars().count(),
                chord: inside.to_string(),
            });
        } else {
            text.push_str(&rest[open..=open + close]);
        }
        rest = &rest[open + close + 1..];
    }
    text.push_str(rest);

    // Trim, and move the chords with the text.
    let leading = text.chars().take_while(|c| c.is_whitespace()).count();
    let trimmed = text.trim().to_string();
    let length = trimmed.chars().count();
    for chord in &mut chords {
        chord.at = chord.at.saturating_sub(leading).min(length);
    }
    (trimmed, chords)
}

/// `text` with `change` applied to everything outside its chords, line by
/// line; the chords themselves are kept as written. For converting legacy
/// Preeti text, which would otherwise garble a chord such as `[Am]`.
///
/// `impl Fn(&str) -> String` takes any function or closure that turns a
/// piece of text into new text.
pub fn map_outside_chords(text: &str, change: impl Fn(&str) -> String) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('[') {
        let Some(close) = rest[open..].find(']') else {
            break;
        };
        let inside = &rest[open + 1..open + close];
        if is_chord(inside) {
            out.push_str(&change(&rest[..open]));
            out.push_str(&rest[open..=open + close]);
        } else {
            // Not a chord: it is text, so it is changed with what comes before.
            out.push_str(&change(&rest[..=open + close]));
        }
        rest = &rest[open + close + 1..];
    }
    out.push_str(&change(rest));
    out
}

/// Does the line have a chord in it? Cheaper than splitting.
pub fn has_chords(line: &str) -> bool {
    !split_chords(line).1.is_empty()
}

/// The line with its chords taken out (the text the projector shows).
pub fn strip_chords(line: &str) -> String {
    split_chords(line).0
}

const SHARPS: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];
const FLATS: [&str; 12] = [
    "C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B",
];

/// The semitone of a root (`C` = 0 ... `B` = 11), or None.
fn semitone(root: &str) -> Option<usize> {
    SHARPS
        .iter()
        .position(|r| *r == root)
        .or_else(|| FLATS.iter().position(|r| *r == root))
        .or(match root {
            // Rare spellings that are still a note.
            "Cb" => Some(11),
            "Fb" => Some(4),
            "E#" => Some(5),
            "B#" => Some(0),
            _ => None,
        })
}

fn shift_root(root: &str, steps: i32, flats: bool) -> String {
    match semitone(root) {
        Some(n) => {
            let to = (n as i32 + steps).rem_euclid(12) as usize;
            (if flats { FLATS[to] } else { SHARPS[to] }).to_string()
        }
        None => root.to_string(),
    }
}

/// Keys usually written with flats; their chords are spelled with flats.
/// F# (six sharps) is used rather than Gb (six flats), as songbooks usually do.
pub fn prefers_flats(key: &str) -> bool {
    matches!(
        key,
        "F" | "Bb" | "Eb" | "Ab" | "Db" | "Dm" | "Gm" | "Cm" | "Fm" | "Bbm" | "Ebm"
    )
}

/// A chord moved by `steps` semitones, root and bass, spelled with flats
/// or sharps. Anything that is not a chord comes back unchanged.
pub fn transpose_chord(chord: &str, steps: i32, flats: bool) -> String {
    if !is_chord(chord) {
        return chord.to_string();
    }
    let (main, bass) = match chord.split_once('/') {
        Some((main, bass)) => (main, Some(bass)),
        None => (chord, None),
    };
    let Some((root, quality)) = split_root(main) else {
        return chord.to_string();
    };
    let mut out = shift_root(root, steps, flats) + quality;
    if let Some(bass) = bass {
        out.push('/');
        out.push_str(&shift_root(bass, steps, flats));
    }
    out
}

/// Is `key` a key the song rules accept: a root, an optional `#` or `b`,
/// and `m` for minor?
pub fn is_key(key: &str) -> bool {
    split_root(key)
        .is_some_and(|(root, rest)| semitone(root).is_some() && (rest.is_empty() || rest == "m"))
}

/// A key moved by `steps` semitones, spelled the usual way for the new
/// key (`G` + 3 = `Bb`, not `A#`).
pub fn transpose_key(key: &str, steps: i32) -> String {
    let Some((root, minor)) = split_root(key) else {
        return key.to_string();
    };
    let sharp = shift_root(root, steps, false) + minor;
    let flat = shift_root(root, steps, true) + minor;
    if sharp == flat || prefers_flats(&flat) {
        flat
    } else {
        sharp
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(at: usize, chord: &str) -> ChordAt {
        ChordAt {
            at,
            chord: chord.into(),
        }
    }

    #[test]
    fn knows_a_chord_from_a_word() {
        for chord in [
            "G", "Am", "Bb", "F#m7b5", "Dsus4", "Cmaj7", "C/E", "Bbmaj7/D", "E7(b9)", "Gadd9",
            "Ebm", "A+",
        ] {
            assert!(is_chord(chord), "{chord}");
        }
        for word in [
            "", "Chorus", "Bridge", "x2", "H", "g", "Am/X", "C/Em", "Verse 1", "Gm7 ",
        ] {
            assert!(!is_chord(word), "{word}");
        }
    }

    #[test]
    fn takes_chords_out_of_a_line_and_keeps_their_places() {
        let (text, chords) = split_chords("[G]Amazing [D/F#]grace how [Em]sweet");
        assert_eq!(text, "Amazing grace how sweet");
        assert_eq!(chords, [at(0, "G"), at(8, "D/F#"), at(18, "Em")]);
    }

    #[test]
    fn counts_devanagari_letters_not_bytes() {
        let (text, chords) = split_chords("[G]नमूना [C]पङ्क्ति");
        assert_eq!(text, "नमूना पङ्क्ति");
        assert_eq!(chords, [at(0, "G"), at("नमूना ".chars().count(), "C")]);
    }

    #[test]
    fn leaves_other_brackets_alone() {
        assert_eq!(
            split_chords("Sing it again [x2]"),
            ("Sing it again [x2]".into(), vec![])
        );
        assert_eq!(
            split_chords("An [open bracket"),
            ("An [open bracket".into(), vec![])
        );
        assert_eq!(strip_chords("[Am]Line [Chorus]"), "Line [Chorus]");
    }

    #[test]
    fn trims_and_keeps_end_chords_on_the_text() {
        let (text, chords) = split_chords("  [G] Word [C]  ");
        assert_eq!(text, "Word");
        assert_eq!(chords, [at(0, "G"), at(4, "C")]);
        let (text, chords) = split_chords("[G] [C] [D]");
        assert_eq!(text, "");
        assert_eq!(chords.len(), 3);
        assert!(has_chords("[G] [C]"));
        assert!(!has_chords("No chords here"));
    }

    #[test]
    fn changes_only_the_text_outside_chords() {
        let upper = |t: &str| t.to_uppercase();
        assert_eq!(
            map_outside_chords("[Am]one [C]two\nthree", upper),
            "[Am]ONE [C]TWO\nTHREE"
        );
        assert_eq!(
            map_outside_chords("[x2] and [Chorus]", upper),
            "[X2] AND [CHORUS]"
        );
        assert_eq!(map_outside_chords("", upper), "");
    }

    #[test]
    fn transposes_roots_and_basses() {
        assert_eq!(transpose_chord("G", 2, false), "A");
        assert_eq!(transpose_chord("F#m7", 1, false), "Gm7");
        assert_eq!(transpose_chord("C/E", 3, true), "Eb/G");
        assert_eq!(transpose_chord("Bb", -1, true), "A");
        assert_eq!(transpose_chord("E", 12, false), "E");
        assert_eq!(transpose_chord("Chorus", 2, false), "Chorus");
    }

    #[test]
    fn keys_move_with_their_usual_spelling() {
        assert_eq!(transpose_key("G", 3), "Bb");
        assert_eq!(transpose_key("C", 1), "Db");
        assert_eq!(transpose_key("D", 1), "Eb");
        assert_eq!(transpose_key("E", 2), "F#");
        assert_eq!(transpose_key("Em", 1), "Fm");
        assert_eq!(transpose_key("A", -2), "G");
        assert!(prefers_flats("Bb") && !prefers_flats("A"));
    }

    #[test]
    fn checks_keys() {
        for key in ["G", "Bb", "F#", "Am", "C#m", "Ebm"] {
            assert!(is_key(key), "{key}");
        }
        for not_a_key in ["", "H", "Gmaj7", "Bbb", "C/E", "g"] {
            assert!(!is_key(not_a_key), "{not_a_key}");
        }
    }
}
