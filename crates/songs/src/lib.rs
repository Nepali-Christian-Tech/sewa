//! The song model (docs/DATA_SHAPES.md sections 1 and 2): its shape, the
//! rules every stored song follows, and the library files the app
//! downloads. Used by the server and by tools/song-import, so a song is
//! checked the same way however it arrives.

pub mod details;

use serde::{Deserialize, Serialize};
use thiserror::Error;
use unicode_normalization::UnicodeNormalization;

/// One song, exactly as the app reads it from `songs/all.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Song {
    pub id: String,
    pub title: String,
    pub title_roman: Option<String>,
    pub lang: String,
    pub songbooks: Vec<Songbook>,
    pub authors: Vec<String>,
    pub copyright: String,
    pub license: String,
    pub tags: Vec<String>,
    pub tune_url: Option<String>,
    /// The key the chords are written in (task 2c-01): `G`, `Bb`, `F#m`.
    /// `default`: songs and files from before chords had none.
    #[serde(default)]
    pub key: Option<String>,
    pub lyrics: String,
    pub lyrics_roman: Option<String>,
    pub order: Vec<String>,
    pub version: u32,
    pub updated_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Songbook {
    pub name: String,
    pub entry: String,
}

/// A compact search row for `songs/index.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchRow {
    pub id: String,
    pub t: String,
    pub tr: String,
    pub f: String,
    pub fr: String,
    pub n: Vec<String>,
    pub l: String,
    /// The song's tags, for collections (task 2b-01). Left out of the
    /// file when there are none; older files without it still read.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub g: Vec<String>,
}

/// `songs/manifest.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryManifest {
    pub version: u32,
    pub count: usize,
    pub updated_at: String,
    pub files: Vec<String>,
}

/// `songs/all.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AllSongs {
    pub songs: Vec<Song>,
}

/// How strict to be. A draft may be unfinished; a published song may not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Saving work in progress: lyrics, copyright, and a real license may be missing.
    Draft,
    /// Going into the public library.
    Publish,
}

/// What is wrong with a song, and in which field (camelCase, as in the JSON).
#[derive(Debug, Clone, Error, PartialEq, Eq)]
#[error("{field}: {problem}")]
pub struct Invalid {
    pub field: &'static str,
    pub problem: Problem,
}

#[derive(Debug, Clone, Error, PartialEq, Eq)]
pub enum Problem {
    #[error("is required")]
    Missing,
    #[error("is longer than {0} characters")]
    TooLong(usize),
    #[error("has more than {0} entries")]
    TooMany(usize),
    #[error("must be s_ followed by lower-case letters, digits, and dashes")]
    BadId,
    #[error("must be a short language code such as ne or en")]
    BadLang,
    #[error("must be `permission` or `public-domain` to publish (found {0:?})")]
    BadLicense(String),
    #[error("must be a web address starting with http:// or https://")]
    BadUrl,
    #[error("must be a key such as G, Bb, or F#m")]
    BadKey,
    #[error(
        "has no Devanagari although the song is in Nepali; it may be in a legacy font (Preeti) and must be converted to Unicode first"
    )]
    NotUnicodeNepali,
    #[error("names {0:?}, which is not a section of the lyrics")]
    UnknownSection(String),
    #[error("needs a songbook name for its number")]
    NumberWithoutSongbook,
}

const MAX_TITLE: usize = 200;
const MAX_LYRICS: usize = 20_000;
const MAX_FIELD: usize = 500;
const MAX_LIST: usize = 20;
/// Letters allowed after `s_` in a song id.
const MAX_ID: usize = 80;

fn invalid(field: &'static str, problem: Problem) -> Invalid {
    Invalid { field, problem }
}

/// Puts a song in its stored form: every text NFC (hard rule 2) and
/// trimmed, lyrics tidied, section names in lower case, empty optional
/// fields as `None`, and a romanized title made if none was given.
/// Does not change `id`, `version`, or `updated_at`.
pub fn normalize(song: Song) -> Song {
    let nfc = |text: &str| -> String { text.trim().nfc().collect() };
    let nfc_list = |items: &[String]| -> Vec<String> {
        items
            .iter()
            .map(|s| nfc(s))
            .filter(|s| !s.is_empty())
            .collect()
    };
    let optional = |text: &Option<String>| text.as_deref().map(nfc).filter(|s| !s.is_empty());

    let title = nfc(&song.title);
    let title_roman = optional(&song.title_roman).or_else(|| {
        let made = lyrics::romanize(&title);
        (!made.is_empty()).then_some(made)
    });
    Song {
        id: song.id.trim().to_string(),
        title_roman,
        lang: song.lang.trim().to_ascii_lowercase(),
        songbooks: song
            .songbooks
            .iter()
            .map(|b| Songbook {
                name: nfc(&b.name),
                entry: nfc(&b.entry),
            })
            .filter(|b| !b.name.is_empty() || !b.entry.is_empty())
            .collect(),
        authors: nfc_list(&song.authors),
        copyright: nfc(&song.copyright),
        license: song.license.trim().to_string(),
        tags: nfc_list(&song.tags),
        tune_url: optional(&song.tune_url),
        key: optional(&song.key),
        lyrics: tidy_lyrics(&song.lyrics.nfc().collect::<String>()),
        lyrics_roman: optional(&song.lyrics_roman).map(|text| tidy_lyrics(&text)),
        order: song
            .order
            .iter()
            .map(|name| name.trim().to_lowercase())
            .filter(|name| !name.is_empty())
            .collect(),
        title,
        ..song
    }
}

/// Lyrics as stored: trailing spaces off every line, no blank lines at
/// the start or end, at most one blank line between stanzas, `\n` only.
pub fn tidy_lyrics(text: &str) -> String {
    let text = text.replace("\r\n", "\n");
    let mut out: Vec<&str> = Vec::new();
    for line in text.lines().map(str::trim_end) {
        if line.is_empty() && out.last().is_none_or(|l| l.is_empty()) {
            continue;
        }
        out.push(line);
    }
    while out.last().is_some_and(|l| l.is_empty()) {
        out.pop();
    }
    out.join("\n")
}

/// Checks a normalized song. Returns the first problem found.
pub fn validate(song: &Song, mode: Mode) -> Result<(), Invalid> {
    let id_ok = song.id.strip_prefix("s_").is_some_and(|rest| {
        !rest.is_empty()
            && rest.len() <= MAX_ID
            && rest
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    });
    if !id_ok {
        return Err(invalid("id", Problem::BadId));
    }
    if song.title.is_empty() {
        return Err(invalid("title", Problem::Missing));
    }
    check_len("title", &song.title, MAX_TITLE)?;
    if let Some(roman) = &song.title_roman {
        check_len("titleRoman", roman, MAX_TITLE)?;
    }
    let lang_ok = (2..=8).contains(&song.lang.len())
        && song
            .lang
            .chars()
            .all(|c| c.is_ascii_lowercase() || c == '-');
    if !lang_ok {
        return Err(invalid("lang", Problem::BadLang));
    }
    if song.songbooks.len() > MAX_LIST {
        return Err(invalid("songbooks", Problem::TooMany(MAX_LIST)));
    }
    for book in &song.songbooks {
        if book.name.is_empty() {
            return Err(invalid("songbooks", Problem::NumberWithoutSongbook));
        }
        check_len("songbooks", &book.name, MAX_FIELD)?;
        check_len("songbooks", &book.entry, 20)?;
    }
    for (field, list) in [("authors", &song.authors), ("tags", &song.tags)] {
        if list.len() > MAX_LIST {
            return Err(invalid(field, Problem::TooMany(MAX_LIST)));
        }
        for item in list.iter() {
            check_len(field, item, MAX_FIELD)?;
        }
    }
    check_len("copyright", &song.copyright, MAX_FIELD)?;
    if let Some(key) = &song.key
        && !lyrics::is_key(key)
    {
        return Err(invalid("key", Problem::BadKey));
    }
    if let Some(url) = &song.tune_url {
        if !(url.starts_with("https://") || url.starts_with("http://")) {
            return Err(invalid("tuneUrl", Problem::BadUrl));
        }
        check_len("tuneUrl", url, MAX_FIELD)?;
    }

    // Never stored, even in a draft: legacy-font text (hard rule 2).
    check_len("lyrics", &song.lyrics, MAX_LYRICS)?;
    if song.lang == "ne" && !song.lyrics.is_empty() && !song.lyrics.chars().any(is_devanagari) {
        return Err(invalid("lyrics", Problem::NotUnicodeNepali));
    }
    if let Some(roman) = &song.lyrics_roman {
        check_len("lyricsRoman", roman, MAX_LYRICS)?;
    }
    let parsed = lyrics::parse(&song.lyrics);
    for name in &song.order {
        if !parsed.sections.iter().any(|s| &s.name == name) {
            return Err(invalid("order", Problem::UnknownSection(name.clone())));
        }
    }

    if mode == Mode::Publish {
        if song.lyrics.is_empty() {
            return Err(invalid("lyrics", Problem::Missing));
        }
        if song.copyright.is_empty() {
            return Err(invalid("copyright", Problem::Missing));
        }
        if song.license != "permission" && song.license != "public-domain" {
            return Err(invalid(
                "license",
                Problem::BadLicense(song.license.clone()),
            ));
        }
    } else if !["permission", "public-domain", "unknown"].contains(&song.license.as_str()) {
        return Err(invalid(
            "license",
            Problem::BadLicense(song.license.clone()),
        ));
    }
    Ok(())
}

fn check_len(field: &'static str, text: &str, max: usize) -> Result<(), Invalid> {
    if text.chars().count() > max {
        Err(invalid(field, Problem::TooLong(max)))
    } else {
        Ok(())
    }
}

fn is_devanagari(c: char) -> bool {
    ('\u{0900}'..='\u{097F}').contains(&c)
}

/// "Prabhu mero jyoti" → "prabhu-mero-jyoti". ASCII letters and digits
/// only, so ids are safe in URLs and file names.
pub fn slug(text: &str) -> String {
    let mut out = String::new();
    for c in text.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('-') && !out.is_empty() {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_string()
}

/// `slug` cut to `max` letters, at the last dash when that keeps most of
/// it, so the id ends on a whole word. A slug is ASCII (letters, digits,
/// dashes), so cutting by bytes never splits a letter.
fn shorten(slug: &str, max: usize) -> String {
    if slug.len() <= max {
        return slug.to_string();
    }
    let cut = &slug[..max];
    let cut = match cut.rfind('-') {
        Some(dash) if dash > max / 2 => &cut[..dash],
        _ => cut,
    };
    cut.trim_end_matches('-').to_string()
}

/// The id a new song gets from its romanized title: `s_` + slug, cut to
/// the id limit (long titles with a number and two languages run past it).
pub fn id_for(song: &Song) -> String {
    let source = song
        .title_roman
        .clone()
        .unwrap_or_else(|| lyrics::romanize(&song.title));
    let slug = shorten(&slug(&source), MAX_ID);
    format!(
        "s_{}",
        if slug.is_empty() {
            "song".to_string()
        } else {
            slug
        }
    )
}

/// The search row for a song: title, romanized title, first lyric line
/// and its romanized form, numbers, language.
pub fn search_row(song: &Song) -> SearchRow {
    let parsed = lyrics::parse(&song.lyrics);
    let first = parsed
        .sections
        .first()
        .and_then(|s| s.stanzas.first())
        .and_then(|st| st.lines.first())
        .cloned()
        .unwrap_or_default();
    SearchRow {
        id: song.id.clone(),
        t: song.title.clone(),
        tr: song.title_roman.clone().unwrap_or_default().to_lowercase(),
        fr: lyrics::romanize(&first).to_lowercase(),
        f: first,
        n: song
            .songbooks
            .iter()
            .map(|b| b.entry.clone())
            .filter(|e| !e.is_empty())
            .collect(),
        l: song.lang.clone(),
        g: song.tags.clone(),
    }
}

/// Library order: numbered songs first in number order (12 after 2), then
/// the rest by title.
pub fn sort_songs(songs: &mut [Song]) {
    songs.sort_by_key(|song| {
        let number = song
            .songbooks
            .first()
            .and_then(|b| b.entry.parse::<u64>().ok())
            .unwrap_or(u64::MAX);
        (number, song.title.clone())
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    // Invented sample lines only (CLAUDE.md hard rule 10).
    fn song() -> Song {
        Song {
            id: "s_namuna-git".into(),
            title: " नमूना गीत ".into(),
            title_roman: None,
            lang: "NE".into(),
            songbooks: vec![Songbook {
                name: "[SONGBOOK]".into(),
                entry: "7".into(),
            }],
            authors: vec![" A ".into(), "".into()],
            copyright: "[COPYRIGHT]".into(),
            license: "permission".into(),
            tags: vec![],
            tune_url: Some("".into()),
            key: Some(" ".into()),
            lyrics: "पद १\r\nपहिलो पङ्क्ति  \n\n\n\nकोरस\nकोरसको पङ्क्ति\n\n".into(),
            lyrics_roman: None,
            order: vec!["V1".into(), "c1".into()],
            version: 3,
            updated_at: "T".into(),
        }
    }

    #[test]
    fn normalizes() {
        let s = normalize(song());
        assert_eq!(s.title, "नमूना गीत");
        assert_eq!(s.title_roman.as_deref(), Some("Namuna git"));
        assert_eq!(s.lang, "ne");
        assert_eq!(s.authors, ["A"]);
        assert_eq!(s.tune_url, None);
        assert_eq!(s.key, None, "a blank key is no key");
        assert_eq!(s.lyrics, "पद १\nपहिलो पङ्क्ति\n\nकोरस\nकोरसको पङ्क्ति");
        assert_eq!(s.order, ["v1", "c1"]);
        assert_eq!((s.version, s.updated_at.as_str()), (3, "T"));
        assert!(validate(&s, Mode::Publish).is_ok());
    }

    #[test]
    fn makes_nfc() {
        let mut raw = song();
        raw.lyrics = "\u{0915}\u{093C} पङ्क्ति".into();
        let s = normalize(raw);
        assert!(s.lyrics.nfc().eq(s.lyrics.chars()));
    }

    #[test]
    fn drafts_may_be_unfinished_but_publishing_may_not() {
        let mut s = normalize(song());
        s.lyrics = String::new();
        s.order.clear();
        s.copyright = String::new();
        s.license = "unknown".into();
        assert!(validate(&s, Mode::Draft).is_ok());
        assert_eq!(validate(&s, Mode::Publish).unwrap_err().field, "lyrics");
        s.lyrics = "नमूना".into();
        assert_eq!(validate(&s, Mode::Publish).unwrap_err().field, "copyright");
        s.copyright = "c".into();
        assert_eq!(
            validate(&s, Mode::Publish).unwrap_err().problem,
            Problem::BadLicense("unknown".into())
        );
    }

    #[test]
    fn refuses_bad_songs_even_as_drafts() {
        let check = |change: fn(&mut Song)| {
            let mut s = normalize(song());
            change(&mut s);
            validate(&s, Mode::Draft).unwrap_err()
        };
        assert_eq!(check(|s| s.id = "d_device".into()).problem, Problem::BadId);
        assert_eq!(check(|s| s.id = "s_Upper".into()).problem, Problem::BadId);
        assert_eq!(check(|s| s.title.clear()).problem, Problem::Missing);
        assert_eq!(
            check(|s| s.lang = "nepali language".into()).problem,
            Problem::BadLang
        );
        // Preeti-encoded text looks like Latin letters.
        assert_eq!(
            check(|s| s.lyrics = "k|e' d]/f]".into()).problem,
            Problem::NotUnicodeNepali
        );
        assert_eq!(
            check(|s| s.order = vec!["c9".into()]).problem,
            Problem::UnknownSection("c9".into())
        );
        assert_eq!(
            check(|s| s.tune_url = Some("javascript:x".into())).problem,
            Problem::BadUrl
        );
        // A key (task 2c-01): a root, an optional # or b, and m for minor.
        assert_eq!(check(|s| s.key = Some("H".into())).problem, Problem::BadKey);
        assert_eq!(
            check(|s| s.key = Some("Gmaj7".into())).problem,
            Problem::BadKey
        );
        assert_eq!(
            check(|s| s.license = "free".into()).problem,
            Problem::BadLicense("free".into())
        );
        assert_eq!(
            check(|s| s.title = "x".repeat(201)).problem,
            Problem::TooLong(200)
        );
        assert_eq!(
            check(|s| s.tags = vec!["t".into(); 21]).problem,
            Problem::TooMany(20)
        );
    }

    #[test]
    fn english_songs_need_no_devanagari() {
        let mut s = normalize(song());
        s.lang = "en".into();
        s.lyrics = "A line".into();
        s.order.clear();
        assert!(validate(&s, Mode::Publish).is_ok());
    }

    #[test]
    fn ids_rows_and_order() {
        assert_eq!(slug("  Hallelujah!  Sing, sing "), "hallelujah-sing-sing");
        assert_eq!(id_for(&normalize(song())), "s_namuna-git");
        // A long title (a number, then the title in two languages) still gives a valid id.
        let mut long = song();
        long.title_roman = Some(format!("A123 {}", "sample word ".repeat(12)));
        let long = normalize(long);
        let id = id_for(&long);
        assert!(id.len() <= 2 + MAX_ID, "{id}");
        assert!(id.ends_with("-word"), "cut on a whole word: {id}");
        assert!(validate(&Song { id, ..long }, Mode::Draft).is_ok());
        let row = search_row(&normalize(song()));
        // Tags travel in the search row, for collections (task 2b-01).
        let mut tagged = song();
        tagged.tags = vec!["Christmas".into(), "बालबालिका".into()];
        assert_eq!(search_row(&normalize(tagged)).g, ["Christmas", "बालबालिका"]);
        assert!(row.g.is_empty());
        // No tags: no `g` in index.json, so the file does not grow.
        assert!(!serde_json::to_string(&row).unwrap().contains("\"g\""));
        assert_eq!(
            (row.tr.as_str(), row.f.as_str(), row.fr.as_str()),
            ("namuna git", "पहिलो पङ्क्ति", "pahilo pangkti")
        );

        let mut a = normalize(song());
        a.songbooks[0].entry = "12".into();
        a.id = "s_a".into();
        let mut b = normalize(song());
        b.songbooks[0].entry = "2".into();
        b.id = "s_b".into();
        let mut list = vec![a, b];
        sort_songs(&mut list);
        assert_eq!(list[0].id, "s_b");
    }

    #[test]
    fn json_shape_is_camel_case() {
        let json = serde_json::to_value(normalize(song())).unwrap();
        assert!(
            json.get("titleRoman").is_some()
                && json.get("updatedAt").is_some()
                && json.get("tuneUrl").is_some()
        );
    }
}
