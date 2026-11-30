//! "Paste and clean up" for the song editor (task 1b-05).
//!
//! Lyrics pasted from a website, a document, or a chat come with stray
//! spaces, tabs, Windows line ends, invisible characters, and too many
//! blank lines. Copied lyrics also often write the chorus out in full every
//! time it is sung. This tidies the text and, when a block of lines repeats
//! and the text has no section labels yet, writes it the way the app wants:
//! each block once, with labels, and the repeats as the song order.

use crate::label::parse_label;

/// The tidied lyrics, and the song order when a repeated chorus was found.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct Cleaned {
    pub text: String,
    /// Section names in sung order (`v1`, `c1`, `v2`, `c1`), or empty when
    /// the text is to be played as written.
    pub order: Vec<String>,
    pub chorus_found: bool,
}

/// Tidies pasted lyrics. `lang` decides the label words (`ne`: पद, कोरस;
/// anything else: Verse, Chorus).
pub fn cleanup(text: &str, lang: &str) -> Cleaned {
    let stanzas = stanzas(&tidy(text));
    let has_labels = stanzas
        .iter()
        .flatten()
        .any(|line| parse_label(line).is_some());
    let chorus = if has_labels {
        None
    } else {
        repeated_block(&stanzas)
    };

    let Some(chorus) = chorus else {
        return Cleaned {
            text: join(&stanzas),
            order: Vec::new(),
            chorus_found: false,
        };
    };

    let nepali = lang == "ne";
    let mut out: Vec<Vec<String>> = Vec::new();
    let mut order = Vec::new();
    let mut verse = 0;
    let mut chorus_written = false;
    for stanza in &stanzas {
        if *stanza == chorus {
            if !chorus_written {
                let label = if nepali { "कोरस" } else { "Chorus" };
                out.push(with_label(label.to_string(), stanza));
                chorus_written = true;
            }
            order.push("c1".to_string());
        } else {
            verse += 1;
            let label = if nepali {
                format!("पद {}", devanagari_digits(verse))
            } else {
                format!("Verse {verse}")
            };
            out.push(with_label(label, stanza));
            order.push(format!("v{verse}"));
        }
    }
    Cleaned {
        text: join(&out),
        order,
        chorus_found: true,
    }
}

/// Line by line: Windows line ends and tabs become plain, invisible
/// characters go (but not the zero-width joiners Devanagari needs), runs
/// of spaces become one, and lines are trimmed.
fn tidy(text: &str) -> String {
    text.replace("\r\n", "\n")
        .replace('\r', "\n")
        .lines()
        .map(|line| {
            let cleaned: String = line
                .chars()
                .filter(|&c| !matches!(c, '\u{200B}' | '\u{FEFF}' | '\u{00AD}'))
                .map(|c| if c == '\t' || c == '\u{00A0}' { ' ' } else { c })
                .collect();
            cleaned
                .split(' ')
                .filter(|w| !w.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Blocks of lines between blank lines.
fn stanzas(text: &str) -> Vec<Vec<String>> {
    let mut out: Vec<Vec<String>> = Vec::new();
    let mut current: Vec<String> = Vec::new();
    for line in text.lines() {
        if line.is_empty() {
            if !current.is_empty() {
                out.push(std::mem::take(&mut current));
            }
        } else {
            current.push(line.to_string());
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

/// The block that repeats most often (at least twice); the first one on a tie.
fn repeated_block(stanzas: &[Vec<String>]) -> Option<Vec<String>> {
    let mut best: Option<(&Vec<String>, usize)> = None;
    for stanza in stanzas {
        let count = stanzas.iter().filter(|s| *s == stanza).count();
        if count >= 2 && best.is_none_or(|(_, n)| count > n) {
            best = Some((stanza, count));
        }
    }
    best.map(|(stanza, _)| stanza.clone())
}

fn with_label(label: String, stanza: &[String]) -> Vec<String> {
    std::iter::once(label)
        .chain(stanza.iter().cloned())
        .collect()
}

/// Stanzas back to text, one blank line between them.
fn join(stanzas: &[Vec<String>]) -> String {
    stanzas
        .iter()
        .map(|s| s.join("\n"))
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn devanagari_digits(n: usize) -> String {
    n.to_string()
        .chars()
        .map(|d| char::from_u32('०' as u32 + d.to_digit(10).unwrap_or(0)).unwrap_or(d))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse;

    // Invented lines only (CLAUDE.md hard rule 10).

    #[test]
    fn tidies_spaces_blank_lines_and_invisible_characters() {
        let messy =
            "\u{FEFF}  पहिलो\tनमूना   पङ्क्ति  \r\nदोस्रो\u{200B} पङ्क्ति\r\n\r\n\r\n\r\nतेस्रो पङ्क्ति\n\n";
        let cleaned = cleanup(messy, "ne");
        assert_eq!(cleaned.text, "पहिलो नमूना पङ्क्ति\nदोस्रो पङ्क्ति\n\nतेस्रो पङ्क्ति");
        assert!(!cleaned.chorus_found);
        assert!(cleaned.order.is_empty());
    }

    #[test]
    fn keeps_zero_width_joiners() {
        let text = "क\u{200D}ष";
        assert_eq!(cleanup(text, "ne").text, text);
    }

    #[test]
    fn finds_a_written_out_chorus() {
        let pasted = "पहिलो पद\nपहिलो पदको अर्को पङ्क्ति\n\nकोरसको पङ्क्ति\nकोरसको अर्को पङ्क्ति\n\nदोस्रो पद\nदोस्रो पदको अर्को पङ्क्ति\n\nकोरसको पङ्क्ति\nकोरसको अर्को पङ्क्ति";
        let cleaned = cleanup(pasted, "ne");
        assert!(cleaned.chorus_found);
        assert_eq!(
            cleaned.text,
            "पद १\nपहिलो पद\nपहिलो पदको अर्को पङ्क्ति\n\nकोरस\nकोरसको पङ्क्ति\nकोरसको अर्को पङ्क्ति\n\nपद २\nदोस्रो पद\nदोस्रो पदको अर्को पङ्क्ति"
        );
        assert_eq!(cleaned.order, ["v1", "c1", "v2", "c1"]);
        // The parser agrees with the names given in the order.
        let names: Vec<String> = parse(&cleaned.text)
            .sections
            .into_iter()
            .map(|s| s.name)
            .collect();
        assert_eq!(names, ["v1", "c1", "v2"]);
    }

    #[test]
    fn english_labels_for_english_songs() {
        let cleaned = cleanup("Line one\n\nThe chorus\n\nLine two\n\nThe chorus", "en");
        assert!(
            cleaned
                .text
                .starts_with("Verse 1\nLine one\n\nChorus\nThe chorus")
        );
        assert_eq!(cleaned.order, ["v1", "c1", "v2", "c1"]);
    }

    #[test]
    fn leaves_labelled_text_alone() {
        let labelled = "पद १\nपङ्क्ति\n\nकोरस\nकोरस पङ्क्ति\n\nकोरस\nकोरस पङ्क्ति";
        let cleaned = cleanup(labelled, "ne");
        assert!(!cleaned.chorus_found);
        assert_eq!(cleaned.text, labelled);
    }
}
