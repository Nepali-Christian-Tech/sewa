//! Setting copyright, license, authors, and songbook on many songs at once
//! (task 1d-08). The server applies one `DetailsChange` to every chosen
//! song; this module decides, for each song, whether it changes and how.

use serde::Deserialize;

use crate::{Song, Songbook, normalize};

/// The licenses a change may set. "unknown" is allowed: a draft may say
/// so honestly, and publishing refuses it later.
pub const LICENSES: [&str; 3] = ["permission", "public-domain", "unknown"];

/// What to set. A field that is `None` (or empty text) is left as it is on
/// every song, so one change can fix copyright without touching authors.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DetailsChange {
    pub copyright: Option<String>,
    pub license: Option<String>,
    /// Replaces the song's authors when not empty.
    pub authors: Option<Vec<String>>,
    /// Songbook name; each song keeps its own number in that book.
    pub songbook: Option<String>,
}

impl DetailsChange {
    /// True when the change would set nothing on any song.
    pub fn is_empty(&self) -> bool {
        let blank = |text: &Option<String>| text.as_deref().is_none_or(|t| t.trim().is_empty());
        blank(&self.copyright)
            && blank(&self.license)
            && blank(&self.songbook)
            && self
                .authors
                .as_ref()
                .is_none_or(|list| list.iter().all(|a| a.trim().is_empty()))
    }

    /// The license to set, if any, when it is one the rules know.
    /// `Err` carries the unknown value, so the caller can refuse it.
    pub fn license(&self) -> Result<Option<&str>, String> {
        match self.license.as_deref().map(str::trim) {
            None | Some("") => Ok(None),
            Some(value) if LICENSES.contains(&value) => Ok(Some(value)),
            Some(other) => Err(other.to_string()),
        }
    }
}

/// What happens to one song.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The song with the change applied (already normalized).
    Changed(Box<Song>),
    /// "Only songs with no copyright yet" was asked and this one has one.
    Kept,
    /// The song already says exactly this.
    Same,
}

/// Applies `change` to `song`. With `only_missing`, a song that already has
/// a copyright line is left completely alone: its details were most likely
/// entered by hand, and a bulk change must not overwrite them.
///
/// `song` is borrowed (`&Song`) and the result is a new `Song`: the caller
/// keeps the original, which the server needs to tell "changed" from "same".
pub fn apply(song: &Song, change: &DetailsChange, only_missing: bool) -> Outcome {
    if only_missing && !song.copyright.trim().is_empty() {
        return Outcome::Kept;
    }
    let mut next = song.clone();
    if let Some(copyright) = change.copyright.as_deref().filter(|c| !c.trim().is_empty()) {
        next.copyright = copyright.to_string();
    }
    if let Ok(Some(license)) = change.license() {
        next.license = license.to_string();
    }
    if let Some(authors) = &change.authors {
        let authors: Vec<String> = authors
            .iter()
            .map(|a| a.trim().to_string())
            .filter(|a| !a.is_empty())
            .collect();
        if !authors.is_empty() {
            next.authors = authors;
        }
    }
    if let Some(book) = change.songbook.as_deref().filter(|b| !b.trim().is_empty()) {
        // Keep the song's number; only the first songbook's name changes.
        let entry = next
            .songbooks
            .first()
            .map(|b| b.entry.clone())
            .unwrap_or_default();
        let rest = next.songbooks.iter().skip(1).cloned();
        next.songbooks = std::iter::once(Songbook {
            name: book.to_string(),
            entry,
        })
        .chain(rest)
        .collect();
    }
    // Same NFC and trimming as every other save (CLAUDE.md hard rule 2).
    let next = normalize(next);
    if next == normalize(song.clone()) {
        Outcome::Same
    } else {
        Outcome::Changed(Box::new(next))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use unicode_normalization::UnicodeNormalization;

    // Invented text only (CLAUDE.md hard rule 10).
    fn song(copyright: &str) -> Song {
        normalize(Song {
            id: "s_namuna".into(),
            title: "नमूना".into(),
            title_roman: None,
            lang: "ne".into(),
            songbooks: vec![Songbook {
                name: "Old book".into(),
                entry: "12".into(),
            }],
            authors: vec!["A".into()],
            copyright: copyright.into(),
            license: "unknown".into(),
            tags: vec![],
            tune_url: None,
            key: None,
            lyrics: "पद १\nनमूना पङ्क्ति".into(),
            lyrics_roman: None,
            order: vec![],
            version: 3,
            updated_at: "2026-11-01T00:00:00Z".into(),
        })
    }

    fn change(copyright: &str, license: &str) -> DetailsChange {
        DetailsChange {
            copyright: Some(copyright.into()),
            license: Some(license.into()),
            ..DetailsChange::default()
        }
    }

    fn changed(outcome: Outcome) -> Song {
        match outcome {
            Outcome::Changed(song) => *song,
            other => panic!("expected a change, got {other:?}"),
        }
    }

    #[test]
    fn sets_copyright_and_license() {
        let next = changed(apply(
            &song(""),
            &change("[COPYRIGHT]", "public-domain"),
            true,
        ));
        assert_eq!(next.copyright, "[COPYRIGHT]");
        assert_eq!(next.license, "public-domain");
        assert_eq!(next.authors, ["A"], "authors left alone");
    }

    #[test]
    fn only_missing_keeps_songs_that_have_a_copyright() {
        let c = change("[NEW]", "permission");
        assert_eq!(apply(&song("[OLD]"), &c, true), Outcome::Kept);
        assert_eq!(changed(apply(&song("[OLD]"), &c, false)).copyright, "[NEW]");
        // Only spaces counts as missing.
        assert!(matches!(apply(&song("  "), &c, true), Outcome::Changed(_)));
    }

    #[test]
    fn same_when_nothing_would_differ() {
        let mut s = song("[COPYRIGHT]");
        s.license = "permission".into();
        assert_eq!(
            apply(&s, &change("[COPYRIGHT]", "permission"), false),
            Outcome::Same
        );
    }

    #[test]
    fn empty_fields_change_nothing() {
        let c = DetailsChange {
            copyright: Some("  ".into()),
            authors: Some(vec![" ".into()]),
            ..DetailsChange::default()
        };
        assert!(c.is_empty());
        assert!(DetailsChange::default().is_empty());
        assert_eq!(apply(&song(""), &c, false), Outcome::Same);
    }

    #[test]
    fn songbook_keeps_the_number_and_authors_are_trimmed() {
        let c = DetailsChange {
            songbook: Some("New book".into()),
            authors: Some(vec![" B ".into(), "".into(), "C".into()]),
            ..DetailsChange::default()
        };
        let next = changed(apply(&song(""), &c, false));
        assert_eq!(next.songbooks[0].name, "New book");
        assert_eq!(next.songbooks[0].entry, "12");
        assert_eq!(next.authors, ["B", "C"]);
    }

    #[test]
    fn text_is_stored_as_nfc() {
        // "का" written as two code points in decomposed order still ends up NFC.
        let decomposed = "\u{0915}\u{093E}";
        let next = changed(apply(&song(""), &change(decomposed, ""), false));
        let want: String = decomposed.nfc().collect();
        assert_eq!(next.copyright, want);
    }

    #[test]
    fn unknown_license_is_refused() {
        assert_eq!(change("", "free").license(), Err("free".into()));
        assert_eq!(change("", " permission ").license(), Ok(Some("permission")));
        assert_eq!(change("", "").license(), Ok(None));
    }
}
