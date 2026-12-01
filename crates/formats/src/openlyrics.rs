//! OpenLyrics XML (https://docs.openlyrics.org), versions 0.7 to 0.9.
//!
//! What is read:
//!
//! - `properties`: `titles/title` (one with a `translit` attribute becomes
//!   the romanized title), `authors/author`, `copyright`,
//!   `songbooks/songbook@name/@entry`, `verseOrder`, `themes/theme` (tags).
//! - `lyrics/verse@name`: each verse becomes a section with a label line
//!   (`v1` → `Verse 1` or `पद १`, `c` → `Chorus` or `कोरस`, `b` → `Bridge`,
//!   `p` → `Pre-chorus`, `e` → `Ending`, `i` → `Intro`). Several `lines` in
//!   one verse become stanzas. `<br/>` and 0.7's `<line>` end a line.
//!   A `<chord>` becomes a ChordPro chord in the lyrics, `[G]` (task 2c-01):
//!   its `name`, or for 0.9 its `root` and `bass` (a 0.9 `structure`, a
//!   coded chord quality, is not read, so such a chord keeps only its root).
//!   `<comment>` text is left out; text inside 0.9 chords and formatting
//!   `<tag>`s is kept.
//! - `properties/key` becomes the song's key when it is one the app knows.
//! - Verses with a `translit` attribute become the romanized lyrics; verses
//!   in another language than the first are a translation and are skipped.
//!
//! The verse order is mapped from OpenLyrics names to the app's names by
//! position: the n-th verse written is the n-th section the lyrics parser
//! finds.

use quick_xml::Reader;
use quick_xml::XmlVersion;
use quick_xml::escape::resolve_predefined_entity;
use quick_xml::events::{BytesStart, Event};
use songs::Songbook;

use crate::{FileError, ImportWarning, Imported, blank_song, finish};

/// One `<verse>` as written.
#[derive(Debug, Default)]
struct Verse {
    name: String,
    lang: Option<String>,
    translit: bool,
    /// One string per `<lines>`, lines joined with `\n`.
    blocks: Vec<String>,
}

#[derive(Debug, Default)]
struct Title {
    text: String,
    translit: bool,
}

/// Reads one OpenLyrics file. A file holds one song.
pub fn read_openlyrics(xml: &str) -> Result<Imported, FileError> {
    let mut reader = Reader::from_str(xml.trim_start_matches('\u{feff}'));

    // Where we are: element local names from the root down.
    let mut path: Vec<String> = Vec::new();
    let mut seen_song = false;
    let mut titles: Vec<Title> = Vec::new();
    let mut authors: Vec<String> = Vec::new();
    let mut copyright = String::new();
    let mut songbooks: Vec<Songbook> = Vec::new();
    let mut verse_order = String::new();
    let mut themes: Vec<String> = Vec::new();
    let mut verses: Vec<Verse> = Vec::new();
    let mut key = String::new();
    // Text inside <comment> or a chord name is skipped while this is > 0.
    let mut skipping = 0usize;

    loop {
        let event = reader.read_event().map_err(|e| FileError::BadXml {
            position: reader.error_position(),
            message: e.to_string(),
        })?;
        match event {
            Event::Start(start) => {
                let name = local_name(&start);
                if name == "song" {
                    seen_song = true;
                }
                open(
                    &name,
                    &start,
                    &path,
                    &mut titles,
                    &mut authors,
                    &mut themes,
                    &mut verses,
                );
                if name == "comment" && in_lines(&path) {
                    skipping += 1;
                }
                // 0.9: <chord root="G">text</chord>; the chord comes before its text.
                if name == "chord"
                    && in_lines(&path)
                    && let Some(chord) = chord_text(&start)
                {
                    push_text(&mut verses, &format!("[{chord}]"));
                }
                path.push(name);
            }
            Event::Empty(start) => {
                let name = local_name(&start);
                if name == "song" {
                    seen_song = true;
                }
                match name.as_str() {
                    "songbook" => {
                        let book = Songbook {
                            name: attribute(&start, "name").unwrap_or_default(),
                            entry: attribute(&start, "entry").unwrap_or_default(),
                        };
                        songbooks.push(book);
                    }
                    "br" if in_lines(&path) => push_text(&mut verses, "\n"),
                    "chord" if in_lines(&path) => {
                        if let Some(chord) = chord_text(&start) {
                            push_text(&mut verses, &format!("[{chord}]"));
                        }
                    }
                    _ => {}
                }
            }
            Event::End(end) => {
                let name = end.local_name().as_ref().to_string();
                path.pop();
                if name == "comment" && in_lines(&path) {
                    skipping = skipping.saturating_sub(1);
                }
                // 0.7: each <line> is one line.
                if name == "line" && in_lines(&path) {
                    push_text(&mut verses, "\n");
                }
            }
            Event::Text(text) => {
                let content = text.xml_content(XmlVersion::Implicit1_0);
                take_text(
                    &path,
                    skipping,
                    &content,
                    &mut titles,
                    &mut authors,
                    &mut copyright,
                    &mut verse_order,
                    &mut themes,
                    &mut verses,
                    &mut key,
                );
            }
            Event::CData(data) => {
                let content = data.into_inner().into_owned();
                take_text(
                    &path,
                    skipping,
                    &content,
                    &mut titles,
                    &mut authors,
                    &mut copyright,
                    &mut verse_order,
                    &mut themes,
                    &mut verses,
                    &mut key,
                );
            }
            Event::GeneralRef(reference) => {
                // `&amp;` and friends, or `&#2325;` / `&#x915;`, arrive on their own.
                let resolved = match reference.resolve_char_ref() {
                    Ok(Some(c)) => c.to_string(),
                    _ => resolve_predefined_entity(&reference.into_inner())
                        .unwrap_or("")
                        .to_string(),
                };
                take_text(
                    &path,
                    skipping,
                    &resolved,
                    &mut titles,
                    &mut authors,
                    &mut copyright,
                    &mut verse_order,
                    &mut themes,
                    &mut verses,
                    &mut key,
                );
            }
            // quick-xml does not complain about elements left open at the end.
            Event::Eof if !path.is_empty() => {
                return Err(FileError::BadXml {
                    position: reader.buffer_position(),
                    message: format!("<{}> is not closed", path.last().map_or("", String::as_str)),
                });
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if !seen_song {
        return Err(FileError::NotOpenLyrics);
    }
    Ok(build(
        titles,
        authors,
        copyright,
        songbooks,
        verse_order,
        themes,
        verses,
        key,
    ))
}

fn local_name(start: &BytesStart) -> String {
    start.local_name().as_ref().to_string()
}

/// An attribute's value by local name, with entities resolved.
fn attribute(start: &BytesStart, wanted: &str) -> Option<String> {
    start
        .attributes()
        .flatten()
        .find(|a| a.key.local_name().as_ref() == wanted)
        .and_then(|a| {
            a.normalized_value(XmlVersion::Implicit1_0)
                .ok()
                .map(|v| v.into_owned())
        })
}

fn in_lines(path: &[String]) -> bool {
    path.iter().any(|p| p == "lines")
}

/// An element starts: make room for what it holds.
fn open(
    name: &str,
    start: &BytesStart,
    path: &[String],
    titles: &mut Vec<Title>,
    authors: &mut Vec<String>,
    themes: &mut Vec<String>,
    verses: &mut Vec<Verse>,
) {
    let parent = path.last().map(String::as_str);
    match (parent, name) {
        (Some("titles"), "title") => titles.push(Title {
            text: String::new(),
            translit: attribute(start, "translit").is_some(),
        }),
        (Some("authors"), "author") => authors.push(String::new()),
        (Some("themes"), "theme") => themes.push(String::new()),
        (Some("lyrics"), "verse") => verses.push(Verse {
            name: attribute(start, "name").unwrap_or_default(),
            lang: attribute(start, "lang"),
            translit: attribute(start, "translit").is_some(),
            blocks: Vec::new(),
        }),
        (Some("verse"), "lines") => {
            if let Some(verse) = verses.last_mut() {
                verse.blocks.push(String::new());
            }
        }
        _ => {}
    }
}

/// A `<chord>` as ChordPro text: its `name`, or its `root` and `bass`
/// (OpenLyrics 0.9). None when it is not a chord the app can read.
fn chord_text(start: &BytesStart) -> Option<String> {
    let name = attribute(start, "name").filter(|n| lyrics::is_chord(n));
    let built = attribute(start, "root").map(|root| match attribute(start, "bass") {
        Some(bass) => format!("{root}/{bass}"),
        None => root,
    });
    name.or(built.filter(|c| lyrics::is_chord(c)))
}

/// Text goes to whatever element we are in.
#[allow(clippy::too_many_arguments)]
fn take_text(
    path: &[String],
    skipping: usize,
    text: &str,
    titles: &mut [Title],
    authors: &mut [String],
    copyright: &mut String,
    verse_order: &mut String,
    themes: &mut [String],
    verses: &mut [Verse],
    key: &mut String,
) {
    if in_lines(path) {
        // Inside <lines>: newlines in the XML are just layout; a real line
        // break is <br/>. Chord names are attributes, so they never arrive
        // here; comments are skipped.
        if skipping == 0 {
            let collapsed = collapse_spaces(text);
            push_text(verses, &collapsed);
        }
        return;
    }
    let target = match path.last().map(String::as_str) {
        Some("title") => titles.last_mut().map(|t| &mut t.text),
        Some("author") => authors.last_mut(),
        Some("copyright") => Some(copyright),
        Some("verseOrder") => Some(verse_order),
        Some("theme") => themes.last_mut(),
        Some("key") => Some(key),
        _ => None,
    };
    if let Some(target) = target {
        target.push_str(text);
    }
}

fn push_text(verses: &mut [Verse], text: &str) {
    if let Some(block) = verses.last_mut().and_then(|v| v.blocks.last_mut()) {
        block.push_str(text);
    }
}

/// Any run of spaces, tabs, and newlines becomes one space.
fn collapse_spaces(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut space = false;
    for c in text.chars() {
        if c.is_whitespace() {
            space = true;
        } else {
            if space {
                out.push(' ');
            }
            space = false;
            out.push(c);
        }
    }
    if space {
        out.push(' ');
    }
    out
}

// One argument per piece the reader collects, like `take_text` above.
#[allow(clippy::too_many_arguments)]
fn build(
    titles: Vec<Title>,
    authors: Vec<String>,
    copyright: String,
    songbooks: Vec<Songbook>,
    verse_order: String,
    themes: Vec<String>,
    verses: Vec<Verse>,
    key: String,
) -> Imported {
    let mut song = blank_song();
    let mut warnings = Vec::new();

    let main_title = titles.iter().find(|t| !t.translit).or(titles.first());
    song.title = main_title
        .map(|t| t.text.trim().to_string())
        .unwrap_or_default();
    song.title_roman = titles
        .iter()
        .find(|t| t.translit)
        .map(|t| t.text.trim().to_string());
    song.authors = authors;
    song.copyright = copyright.trim().to_string();
    song.songbooks = songbooks;
    song.tags = themes;
    // A key the app does not know (OpenLyrics allows any text) is left out.
    let key = key.trim();
    song.key = lyrics::is_key(key).then(|| key.to_string());

    // The song's language is the first verse's (or none, to be guessed).
    let main_lang = verses
        .iter()
        .find(|v| !v.translit)
        .and_then(|v| v.lang.clone());
    let mut skipped: Vec<String> = Vec::new();
    let mut kept: Vec<&Verse> = Vec::new();
    let mut roman: Vec<&Verse> = Vec::new();
    for verse in &verses {
        if verse.translit {
            roman.push(verse);
        } else if verse.lang.is_some() && verse.lang != main_lang {
            let lang = verse.lang.clone().unwrap_or_default();
            if !skipped.contains(&lang) {
                skipped.push(lang);
            }
        } else {
            kept.push(verse);
        }
    }
    for lang in skipped {
        warnings.push(ImportWarning::OtherLanguageSkipped { lang });
    }
    song.lang = main_lang.clone().unwrap_or_default();
    let devanagari_labels = song.lang == "ne"
        || (song.lang.is_empty()
            && kept.iter().any(|v| {
                v.blocks
                    .iter()
                    .any(|b| b.chars().any(|c| ('\u{0900}'..='\u{097F}').contains(&c)))
            }));

    let mut changed: Vec<String> = Vec::new();
    song.lyrics = lyrics_text(&kept, devanagari_labels, &mut changed);
    for name in changed {
        warnings.push(ImportWarning::VerseTypeChanged { name });
    }
    if !roman.is_empty() {
        song.lyrics_roman = Some(lyrics_text(&roman, false, &mut Vec::new()));
    }

    // Map the OpenLyrics order (`v1 c v2 c`) to the app's section names.
    let parsed = lyrics::parse(&song.lyrics);
    let with_text: Vec<&&Verse> = kept.iter().filter(|v| has_text(v)).collect();
    for written in verse_order.split_whitespace() {
        let position = with_text.iter().position(|v| same_verse(&v.name, written));
        match position.and_then(|i| parsed.sections.get(i)) {
            Some(section) => song.order.push(section.name.clone()),
            // finish() reports names that are not sections.
            None => song.order.push(written.to_lowercase()),
        }
    }
    finish(song, warnings)
}

fn has_text(verse: &Verse) -> bool {
    verse.blocks.iter().any(|b| !b.trim().is_empty())
}

/// `c` and `c1` are the same verse in OpenLyrics orders.
fn same_verse(name: &str, written: &str) -> bool {
    let norm = |s: &str| {
        let s = s.to_lowercase();
        if s.len() == 1 { format!("{s}1") } else { s }
    };
    norm(name) == norm(written)
}

/// The app's lyrics text: a label line, then each block's lines, blocks
/// separated by a blank line, sections by a blank line.
fn lyrics_text(verses: &[&Verse], devanagari: bool, changed: &mut Vec<String>) -> String {
    let mut sections: Vec<String> = Vec::new();
    for verse in verses.iter().filter(|v| has_text(v)) {
        let mut text = label_for(&verse.name, devanagari, changed);
        for block in &verse.blocks {
            let lines: Vec<&str> = block
                .split('\n')
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .collect();
            if lines.is_empty() {
                continue;
            }
            if !text.ends_with('\n') {
                text.push('\n');
            }
            text.push_str(&lines.join("\n"));
            text.push('\n');
            text.push('\n');
        }
        sections.push(text.trim_end().to_string());
    }
    sections.join("\n\n")
}

/// `v2` → `Verse 2` (or `पद २`), `c` → `Chorus`. Unknown types become verses.
fn label_for(name: &str, devanagari: bool, changed: &mut Vec<String>) -> String {
    let name = name.trim().to_lowercase();
    let letter = name.chars().next().unwrap_or('v');
    let number: String = name.chars().skip(1).filter(char::is_ascii_digit).collect();
    let word = match (letter, devanagari) {
        ('v', true) => "पद",
        ('v', false) => "Verse",
        ('c', true) => "कोरस",
        ('c', false) => "Chorus",
        ('b', _) => "Bridge",
        ('p', _) => "Pre-chorus",
        ('e', _) => "Ending",
        ('i', _) => "Intro",
        (_, true) => {
            changed.push(name.clone());
            "पद"
        }
        (_, false) => {
            changed.push(name.clone());
            "Verse"
        }
    };
    // An unknown type keeps no number, so it cannot clash with a real verse.
    let known = matches!(letter, 'v' | 'c' | 'b' | 'p' | 'e' | 'i');
    if number.is_empty() || !known {
        word.to_string()
    } else if devanagari {
        format!("{word} {}", devanagari_digits(&number))
    } else {
        format!("{word} {number}")
    }
}

fn devanagari_digits(number: &str) -> String {
    number
        .chars()
        .map(|c| {
            c.to_digit(10)
                .and_then(|d| char::from_u32(0x0966 + d))
                .unwrap_or(c)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Invented sample lines only (CLAUDE.md hard rule 10).
    const SAMPLE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<song xmlns="http://openlyrics.info/namespace/2009/song" version="0.9" createdIn="Test">
  <properties>
    <titles>
      <title lang="ne">नमूना गीत</title>
      <title lang="ne" translit="en">Namuna Git</title>
    </titles>
    <authors><author>Sample Author</author><author type="words">Second &amp; Third</author></authors>
    <copyright>Invented sample</copyright>
    <songbooks><songbook name="Sample Book" entry="12"/></songbooks>
    <verseOrder>v1 c v2 c</verseOrder>
    <themes><theme>Praise</theme></themes>
  </properties>
  <lyrics>
    <verse name="v1" lang="ne">
      <lines>पहिलो <chord root="G"/>नमूना पङ्क्ति<br/>दोस्रो
        नमूना पङ्क्ति<comment>soft</comment></lines>
      <lines>तेस्रो पङ्क्ति</lines>
    </verse>
    <verse name="c" lang="ne"><lines><chord root="D">को</chord>रस नमूना</lines></verse>
    <verse name="c" lang="ne" translit="en"><lines>Koras namuna</lines></verse>
    <verse name="v2" lang="ne"><lines><![CDATA[चौथो पङ्क्ति]]></lines></verse>
    <verse name="v1" lang="en"><lines>A translated sample</lines></verse>
  </lyrics>
</song>"#;

    #[test]
    fn reads_a_full_song() {
        let imported = read_openlyrics(SAMPLE).unwrap();
        let song = &imported.song;
        assert_eq!(song.title, "नमूना गीत");
        assert_eq!(song.title_roman.as_deref(), Some("Namuna Git"));
        assert_eq!(song.lang, "ne");
        assert_eq!(song.authors, vec!["Sample Author", "Second & Third"]);
        assert_eq!(song.copyright, "Invented sample");
        assert_eq!(
            song.songbooks,
            vec![Songbook {
                name: "Sample Book".into(),
                entry: "12".into()
            }]
        );
        assert_eq!(song.tags, vec!["Praise"]);
        assert_eq!(
            song.lyrics,
            // The chords become ChordPro chords at their places (task 2c-01).
            "पद १\nपहिलो [G]नमूना पङ्क्ति\nदोस्रो नमूना पङ्क्ति\n\nतेस्रो पङ्क्ति\n\nकोरस\n[D]कोरस नमूना\n\nपद २\nचौथो पङ्क्ति"
        );
        assert_eq!(song.lyrics_roman.as_deref(), Some("Chorus\nKoras namuna"));
        assert_eq!(song.order, vec!["v1", "c1", "v2", "c1"]);
        assert_eq!(
            imported.warnings,
            vec![ImportWarning::OtherLanguageSkipped { lang: "en".into() }]
        );
        assert_eq!(imported.problem, None);
    }

    #[test]
    fn reads_version_07_lines_and_entities() {
        let xml = r#"<song><properties><titles><title>Sample &#x41;</title></titles></properties>
          <lyrics><verse name="o1"><lines><line>One</line><line>Two &lt;x&gt;</line></lines></verse></lyrics></song>"#;
        let imported = read_openlyrics(xml).unwrap();
        assert_eq!(imported.song.title, "Sample A");
        assert_eq!(imported.song.lang, "en");
        assert_eq!(imported.song.lyrics, "Verse\nOne\nTwo <x>");
        assert_eq!(
            imported.warnings,
            vec![ImportWarning::VerseTypeChanged { name: "o1".into() }]
        );
    }

    #[test]
    fn refuses_broken_or_foreign_xml() {
        assert!(matches!(
            read_openlyrics("<song><lyrics></song>"),
            Err(FileError::BadXml { .. })
        ));
        assert_eq!(
            read_openlyrics("<html></html>").unwrap_err(),
            FileError::NotOpenLyrics
        );
        assert!(matches!(
            read_openlyrics("<song>"),
            Err(FileError::BadXml { .. })
        ));
    }
}
