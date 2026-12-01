//! Bible importer: USFM files in, the app's Bible JSON out
//! (docs/DATA_SHAPES.md section 3).
//!
//! The library part is pure: it takes parsed books and the translation's
//! metadata and returns the data to write. `main.rs` does the file reading
//! and writing, which keeps everything here easy to unit test.

pub mod books;
pub mod usfm;
pub mod words;

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use unicode_normalization::UnicodeNormalization;

use crate::usfm::ParsedBook;

/// `translation.json`, written by hand next to the USFM files.
///
/// `deny_unknown_fields` turns a typo like `"licence"` into an error
/// instead of a silently missing value.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Metadata {
    pub id: String,
    pub name: String,
    pub lang: String,
    pub license: String,
    /// Optional per-book changes, keyed by USFM code.
    #[serde(default)]
    pub books: BTreeMap<String, BookOverride>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BookOverride {
    /// Replaces the name taken from `\toc2` or `\h`.
    pub name: Option<String>,
    /// Added to the aliases, for example romanized `"yuhanna"`.
    #[serde(default)]
    pub aliases: Vec<String>,
}

/// `manifest.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Manifest {
    pub id: String,
    pub name: String,
    pub lang: String,
    pub license: String,
    pub books: Vec<ManifestBook>,
}

/// `rename_all = "camelCase"` writes `name_en` as `nameEn` in the JSON.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestBook {
    pub id: String,
    pub name: String,
    pub name_en: String,
    pub aliases: Vec<String>,
    pub chapters: usize,
}

/// One row of `bible/index.json`, the translations the app can offer
/// (task 2a-01). Read back from each translation's `manifest.json`, whose
/// other fields serde skips.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexEntry {
    pub id: String,
    pub name: String,
    pub lang: String,
}

/// The index in a stable order (by id), each translation once.
pub fn build_index(mut entries: Vec<IndexEntry>) -> Vec<IndexEntry> {
    entries.sort_by(|a, b| a.id.cmp(&b.id));
    entries.dedup_by(|a, b| a.id == b.id);
    entries
}

/// `<BOOK>.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BookFile {
    pub book: String,
    pub chapters: Vec<Vec<String>>,
}

/// Everything to write, plus notes for the person running the tool.
#[derive(Debug)]
pub struct Output {
    pub manifest: Manifest,
    pub books: Vec<BookFile>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum BuildError {
    #[error("translation.json: \"{0}\" is empty")]
    EmptyField(&'static str),
    #[error("translation.json: id {0:?} may only use letters, digits, '-' and '_'")]
    BadId(String),
    #[error("book {0} has no chapters")]
    NoChapters(String),
    #[error("book {0} is in more than one file")]
    DuplicateBook(String),
    #[error("book {0} has no name: add \\toc2 or \\h to its file, or a name in translation.json")]
    MissingName(String),
    #[error("translation.json lists book {0}, but no input file has it")]
    UnusedOverride(String),
    #[error("no Bible books were found in the input")]
    NoBooks,
}

/// Builds the manifest and book files.
///
/// `Vec<ParsedBook>` is taken by value (moved in), so the verse text moves
/// into the output without being copied.
pub fn build(meta: &Metadata, parsed: Vec<ParsedBook>) -> Result<Output, BuildError> {
    let id = meta.id.trim();
    for (field, value) in [
        ("id", id),
        ("name", meta.name.trim()),
        ("lang", meta.lang.trim()),
        ("license", meta.license.trim()),
    ] {
        if value.is_empty() {
            return Err(BuildError::EmptyField(field));
        }
    }
    if !id
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(BuildError::BadId(id.to_string()));
    }
    for code in meta.books.keys() {
        if !parsed.iter().any(|book| &book.code == code) {
            return Err(BuildError::UnusedOverride(code.clone()));
        }
    }

    let mut warnings = Vec::new();
    // (canonical position, manifest row, book file)
    let mut rows: Vec<(usize, ManifestBook, BookFile)> = Vec::new();
    let mut seen = HashSet::new();

    for book in parsed {
        let Some((position, info)) = books::find(&book.code) else {
            warnings.push(format!(
                "skipped {}: not one of the 66 books this app supports",
                book.code
            ));
            continue;
        };
        if !seen.insert(book.code.clone()) {
            return Err(BuildError::DuplicateBook(book.code));
        }
        if book.chapters.is_empty() {
            return Err(BuildError::NoChapters(book.code));
        }

        let extra = meta.books.get(&book.code).cloned().unwrap_or_default();
        let name = extra
            .name
            .as_deref()
            .map(nfc)
            .filter(|n| !n.is_empty())
            .or_else(|| book.names.short.clone())
            .or_else(|| book.names.header.clone())
            .or_else(|| book.names.long.clone())
            .ok_or_else(|| BuildError::MissingName(book.code.clone()))?;

        let aliases = aliases(&name, book.names.abbrev.as_deref(), &extra.aliases);

        let count = book.chapters.len();
        if count != usize::from(info.chapters) {
            warnings.push(format!(
                "{}: {count} chapters, usually {}; check the source if this is unexpected",
                book.code, info.chapters
            ));
        }

        rows.push((
            position,
            ManifestBook {
                id: book.code.clone(),
                name,
                name_en: info.name_en.to_string(),
                aliases,
                chapters: count,
            },
            BookFile {
                book: book.code,
                chapters: book.chapters,
            },
        ));
    }

    if rows.is_empty() {
        return Err(BuildError::NoBooks);
    }
    rows.sort_by_key(|(position, _, _)| *position);

    // `unzip` cannot split three ways, so build the two lists by hand.
    let mut manifest_books = Vec::with_capacity(rows.len());
    let mut files = Vec::with_capacity(rows.len());
    for (_, row, file) in rows {
        manifest_books.push(row);
        files.push(file);
    }

    Ok(Output {
        manifest: Manifest {
            id: id.to_string(),
            name: nfc(&meta.name),
            lang: meta.lang.trim().to_string(),
            license: nfc(&meta.license),
            books: manifest_books,
        },
        books: files,
        warnings,
    })
}

/// The `\toc3` abbreviation plus the extra aliases: trimmed, NFC,
/// lowercase, without duplicates or a copy of the name itself.
fn aliases(name: &str, abbrev: Option<&str>, extra: &[String]) -> Vec<String> {
    let name = name.to_lowercase();
    let mut out: Vec<String> = Vec::new();
    for alias in abbrev.into_iter().chain(extra.iter().map(String::as_str)) {
        let alias = nfc(alias).to_lowercase();
        if !alias.is_empty() && alias != name && !out.contains(&alias) {
            out.push(alias);
        }
    }
    out
}

fn nfc(text: &str) -> String {
    text.trim().nfc().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::usfm::BookNames;

    fn meta() -> Metadata {
        Metadata {
            id: "sample".into(),
            name: "नमूना अनुवाद".into(),
            lang: "ne".into(),
            license: "Test only".into(),
            books: BTreeMap::new(),
        }
    }

    fn book(code: &str, short: Option<&str>, chapters: usize) -> ParsedBook {
        ParsedBook {
            code: code.into(),
            names: BookNames {
                short: short.map(Into::into),
                abbrev: Some("Ab".into()),
                ..BookNames::default()
            },
            chapters: vec![vec!["text".to_string()]; chapters],
            warnings: vec![],
        }
    }

    #[test]
    fn sorts_books_canonically_and_fills_manifest() {
        let out = build(
            &meta(),
            vec![
                book("JHN", Some("यूहन्ना"), 21),
                book("GEN", Some("उत्पत्ति"), 50),
            ],
        )
        .unwrap();
        let ids: Vec<_> = out.manifest.books.iter().map(|b| b.id.as_str()).collect();
        assert_eq!(ids, ["GEN", "JHN"]);
        assert_eq!(out.books[0].book, "GEN");
        let john = &out.manifest.books[1];
        assert_eq!(john.name, "यूहन्ना");
        assert_eq!(john.name_en, "John");
        assert_eq!(john.aliases, ["ab"]);
        assert_eq!(john.chapters, 21);
        assert!(out.warnings.is_empty(), "{:?}", out.warnings);
    }

    #[test]
    fn manifest_json_matches_data_shapes() {
        let out = build(&meta(), vec![book("OBA", Some("ओबदिया"), 1)]).unwrap();
        let json = serde_json::to_value(&out.manifest).unwrap();
        assert_eq!(
            json,
            serde_json::json!({
                "id": "sample", "name": "नमूना अनुवाद", "lang": "ne", "license": "Test only",
                "books": [{ "id": "OBA", "name": "ओबदिया", "nameEn": "Obadiah",
                            "aliases": ["ab"], "chapters": 1 }]
            })
        );
        let file = serde_json::to_value(&out.books[0]).unwrap();
        assert_eq!(
            file,
            serde_json::json!({ "book": "OBA", "chapters": [["text"]] })
        );
    }

    #[test]
    fn overrides_name_and_adds_aliases() {
        let mut m = meta();
        m.books.insert(
            "JHN".into(),
            BookOverride {
                name: Some("यूहन्ना".into()),
                aliases: vec!["Yuhanna".into(), "ab".into(), "यूहन्ना".into()],
            },
        );
        let out = build(&m, vec![book("JHN", Some("other"), 21)]).unwrap();
        assert_eq!(out.manifest.books[0].name, "यूहन्ना");
        assert_eq!(out.manifest.books[0].aliases, ["ab", "yuhanna"]);
    }

    #[test]
    fn falls_back_through_header_names() {
        let mut b = book("JHN", None, 21);
        b.names.header = Some("हेडर".into());
        let out = build(&meta(), vec![b]).unwrap();
        assert_eq!(out.manifest.books[0].name, "हेडर");
    }

    #[test]
    fn warns_on_unusual_chapter_count_and_skips_unknown_books() {
        let out = build(
            &meta(),
            vec![book("MAL", Some("मलाकी"), 3), book("TOB", Some("x"), 1)],
        )
        .unwrap();
        assert_eq!(out.manifest.books.len(), 1);
        assert_eq!(out.warnings.len(), 2);
        assert!(out.warnings[0].contains("usually 4"));
        assert!(out.warnings[1].contains("skipped TOB"));
    }

    #[test]
    fn errors() {
        let two = vec![book("JHN", Some("a"), 21), book("JHN", Some("a"), 21)];
        assert_eq!(
            build(&meta(), two).unwrap_err(),
            BuildError::DuplicateBook("JHN".into())
        );
        assert_eq!(
            build(&meta(), vec![book("JHN", None, 21)]).unwrap_err(),
            BuildError::MissingName("JHN".into())
        );
        assert_eq!(build(&meta(), vec![]).unwrap_err(), BuildError::NoBooks);
        assert_eq!(
            build(&meta(), vec![book("JHN", Some("a"), 0)]).unwrap_err(),
            BuildError::NoChapters("JHN".into())
        );

        let mut m = meta();
        m.license = "  ".into();
        assert_eq!(
            build(&m, vec![]).unwrap_err(),
            BuildError::EmptyField("license")
        );
        let mut m = meta();
        m.id = "../x".into();
        assert_eq!(
            build(&m, vec![]).unwrap_err(),
            BuildError::BadId("../x".into())
        );
        let mut m = meta();
        m.books.insert("ROM".into(), BookOverride::default());
        assert_eq!(
            build(&m, vec![book("JHN", Some("a"), 21)]).unwrap_err(),
            BuildError::UnusedOverride("ROM".into())
        );
    }

    #[test]
    fn metadata_rejects_unknown_fields() {
        let bad = r#"{"id":"x","name":"x","lang":"ne","licence":"x"}"#;
        assert!(serde_json::from_str::<Metadata>(bad).is_err());
    }

    #[test]
    fn index_is_sorted_and_has_each_translation_once() {
        let entry = |id: &str| IndexEntry {
            id: id.into(),
            name: format!("[{id}]"),
            lang: "en".into(),
        };
        let index = build_index(vec![entry("sample-en"), entry("sample"), entry("sample")]);
        let ids: Vec<_> = index.iter().map(|e| e.id.as_str()).collect();
        assert_eq!(ids, ["sample", "sample-en"]);
    }
}
