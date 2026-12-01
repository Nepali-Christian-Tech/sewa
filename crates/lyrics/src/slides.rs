//! Building slides from a parsed song (docs/DATA_SHAPES.md, "Slide building").

use crate::chords::ChordAt;
use crate::parse::{ParsedSong, Section, Warning};

/// One slide, ready to show.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct Slide {
    pub section_name: String,
    pub section_label: Option<String>,
    /// 0 for the first slide of this pass through the section.
    pub index_in_section: usize,
    /// Position in the song order, so two passes through the same chorus
    /// can be told apart (for "live" and "next" markers and jumps).
    pub order_index: usize,
    pub lines: Vec<String>,
    pub roman: Option<Vec<String>>,
    /// The chords of each line (task 2c-01), for the stage screen only;
    /// `None` when the slide has none. Never shown on the projector.
    pub chords: Option<Vec<Vec<ChordAt>>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct SlideDeck {
    pub slides: Vec<Slide>,
    pub warnings: Vec<Warning>,
}

/// Build the slides for a song.
///
/// - `order`: section names in performance order. Empty means "as written".
///   Names the song does not have are skipped, with a warning.
/// - `lines_per_slide`: the most lines on one slide (the app offers 2, 4,
///   or 6). Zero is treated as one.
///
/// Within a section, whole stanzas share a slide while they fit. A slide
/// never crosses into another section. A stanza longer than the limit gets
/// its own slides, split as evenly as possible (5 lines at 4 → 3 + 2).
pub fn build_slides(song: &ParsedSong, order: &[String], lines_per_slide: usize) -> SlideDeck {
    let limit = lines_per_slide.max(1);
    let mut deck = SlideDeck::default();

    // Resolve the order into sections. A `Vec<&Section>` holds references
    // into `song`, so no section is copied; the compiler checks that
    // `song` outlives this list.
    let sections: Vec<&Section> = if order.is_empty() {
        song.sections.iter().collect()
    } else {
        let mut found = Vec::new();
        for name in order {
            match song.sections.iter().find(|s| &s.name == name) {
                Some(section) => found.push(section),
                None => deck
                    .warnings
                    .push(Warning::UnknownSectionInOrder { name: name.clone() }),
            }
        }
        found
    };

    for (order_index, section) in sections.into_iter().enumerate() {
        for (index_in_section, pairs) in pack_section(section, limit).into_iter().enumerate() {
            let (lines, chords): (Vec<String>, Vec<Vec<ChordAt>>) = pairs.into_iter().unzip();
            let chords = chords.iter().any(|c| !c.is_empty()).then_some(chords);
            deck.slides.push(Slide {
                section_name: section.name.clone(),
                section_label: section.label.clone(),
                index_in_section,
                order_index,
                lines,
                roman: None,
                chords,
            });
        }
    }

    deck
}

/// Group one section's lines into slides. Returns one `Vec` of lines per slide.
/// A line and its chords, kept together while slides are packed.
type Line = (String, Vec<ChordAt>);

fn pack_section(section: &Section, limit: usize) -> Vec<Vec<Line>> {
    let mut slides: Vec<Vec<Line>> = Vec::new();
    let mut current: Vec<Line> = Vec::new();

    for stanza in &section.stanzas {
        let lines: Vec<Line> = stanza
            .lines
            .iter()
            .enumerate()
            .map(|(i, text)| {
                let chords = stanza
                    .chords
                    .as_ref()
                    .and_then(|c| c.get(i))
                    .cloned()
                    .unwrap_or_default();
                (text.clone(), chords)
            })
            .collect();
        let lines = &lines;

        if lines.len() > limit {
            // Too long for one slide: close the open slide, then split.
            if !current.is_empty() {
                slides.push(std::mem::take(&mut current));
            }
            slides.extend(split_evenly(lines, limit));
        } else if current.len() + lines.len() <= limit {
            current.extend(lines.iter().cloned());
        } else {
            slides.push(std::mem::take(&mut current));
            current.extend(lines.iter().cloned());
        }
    }

    if !current.is_empty() {
        slides.push(current);
    }
    slides
}

/// Split `lines` into the fewest slides of at most `limit` lines, with
/// sizes as equal as possible and any extra line going to earlier slides.
fn split_evenly(lines: &[Line], limit: usize) -> Vec<Vec<Line>> {
    let count = lines.len().div_ceil(limit);
    let base = lines.len() / count;
    let extra = lines.len() % count;

    let mut slides = Vec::with_capacity(count);
    let mut start = 0;
    for i in 0..count {
        let size = base + usize::from(i < extra);
        slides.push(lines[start..start + size].to_vec());
        start += size;
    }
    slides
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::parse;

    fn order(names: &[&str]) -> Vec<String> {
        names.iter().map(|n| n.to_string()).collect()
    }

    fn sizes(deck: &SlideDeck) -> Vec<usize> {
        deck.slides.iter().map(|s| s.lines.len()).collect()
    }

    /// Verses of two 2-line stanzas and a 2-line chorus: the common Nepali
    /// shape. Sample lines must not look like labels (`c1` would be read as
    /// "Chorus 1"), so: `a` lines in v1, `k` in the chorus, `m` in v2.
    const SONG: &str = "Verse 1\na1\na2\n\na3\na4\n\nChorus\nk1\nk2\n\nVerse 2\nm1\nm2\n\nm3\nm4\n";

    #[test]
    fn two_lines_per_slide_gives_one_slide_per_stanza() {
        let deck = build_slides(&parse(SONG), &[], 2);
        assert_eq!(sizes(&deck), [2, 2, 2, 2, 2]);
    }

    #[test]
    fn four_lines_per_slide_merges_stanzas_within_a_section() {
        let deck = build_slides(&parse(SONG), &[], 4);
        // v1 merges to 4, c1 stays 2 (never joins v2), v2 merges to 4.
        assert_eq!(sizes(&deck), [4, 2, 4]);
        assert_eq!(deck.slides[0].lines, ["a1", "a2", "a3", "a4"]);
    }

    #[test]
    fn changing_lines_per_slide_changes_slide_count() {
        let song = parse(SONG);
        let two = build_slides(&song, &[], 2).slides.len();
        let four = build_slides(&song, &[], 4).slides.len();
        let six = build_slides(&song, &[], 6).slides.len();
        assert_eq!((two, four, six), (5, 3, 3));
    }

    #[test]
    fn slides_never_cross_sections() {
        let deck = build_slides(&parse(SONG), &[], 6);
        for slide in &deck.slides {
            let first = slide.lines[0].chars().next();
            assert!(slide.lines.iter().all(|l| l.chars().next() == first));
        }
    }

    #[test]
    fn long_stanza_is_split_evenly() {
        let deck = build_slides(&parse("1\n2\n3\n4\n5\n"), &[], 4);
        assert_eq!(sizes(&deck), [3, 2]);

        let deck = build_slides(&parse("1\n2\n3\n4\n5\n6\n7\n"), &[], 2);
        assert_eq!(sizes(&deck), [2, 2, 2, 1]);

        let deck = build_slides(&parse("1\n2\n3\n4\n5\n6\n7\n"), &[], 6);
        assert_eq!(sizes(&deck), [4, 3]);
    }

    #[test]
    fn long_stanza_closes_the_open_slide_first() {
        let deck = build_slides(&parse("x\n\n1\n2\n3\n4\n5\n\ny\n"), &[], 4);
        assert_eq!(sizes(&deck), [1, 3, 2, 1]);
    }

    #[test]
    fn stanza_that_does_not_fit_starts_a_new_slide() {
        let deck = build_slides(&parse("1\n2\n3\n\n4\n5\n"), &[], 4);
        assert_eq!(sizes(&deck), [3, 2]);
    }

    #[test]
    fn order_with_repeats() {
        let deck = build_slides(&parse(SONG), &order(&["v1", "c1", "v2", "c1"]), 4);
        let names: Vec<_> = deck
            .slides
            .iter()
            .map(|s| s.section_name.as_str())
            .collect();
        assert_eq!(names, ["v1", "c1", "v2", "c1"]);
        let passes: Vec<_> = deck.slides.iter().map(|s| s.order_index).collect();
        assert_eq!(passes, [0, 1, 2, 3]);
    }

    #[test]
    fn index_in_section_restarts_each_pass() {
        let deck = build_slides(&parse(SONG), &order(&["v1", "v1"]), 2);
        let indexes: Vec<_> = deck.slides.iter().map(|s| s.index_in_section).collect();
        assert_eq!(indexes, [0, 1, 0, 1]);
    }

    #[test]
    fn unknown_order_entry_is_skipped_with_warning() {
        let deck = build_slides(&parse(SONG), &order(&["v1", "x9"]), 4);
        assert_eq!(deck.slides.len(), 1);
        assert_eq!(
            deck.warnings,
            [Warning::UnknownSectionInOrder { name: "x9".into() }]
        );
    }

    #[test]
    fn zero_lines_per_slide_is_treated_as_one() {
        let deck = build_slides(&parse("x\ny\n"), &[], 0);
        assert_eq!(sizes(&deck), [1, 1]);
    }

    #[test]
    fn labels_carry_through() {
        let deck = build_slides(&parse("intro line\n\nकोरस\nगाऔं\n"), &[], 2);
        assert_eq!(deck.slides[0].section_label, None);
        assert_eq!(deck.slides[1].section_label.as_deref(), Some("कोरस"));
    }

    #[test]
    fn empty_song_has_no_slides() {
        assert!(build_slides(&parse(""), &[], 2).slides.is_empty());
    }

    // Invented text only (CLAUDE.md hard rule 10).
    #[test]
    fn chords_go_beside_the_text_never_in_it() {
        let text = "Verse 1\n[G] [C] [D]\n[G]First [C]line\nSecond line\n\nChorus\nNo chords here";
        let deck = build_slides(&parse(text), &[], 2);
        // The chords-only line is left out; the projector text has no brackets.
        assert_eq!(deck.slides[0].lines, ["First line", "Second line"]);
        let chords = deck.slides[0]
            .chords
            .as_ref()
            .expect("the verse has chords");
        assert_eq!(
            chords[0]
                .iter()
                .map(|c| (c.at, c.chord.as_str()))
                .collect::<Vec<_>>(),
            [(0, "G"), (6, "C")]
        );
        assert!(
            chords[1].is_empty(),
            "a line without chords has an empty list"
        );
        assert_eq!(deck.slides[1].lines, ["No chords here"]);
        assert_eq!(
            deck.slides[1].chords, None,
            "a slide with no chords has none at all"
        );
    }

    #[test]
    fn chords_follow_their_lines_when_a_stanza_is_split() {
        let text = "[A]one\n[B]two\n[C]three";
        let deck = build_slides(&parse(text), &[], 2);
        let firsts: Vec<_> = deck
            .slides
            .iter()
            .map(|s| {
                s.chords
                    .as_ref()
                    .unwrap()
                    .iter()
                    .map(|c| c[0].chord.clone())
                    .collect::<Vec<_>>()
            })
            .collect();
        assert_eq!(firsts, [vec!["A", "B"], vec!["C"]]);
    }
}
