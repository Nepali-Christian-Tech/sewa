//! Song importer: plain-text song files in, the app's song library out
//! (docs/DATA_SHAPES.md sections 1 and 2).
//!
//! A source file is a short header, a line with `---`, then the lyrics as
//! the app stores them (section labels, blank lines between stanzas):
//!
//! ```text
//! title: तपाईंको प्रेम महान छ
//! title-roman: Tapaiko prem mahan chha
//! songbook: [SONGBOOK]
//! number: 12
//! author: [AUTHOR]
//! copyright: [COPYRIGHT]
//! license: permission
//! order: v1 c1 v1 c1
//! ---
//! Verse 1
//! ...
//! ```
//!
//! The song model and its rules live in the shared `songs` crate (the
//! server uses the same rules); this crate only reads the file format and
//! versions the library. It is pure (text in, values out) so it is easy
//! to test; `main.rs` reads and writes the files.

use std::collections::{BTreeMap, HashSet};

use songs::{Mode, Songbook, normalize, validate};
use thiserror::Error;

// Re-exported so main.rs and the tests can keep using `song_import::Song`.
pub use songs::{Invalid, SearchRow, Song, search_row, slug};

#[derive(Debug, Error, PartialEq, Eq)]
pub enum SongError {
    #[error("no line with --- between the header and the lyrics")]
    NoSeparator,
    #[error("line {line}: expected `name: value`, found {text:?}")]
    BadHeaderLine { line: usize, text: String },
    #[error("unknown header field {0:?}")]
    UnknownField(String),
    #[error("{0:?} is given twice")]
    Repeated(String),
    #[error("{0} is required")]
    Missing(&'static str),
    #[error("`number` needs a `songbook` line")]
    NumberWithoutSongbook,
    /// The song breaks one of the shared rules (songs::validate).
    #[error("{0}")]
    Invalid(#[from] Invalid),
}

/// Parses one source file into a normalized, checked song. `version` and
/// `updated_at` are filled in later by [`build_library`], which knows the
/// previous library.
pub fn parse_song_file(text: &str) -> Result<Song, SongError> {
    let text = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let (header, lyrics) = text
        .split_once("\n---\n")
        .or_else(|| text.strip_suffix("\n---").map(|h| (h, "")))
        .ok_or(SongError::NoSeparator)?;

    let mut fields: BTreeMap<String, String> = BTreeMap::new();
    let mut authors = Vec::new();
    for (i, raw) in header.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (name, value) = line
            .split_once(':')
            .ok_or_else(|| SongError::BadHeaderLine {
                line: i + 1,
                text: line.to_string(),
            })?;
        let name = name.trim().to_ascii_lowercase();
        let value = value.trim().to_string();
        match name.as_str() {
            "author" => authors.push(value),
            "title" | "title-roman" | "lang" | "songbook" | "number" | "copyright" | "license"
            | "order" | "tags" | "tune" | "id" => {
                if fields.insert(name.clone(), value).is_some() {
                    return Err(SongError::Repeated(name));
                }
            }
            _ => return Err(SongError::UnknownField(name)),
        }
    }

    // `remove` takes the value out of the map, so each field is used once.
    let mut take = |name: &str| fields.remove(name).filter(|v| !v.is_empty());
    let title = take("title").ok_or(SongError::Missing("title"))?;
    let copyright = take("copyright").ok_or(SongError::Missing("copyright"))?;
    let license = take("license").ok_or(SongError::Missing("license"))?;
    let songbooks = match (take("songbook"), take("number")) {
        (Some(name), entry) => vec![Songbook {
            name,
            entry: entry.unwrap_or_default(),
        }],
        (None, Some(_)) => return Err(SongError::NumberWithoutSongbook),
        (None, None) => vec![],
    };
    let explicit_id = take("id");

    let mut song = normalize(Song {
        id: String::new(),
        title,
        title_roman: take("title-roman"),
        lang: take("lang").unwrap_or_else(|| "ne".to_string()),
        songbooks,
        authors,
        copyright,
        license,
        tags: take("tags")
            .map(|t| t.split(',').map(str::to_string).collect())
            .unwrap_or_default(),
        tune_url: take("tune"),
        key: take("key"),
        lyrics: lyrics.to_string(),
        lyrics_roman: None,
        order: take("order")
            .map(|o| o.split_whitespace().map(str::to_string).collect())
            .unwrap_or_default(),
        version: 0,
        updated_at: String::new(),
    });
    song.id = explicit_id.unwrap_or_else(|| songs::id_for(&song));
    // The public library takes only finished songs: the Publish rules.
    validate(&song, Mode::Publish)?;
    Ok(song)
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum LibraryError {
    #[error(
        "two songs have the id {0:?}; give one of them an `id:` line or a different title-roman"
    )]
    DuplicateId(String),
    #[error("no songs")]
    Empty,
}

/// The library to write, and whether it differs from the previous one.
#[derive(Debug)]
pub struct Library {
    pub songs: Vec<Song>,
    pub rows: Vec<SearchRow>,
    pub version: u32,
    pub changed: bool,
}

/// Puts the songs in library order and versions them.
///
/// A song keeps its version and date when nothing in it changed. A changed
/// song gets version + 1 and `now`. The library version goes up by one
/// only when any song changed, was added, or was removed, so running the
/// tool again on the same files changes nothing and clients download
/// nothing new.
pub fn build_library(
    mut songs: Vec<Song>,
    previous: &[Song],
    previous_version: u32,
    now: &str,
) -> Result<Library, LibraryError> {
    if songs.is_empty() {
        return Err(LibraryError::Empty);
    }
    let mut seen = HashSet::new();
    for song in &songs {
        if !seen.insert(song.id.clone()) {
            return Err(LibraryError::DuplicateId(song.id.clone()));
        }
    }

    let mut changed = songs.len() != previous.len();
    for song in &mut songs {
        match previous.iter().find(|p| p.id == song.id) {
            Some(old) if same_content(old, song) => {
                song.version = old.version;
                song.updated_at = old.updated_at.clone();
            }
            Some(old) => {
                song.version = old.version + 1;
                song.updated_at = now.to_string();
                changed = true;
            }
            None => {
                song.version = 1;
                song.updated_at = now.to_string();
                changed = true;
            }
        }
    }

    songs::sort_songs(&mut songs);
    let rows = songs.iter().map(search_row).collect();
    let version = if changed {
        previous_version + 1
    } else {
        previous_version.max(1)
    };
    Ok(Library {
        songs,
        rows,
        version,
        changed,
    })
}

/// Equal apart from version and date.
fn same_content(a: &Song, b: &Song) -> bool {
    let strip = |s: &Song| Song {
        version: 0,
        updated_at: String::new(),
        ..s.clone()
    };
    strip(a) == strip(b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use songs::Problem;
    use unicode_normalization::UnicodeNormalization;

    // Invented sample lines only (CLAUDE.md hard rule 10).
    const SAMPLE: &str = "title: नमूना गीत\ntitle-roman: Namuna git\nsongbook: [SONGBOOK]\nnumber: 7\nauthor: A\nauthor: B\ncopyright: [COPYRIGHT]\nlicense: permission\norder: v1 c1 v1\n---\nपद १\nपहिलो नमूना पङ्क्ति  \nदोस्रो पङ्क्ति\n\n\n\nकोरस\nकोरसको पङ्क्ति\n\n";

    fn sample() -> Song {
        parse_song_file(SAMPLE).unwrap()
    }

    #[test]
    fn parses_header_and_lyrics() {
        let song = sample();
        assert_eq!(song.id, "s_namuna-git");
        assert_eq!(song.title, "नमूना गीत");
        assert_eq!(song.title_roman.as_deref(), Some("Namuna git"));
        assert_eq!(song.lang, "ne");
        assert_eq!(
            song.songbooks,
            vec![Songbook {
                name: "[SONGBOOK]".into(),
                entry: "7".into()
            }]
        );
        assert_eq!(song.authors, ["A", "B"]);
        assert_eq!(song.order, ["v1", "c1", "v1"]);
        // Trailing spaces and extra blank lines are tidied.
        assert_eq!(
            song.lyrics,
            "पद १\nपहिलो नमूना पङ्क्ति\nदोस्रो पङ्क्ति\n\nकोरस\nकोरसको पङ्क्ति"
        );
    }

    #[test]
    fn makes_a_romanized_title_when_none_is_given() {
        let song = parse_song_file(
            "title: नयाँ गीत\ncopyright: x\nlicense: public-domain\n---\nनयाँ पङ्क्ति\n",
        )
        .unwrap();
        assert_eq!(song.title_roman.as_deref(), Some("Naya git"));
        assert_eq!(song.id, "s_naya-git");
    }

    #[test]
    fn normalizes_to_nfc_and_accepts_windows_line_ends() {
        let text = "title: \u{0915}\u{093C}\u{093E}\r\ncopyright: x\r\nlicense: permission\r\n---\r\nक\u{093C} पङ्क्ति\r\n";
        let song = parse_song_file(text).unwrap();
        assert!(song.lyrics.nfc().eq(song.lyrics.chars()));
        assert!(!song.lyrics.contains('\r'));
    }

    #[test]
    fn rejects_bad_files() {
        let ok_header = "title: t\ncopyright: c\nlicense: permission\n";
        let err = |text: &str| parse_song_file(text).unwrap_err();
        let rule = |text: &str| match err(text) {
            SongError::Invalid(invalid) => invalid.problem,
            other => panic!("expected a rule error, got {other:?}"),
        };
        assert_eq!(err("title: t\nनमूना"), SongError::NoSeparator);
        assert_eq!(
            err("title t\n---\nक"),
            SongError::BadHeaderLine {
                line: 1,
                text: "title t".into()
            }
        );
        assert_eq!(
            err("colour: red\n---\nक"),
            SongError::UnknownField("colour".into())
        );
        assert_eq!(
            err("title: a\ntitle: b\n---\nक"),
            SongError::Repeated("title".into())
        );
        assert_eq!(
            err("copyright: c\nlicense: permission\n---\nक"),
            SongError::Missing("title")
        );
        assert_eq!(
            rule("title: t\ncopyright: c\nlicense: unknown\n---\nक"),
            Problem::BadLicense("unknown".into())
        );
        assert_eq!(
            err(&format!("{ok_header}number: 3\n---\nक")),
            SongError::NumberWithoutSongbook
        );
        assert_eq!(rule(&format!("{ok_header}---\n\n")), Problem::Missing);
        // Preeti-encoded text looks like Latin letters.
        assert_eq!(
            rule(&format!("{ok_header}---\nk|e' d]/f]\n")),
            Problem::NotUnicodeNepali
        );
        assert_eq!(
            rule(&format!("{ok_header}order: v1 c9\n---\nक\n")),
            Problem::UnknownSection("c9".into())
        );
    }

    #[test]
    fn english_songs_need_no_devanagari() {
        let song = parse_song_file(
            "title: Morning\nlang: en\ncopyright: c\nlicense: permission\n---\nA line\n",
        )
        .unwrap();
        assert_eq!(song.lang, "en");
        assert_eq!(song.id, "s_morning");
    }

    #[test]
    fn search_row_has_romanized_first_line() {
        let row = search_row(&sample());
        assert_eq!(row.t, "नमूना गीत");
        assert_eq!(row.tr, "namuna git");
        assert_eq!(row.f, "पहिलो नमूना पङ्क्ति");
        assert_eq!(row.fr, "pahilo namuna pangkti");
        assert_eq!(row.n, ["7"]);
    }

    #[test]
    fn versions_only_what_changed() {
        let first = build_library(vec![sample()], &[], 0, "T1").unwrap();
        assert!(first.changed);
        assert_eq!(first.version, 1);
        assert_eq!(first.songs[0].version, 1);

        // Same files again: nothing changes.
        let again = build_library(vec![sample()], &first.songs, first.version, "T2").unwrap();
        assert!(!again.changed);
        assert_eq!(again.version, 1);
        assert_eq!(again.songs[0].updated_at, "T1");

        // One song edited: it and the library go up by one.
        let mut edited = sample();
        edited.copyright = "[NEW]".into();
        let next = build_library(vec![edited], &first.songs, first.version, "T3").unwrap();
        assert!(next.changed);
        assert_eq!(next.version, 2);
        assert_eq!(next.songs[0].version, 2);
        assert_eq!(next.songs[0].updated_at, "T3");
    }

    #[test]
    fn rejects_duplicate_ids_and_empty_libraries() {
        assert_eq!(
            build_library(vec![sample(), sample()], &[], 0, "T").unwrap_err(),
            LibraryError::DuplicateId("s_namuna-git".into())
        );
        assert_eq!(
            build_library(vec![], &[], 0, "T").unwrap_err(),
            LibraryError::Empty
        );
    }
}
