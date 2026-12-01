//! Turning plain lyrics text into sections and stanzas
//! (docs/DATA_SHAPES.md section 1, "Lyrics text rules").

use crate::chords::{ChordAt, split_chords};
use crate::label::{Label, SectionKind, parse_label};

/// A run of lines between blank lines. A stanza is a preferred slide break.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Stanza {
    /// The lines without chords: what the projector shows.
    pub lines: Vec<String>,
    /// Romanized lines, one per entry in `lines`. Filled in by task 1a-09.
    pub roman: Option<Vec<String>>,
    /// The chords of each line (task 2c-01), one list per entry in `lines`,
    /// or `None` when the stanza has no chords at all.
    pub chords: Option<Vec<Vec<ChordAt>>>,
}

/// A named part of a song: `v1`, `c1`, and so on.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Section {
    /// Normalized OpenLyrics name, unique within the song.
    pub name: String,
    /// The label as written (without a trailing colon), or `None` for the
    /// implied first verse. The app shows a translated label in that case.
    pub label: Option<String>,
    pub stanzas: Vec<Stanza>,
}

/// Something worth telling the editor about. Parsing never fails; it
/// always produces a song, and reports anything surprising here.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(
        tag = "kind",
        rename_all = "camelCase",
        rename_all_fields = "camelCase"
    )
)]
pub enum Warning {
    /// A label named a section that already exists, so it was renumbered.
    DuplicateSection { label: String, renamed_to: String },
    /// A label with no lyric lines after it.
    EmptySection { name: String },
    /// The song order names a section the lyrics do not have.
    UnknownSectionInOrder { name: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct ParsedSong {
    pub sections: Vec<Section>,
    pub warnings: Vec<Warning>,
}

/// Parse lyrics text. The text should already be NFC-normalized; the app
/// does that with `String.prototype.normalize` before calling in, which
/// keeps Unicode tables out of the WASM file.
pub fn parse(text: &str) -> ParsedSong {
    let mut song = ParsedSong::default();
    // The section being filled and the stanza being filled. `Option`
    // because before the first lyric line there may be neither.
    let mut section: Option<Section> = None;
    let mut stanza: Vec<(String, Vec<ChordAt>)> = Vec::new();

    // `lines()` splits on both "\n" and "\r\n".
    for raw in text.lines() {
        let line = raw.trim();

        if line.is_empty() {
            end_stanza(&mut section, &mut stanza);
            continue;
        }

        if let Some(label) = parse_label(line) {
            end_stanza(&mut section, &mut stanza);
            finish_section(&mut song, section.take());
            let (name, warning) = unique_name(&song, label, line);
            if let Some(w) = warning {
                song.warnings.push(w);
            }
            section = Some(Section {
                name,
                label: Some(clean_label(line)),
                stanzas: Vec::new(),
            });
            continue;
        }

        // A lyric line, its chords taken out (task 2c-01). A line with only
        // chords (an instrumental intro) has nothing to show: left out.
        let (text, chords) = split_chords(line);
        if text.is_empty() {
            continue;
        }

        // Text before any label belongs to an implied `v1`.
        if section.is_none() {
            section = Some(Section {
                name: "v1".to_string(),
                label: None,
                stanzas: Vec::new(),
            });
        }
        stanza.push((text, chords));
    }

    end_stanza(&mut section, &mut stanza);
    finish_section(&mut song, section);
    song
}

/// Move the lines collected so far into the current section as a stanza.
///
/// `&mut` means this function may change the caller's variables in place,
/// without taking ownership of them.
fn end_stanza(section: &mut Option<Section>, stanza: &mut Vec<(String, Vec<ChordAt>)>) {
    if stanza.is_empty() {
        return;
    }
    // `std::mem::take` moves the lines out and leaves an empty Vec behind,
    // so no copy of the strings is made. `unzip` splits the pairs into
    // the texts and the chords.
    let (lines, chords): (Vec<String>, Vec<Vec<ChordAt>>) =
        std::mem::take(stanza).into_iter().unzip();
    let chords = chords.iter().any(|c| !c.is_empty()).then_some(chords);
    if let Some(section) = section {
        section.stanzas.push(Stanza {
            lines,
            roman: None,
            chords,
        });
    }
}

fn finish_section(song: &mut ParsedSong, section: Option<Section>) {
    if let Some(section) = section {
        if section.stanzas.is_empty() {
            song.warnings.push(Warning::EmptySection {
                name: section.name.clone(),
            });
        }
        song.sections.push(section);
    }
}

/// Pick the section name for a label. `Verse 2` becomes `v2`; an
/// unnumbered label gets the lowest free number (`Chorus` → `c1`, a second
/// `Chorus` → `c2`). A numbered label that is already taken also moves to
/// the lowest free number, with a warning, so every name stays unique and
/// "play as written" still plays every section.
fn unique_name(song: &ParsedSong, label: Label, written: &str) -> (String, Option<Warning>) {
    let taken = |name: &str| song.sections.iter().any(|s| s.name == name);
    let make = |kind: SectionKind, n: u32| format!("{}{}", kind.code(), n);

    if let Some(n) = label.number {
        let wanted = make(label.kind, n);
        if !taken(&wanted) {
            return (wanted, None);
        }
    }

    let mut n = 1;
    while taken(&make(label.kind, n)) {
        n += 1;
    }
    let name = make(label.kind, n);

    // Only a written number that clashed is surprising; an unnumbered
    // repeat ("Chorus" twice) is normal and gets no warning.
    let warning = label.number.map(|_| Warning::DuplicateSection {
        label: clean_label(written),
        renamed_to: name.clone(),
    });
    (name, warning)
}

fn clean_label(line: &str) -> String {
    line.trim()
        .trim_end_matches([':', '：'])
        .trim_end()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(song: &ParsedSong) -> Vec<&str> {
        song.sections.iter().map(|s| s.name.as_str()).collect()
    }

    fn stanza_lines(section: &Section) -> Vec<Vec<&str>> {
        section
            .stanzas
            .iter()
            .map(|st| st.lines.iter().map(String::as_str).collect())
            .collect()
    }

    #[test]
    fn english_labels_and_stanzas() {
        let song = parse(
            "Verse 1\nline one\nline two\n\nline three\nline four\n\nChorus\nsing out\nsing loud\n",
        );
        assert_eq!(names(&song), ["v1", "c1"]);
        assert_eq!(
            stanza_lines(&song.sections[0]),
            [
                vec!["line one", "line two"],
                vec!["line three", "line four"]
            ]
        );
        assert_eq!(song.sections[0].label.as_deref(), Some("Verse 1"));
        assert_eq!(song.sections[1].label.as_deref(), Some("Chorus"));
        assert!(song.warnings.is_empty());
    }

    #[test]
    fn nepali_labels() {
        let song =
            parse("पद १\nपहिलो पङ्क्ति\nदोस्रो पङ्क्ति\n\nकोरस:\nगाऔं गाऔं\nसधैं गाऔं\n\nपद २\nतेस्रो पङ्क्ति\n");
        assert_eq!(names(&song), ["v1", "c1", "v2"]);
        assert_eq!(song.sections[1].label.as_deref(), Some("कोरस"));
    }

    #[test]
    fn no_labels_is_one_implied_verse() {
        let song = parse("first line\nsecond line\n\nthird line\n");
        assert_eq!(names(&song), ["v1"]);
        assert_eq!(song.sections[0].label, None);
        assert_eq!(song.sections[0].stanzas.len(), 2);
    }

    #[test]
    fn text_before_first_label_is_implied_v1() {
        let song = parse("opening line\n\nChorus\nchorus line\n");
        assert_eq!(names(&song), ["v1", "c1"]);
        assert_eq!(song.sections[0].label, None);
    }

    #[test]
    fn extra_blank_lines_and_spaces_are_ignored() {
        let song = parse("\n\n  Verse 1  \n\n\n  x  \r\n y\r\n\n\n\n z \n\n");
        assert_eq!(stanza_lines(&song.sections[0]), [vec!["x", "y"], vec!["z"]]);
    }

    #[test]
    fn repeated_unnumbered_labels_get_next_number_without_warning() {
        let song = parse("Chorus\nw\n\nVerse\nx\n\nChorus\ny\n\nVerse\nz\n");
        assert_eq!(names(&song), ["c1", "v1", "c2", "v2"]);
        assert!(song.warnings.is_empty());
    }

    #[test]
    fn clashing_numbered_label_is_renamed_with_warning() {
        let song = parse("implied line\n\nVerse 1\nsecond verse\n");
        assert_eq!(names(&song), ["v1", "v2"]);
        assert_eq!(
            song.warnings,
            [Warning::DuplicateSection {
                label: "Verse 1".into(),
                renamed_to: "v2".into()
            }]
        );
    }

    #[test]
    fn empty_section_is_kept_with_warning() {
        let song = parse("Verse 1\nx\n\nChorus\n\nVerse 2\ny\n");
        assert_eq!(names(&song), ["v1", "c1", "v2"]);
        assert_eq!(song.warnings, [Warning::EmptySection { name: "c1".into() }]);
    }

    #[test]
    fn empty_text() {
        assert_eq!(parse(""), ParsedSong::default());
        assert_eq!(parse("\n \n"), ParsedSong::default());
    }

    #[test]
    fn a_line_that_is_only_a_short_label_starts_a_section() {
        // Known trade-off of allowing `C` and `B` as labels: a lyric line
        // that is exactly "C" or "B" is read as a label. Real lyrics almost
        // never have such a line.
        let song = parse("x\nC\ny\n");
        assert_eq!(names(&song), ["v1", "c1"]);
    }

    #[test]
    fn long_stanza_stays_one_stanza() {
        let song = parse("1\n2\n3\n4\n5\n6\n7\n");
        assert_eq!(song.sections[0].stanzas[0].lines.len(), 7);
    }
}
