//! Song file formats (docs/DATA_SHAPES.md section 9; task 1b-07).
//!
//! Each reader turns a file into songs in the app's Song shape. Every song
//! then goes through [`finish`]: legacy Preeti text is converted to
//! Unicode, all text is NFC (hard rule 2), and the song is checked with the
//! same draft rules the server uses, so the import screen can show what is
//! wrong before anything is saved.
//!
//! Readers never fail on one bad song: a song with a problem comes back
//! with `problem` set, and the user decides. Only a file that cannot be
//! read at all (broken XML) is an error.

mod chordpro;
mod freeshow;
mod freeshow_read;
mod openlyrics;
mod plain;
mod write;

use serde::Serialize;
use songs::{Mode, Problem, Song, normalize, validate};
use thiserror::Error;

pub use chordpro::{read_chordpro, write_chordpro};
pub use freeshow::{ShowFile, write_freeshow};
pub use freeshow_read::{FreeShowFile, read_freeshow};
pub use openlyrics::read_openlyrics;
pub use plain::read_plain_text;
pub use write::{write_openlyrics, write_plain_text};

/// One song read from a file, ready to preview.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Imported {
    /// Normalized. `id` is the one a new public song would get (`s_...`);
    /// the destination may change it.
    pub song: Song,
    /// Things the user may want to know; the song can still be imported.
    pub warnings: Vec<ImportWarning>,
    /// Why this song cannot be imported as it is, if it cannot.
    pub problem: Option<ImportProblem>,
}

/// `#[serde(tag = "kind")]` writes each variant as an object with a `kind`
/// field (`{ "kind": "convertedFromPreeti" }`), which TypeScript can switch on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ImportWarning {
    /// The text was in the Preeti legacy font and has been converted.
    ConvertedFromPreeti,
    /// No title was given; the first lyric line is used.
    TitleFromFirstLine,
    /// A header line this reader does not know, ignored.
    #[serde(rename_all = "camelCase")]
    UnknownField { name: String },
    /// A name in the song order that is not a section; left out.
    #[serde(rename_all = "camelCase")]
    UnknownOrderName { name: String },
    /// Verses in another language (a translation) were left out.
    #[serde(rename_all = "camelCase")]
    OtherLanguageSkipped { lang: String },
    /// An OpenLyrics verse type the app does not have; imported as a verse.
    #[serde(rename_all = "camelCase")]
    VerseTypeChanged { name: String },
    /// From FreeShow (task 2a-03): text styles are never kept; these say
    /// whether pictures or videos, chords, or slide notes were also left out.
    #[serde(rename_all = "camelCase")]
    FreeShowDropped {
        media: bool,
        chords: bool,
        notes: bool,
    },
    /// FreeShow made this show from a Bible passage; it is probably not a song.
    LooksLikeScripture,
}

/// A broken draft rule: the field (camelCase, as in the JSON) and a code
/// the import screen translates.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ImportProblem {
    pub field: &'static str,
    pub code: &'static str,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum FileError {
    #[error("not an OpenLyrics file (no <song> element)")]
    NotOpenLyrics,
    #[error("the XML is broken near byte {position}: {message}")]
    BadXml { position: u64, message: String },
}

/// A song with every field empty, for the readers to fill in.
pub(crate) fn blank_song() -> Song {
    Song {
        id: String::new(),
        title: String::new(),
        title_roman: None,
        lang: String::new(),
        songbooks: Vec::new(),
        authors: Vec::new(),
        copyright: String::new(),
        license: "unknown".into(),
        tags: Vec::new(),
        tune_url: None,
        key: None,
        lyrics: String::new(),
        lyrics_roman: None,
        order: Vec::new(),
        version: 0,
        updated_at: String::new(),
    }
}

fn has_devanagari(text: &str) -> bool {
    text.chars().any(|c| ('\u{0900}'..='\u{097F}').contains(&c))
}

/// The common last step of every reader. `mut song` takes ownership and
/// lets us change it; the caller does not need it afterwards.
pub(crate) fn finish(mut song: Song, mut warnings: Vec<ImportWarning>) -> Imported {
    // Legacy font: the lyrics decide. A title in plain Latin letters next
    // to Preeti lyrics is almost certainly Preeti too.
    // Chords (task 2c-01) are Latin letters: look at the text without them,
    // and convert only the text around them.
    let without_chords: Vec<String> = song.lyrics.lines().map(lyrics::strip_chords).collect();
    if preeti::looks_like_preeti(&without_chords.join("\n")) {
        song.lyrics = lyrics::map_outside_chords(&song.lyrics, preeti::convert);
        if !has_devanagari(&song.title) {
            song.title = preeti::convert(&song.title);
        }
        warnings.push(ImportWarning::ConvertedFromPreeti);
    }
    if song.lang.trim().is_empty() {
        song.lang = if has_devanagari(&song.lyrics) || has_devanagari(&song.title) {
            "ne".into()
        } else {
            "en".into()
        };
    }
    // `if ... && let Some(x) = ...` (a "let chain", Rust 2024) runs the
    // block only when both hold, and binds `line` for it.
    if song.title.trim().is_empty()
        && let Some(line) = first_lyric_line(&song.lyrics)
    {
        song.title = line;
        warnings.push(ImportWarning::TitleFromFirstLine);
    }
    let mut song = normalize(song);
    song.id = songs::id_for(&song);

    // Order names must be sections; drop the others (with a warning)
    // rather than refuse the whole song.
    let parsed = lyrics::parse(&song.lyrics);
    let (known, unknown): (Vec<String>, Vec<String>) = song
        .order
        .iter()
        .cloned()
        .partition(|name| parsed.sections.iter().any(|s| &s.name == name));
    for name in unknown {
        warnings.push(ImportWarning::UnknownOrderName { name });
    }
    song.order = known;

    let problem = validate(&song, Mode::Draft)
        .err()
        .map(|invalid| ImportProblem {
            field: invalid.field,
            code: problem_code(&invalid.problem),
        });
    Imported {
        song,
        warnings,
        problem,
    }
}

/// The first line of the lyrics that is not a section label.
fn first_lyric_line(text: &str) -> Option<String> {
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && lyrics::parse_label(line).is_none())
        .map(str::to_string)
}

fn problem_code(problem: &Problem) -> &'static str {
    match problem {
        Problem::Missing => "missing",
        Problem::TooLong(_) => "tooLong",
        Problem::TooMany(_) => "tooMany",
        Problem::BadId => "badId",
        Problem::BadLang => "badLang",
        Problem::BadLicense(_) => "badLicense",
        Problem::BadUrl => "badUrl",
        Problem::BadKey => "badKey",
        Problem::NotUnicodeNepali => "notUnicode",
        Problem::UnknownSection(_) => "unknownSection",
        Problem::NumberWithoutSongbook => "numberWithoutSongbook",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_preeti_and_guesses_the_language() {
        let mut song = blank_song();
        song.title = "k|e' d]/f]".into();
        song.lyrics = "k|e' d]/f] Hof]lt".into();
        let imported = finish(song, vec![]);
        assert!(
            imported
                .warnings
                .contains(&ImportWarning::ConvertedFromPreeti)
        );
        assert_eq!(imported.song.lang, "ne");
        assert!(has_devanagari(&imported.song.title));
        assert!(has_devanagari(&imported.song.lyrics));
        assert_eq!(imported.problem, None);
    }

    #[test]
    fn takes_the_title_from_the_first_line() {
        let mut song = blank_song();
        song.lyrics = "Verse 1\nSample first line\nSample second line".into();
        let imported = finish(song, vec![]);
        assert_eq!(imported.song.title, "Sample first line");
        assert_eq!(imported.song.lang, "en");
        assert_eq!(imported.song.id, "s_sample-first-line");
        assert_eq!(imported.warnings, vec![ImportWarning::TitleFromFirstLine]);
    }

    #[test]
    fn drops_unknown_order_names_and_reports_problems() {
        let mut song = blank_song();
        song.title = "Sample".into();
        song.lyrics = "Verse 1\nOne\n\nChorus\nTwo".into();
        song.order = vec!["v1".into(), "c1".into(), "x9".into()];
        let imported = finish(song, vec![]);
        assert_eq!(imported.song.order, vec!["v1", "c1"]);
        assert_eq!(
            imported.warnings,
            vec![ImportWarning::UnknownOrderName { name: "x9".into() }]
        );

        let mut song = blank_song();
        song.title = "Sample".into();
        song.lang = "ne".into();
        song.lyrics = "Only Latin letters here".into();
        let imported = finish(song, vec![]);
        assert_eq!(
            imported.problem,
            Some(ImportProblem {
                field: "lyrics",
                code: "notUnicode"
            })
        );
    }
}
