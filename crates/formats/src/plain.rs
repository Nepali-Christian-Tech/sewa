//! Plain text: songs separated by a line of `===`.
//!
//! Each song is either
//!
//! - a header of `name: value` lines (also `tags:` and `tune:`), a line with `---`, then the lyrics
//!   (the same header as `tools/song-import`), or
//! - just text: the first line is the title, the rest are the lyrics. If
//!   the first line is a section label, there is no title line and the
//!   first lyric line becomes the title.
//!
//! Lyrics follow the app's rules (section labels, blank lines between
//! stanzas). Unlike `tools/song-import`, nothing here is strict: unknown
//! header fields are ignored with a warning, and missing ones stay empty.

use songs::Songbook;

use crate::{ImportWarning, Imported, blank_song, finish};

/// Reads every song in `text`. Empty blocks are skipped.
pub fn read_plain_text(text: &str) -> Vec<Imported> {
    let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    split_songs(&text)
        .into_iter()
        .filter(|block| !block.trim().is_empty())
        .map(read_block)
        .collect()
}

/// Splits on lines that are only `===` (spaces around it allowed).
/// Returns slices of `text`, so nothing is copied.
fn split_songs(text: &str) -> Vec<&str> {
    let mut blocks = Vec::new();
    let mut start = 0;
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        if line.trim() == "===" {
            blocks.push(&text[start..offset]);
            start = offset + line.len();
        }
        offset += line.len();
    }
    blocks.push(&text[start..]);
    blocks
}

fn read_block(block: &str) -> Imported {
    match split_header(block) {
        Some((header, lyrics)) => read_with_header(header, lyrics),
        None => read_without_header(block),
    }
}

/// `Some((header, lyrics))` when the block starts with `name: value` lines
/// followed by a `---` line.
fn split_header(block: &str) -> Option<(&str, &str)> {
    let mut offset = 0;
    for line in block.split_inclusive('\n') {
        let trimmed = line.trim();
        if trimmed == "---" {
            return Some((&block[..offset], &block[offset + line.len()..]));
        }
        let is_field = trimmed.is_empty()
            || trimmed.starts_with('#')
            || trimmed
                .split_once(':')
                .is_some_and(|(name, _)| is_field_name(name.trim()));
        if !is_field {
            return None;
        }
        offset += line.len();
    }
    None
}

/// Header names are short words of letters and dashes (`title-roman`).
fn is_field_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 20
        && name.chars().all(|c| c.is_ascii_alphabetic() || c == '-')
}

fn read_with_header(header: &str, lyrics: &str) -> Imported {
    let mut song = blank_song();
    let mut warnings = Vec::new();
    let mut songbook = String::new();
    let mut number = String::new();
    for line in header.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        let value = value.trim().to_string();
        match name.trim().to_ascii_lowercase().as_str() {
            "title" => song.title = value,
            "title-roman" => song.title_roman = Some(value),
            "lang" => song.lang = value,
            "songbook" => songbook = value,
            "number" => number = value,
            "author" => song.authors.push(value),
            "copyright" => song.copyright = value,
            "license" => song.license = value,
            "order" => song.order = value.split_whitespace().map(str::to_string).collect(),
            "tags" => song.tags = value.split(',').map(|t| t.trim().to_string()).collect(),
            "tune" => song.tune_url = Some(value),
            // The key the chords are in (task 2c-01).
            "key" => song.key = Some(value),
            other => warnings.push(ImportWarning::UnknownField {
                name: other.to_string(),
            }),
        }
    }
    if !songbook.is_empty() || !number.is_empty() {
        song.songbooks.push(Songbook {
            name: songbook,
            entry: number,
        });
    }
    song.lyrics = lyrics.to_string();
    finish(song, warnings)
}

fn read_without_header(block: &str) -> Imported {
    let mut song = blank_song();
    let trimmed = block.trim_start_matches('\n');
    let (first, rest) = trimmed.split_once('\n').unwrap_or((trimmed, ""));
    if lyrics::parse_label(first).is_some() {
        // No title line: `finish` takes the first lyric line.
        song.lyrics = trimmed.to_string();
    } else {
        song.title = first.trim().to_string();
        song.lyrics = rest.to_string();
    }
    finish(song, Vec::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Invented sample lines only (CLAUDE.md hard rule 10).
    const TWO: &str = "\u{feff}title: नमूना गीत\r\nsongbook: Sample Book\r\nnumber: 4\r\nauthor: A\r\nauthor: B\r\norder: v1 c1 v1\r\nmood: joyful\r\n---\r\nपद १\r\nपहिलो नमूना पङ्क्ति\r\n\r\nकोरस\r\nकोरस नमूना\r\n===\r\nSample Title\r\n\r\nVerse 1\r\nA sample line\r\n\r\n===\r\n\r\n";

    #[test]
    fn reads_songs_with_and_without_a_header() {
        let songs = read_plain_text(TWO);
        assert_eq!(songs.len(), 2);

        let first = &songs[0];
        assert_eq!(first.song.title, "नमूना गीत");
        assert_eq!(first.song.lang, "ne");
        assert_eq!(
            first.song.songbooks,
            vec![Songbook {
                name: "Sample Book".into(),
                entry: "4".into()
            }]
        );
        assert_eq!(first.song.authors, vec!["A", "B"]);
        assert_eq!(first.song.order, vec!["v1", "c1", "v1"]);
        assert_eq!(
            first.song.lyrics,
            "पद १\nपहिलो नमूना पङ्क्ति\n\nकोरस\nकोरस नमूना"
        );
        assert_eq!(
            first.warnings,
            vec![ImportWarning::UnknownField {
                name: "mood".into()
            }]
        );
        assert_eq!(first.problem, None);

        let second = &songs[1];
        assert_eq!(second.song.title, "Sample Title");
        assert_eq!(second.song.lang, "en");
        assert_eq!(second.song.lyrics, "Verse 1\nA sample line");
        assert!(second.warnings.is_empty());
    }

    #[test]
    fn a_label_first_means_no_title_line() {
        let songs = read_plain_text("Chorus\nSample sung line\nAnother line");
        assert_eq!(songs[0].song.title, "Sample sung line");
        assert_eq!(
            songs[0].song.lyrics,
            "Chorus\nSample sung line\nAnother line"
        );
        assert_eq!(songs[0].warnings, vec![ImportWarning::TitleFromFirstLine]);
    }

    #[test]
    fn text_with_a_colon_is_not_a_header() {
        // "Note: ..." looks like a field, but a lyric line follows before any ---.
        let songs = read_plain_text("Sample: a title\nSample line one\n---\nmore");
        assert_eq!(songs[0].song.title, "Sample: a title");
    }

    #[test]
    fn converts_preeti_text() {
        let songs = read_plain_text("k|e' d]/f]\n\nk|e' d]/f] Hof]lt");
        assert!(
            songs[0]
                .warnings
                .contains(&ImportWarning::ConvertedFromPreeti)
        );
        assert_eq!(songs[0].song.lang, "ne");
        assert_eq!(songs[0].problem, None);
    }

    #[test]
    fn empty_input_gives_no_songs() {
        assert!(read_plain_text("\n===\n\n===\n").is_empty());
    }
}
