//! Writing songs out (task 1b-08): plain text and OpenLyrics 0.9. Both are
//! read back by this crate's readers into the same song (tested below).

use quick_xml::escape::escape;
use songs::Song;

/// Songs as plain text: each one the `tools/song-import` header, `---`,
/// and the lyrics; songs separated by a line of `===`.
///
/// Plain text keeps only the first songbook and has no place for
/// romanized lyrics; use OpenLyrics or the full backup to keep everything.
pub fn write_plain_text(songs: &[Song]) -> String {
    songs
        .iter()
        .map(plain_song)
        .collect::<Vec<_>>()
        .join("\n===\n")
}

fn plain_song(song: &Song) -> String {
    // `mut` because we add lines one by one. `push` with a `format!`
    // builds each line as a new String the Vec then owns.
    let mut lines: Vec<String> = vec![format!("title: {}", one_line(&song.title))];
    if let Some(roman) = &song.title_roman {
        lines.push(format!("title-roman: {}", one_line(roman)));
    }
    lines.push(format!("lang: {}", song.lang));
    if let Some(book) = song.songbooks.first() {
        if !book.name.is_empty() {
            lines.push(format!("songbook: {}", one_line(&book.name)));
        }
        if !book.entry.is_empty() {
            lines.push(format!("number: {}", one_line(&book.entry)));
        }
    }
    for author in &song.authors {
        lines.push(format!("author: {}", one_line(author)));
    }
    if !song.copyright.is_empty() {
        lines.push(format!("copyright: {}", one_line(&song.copyright)));
    }
    lines.push(format!("license: {}", song.license));
    if !song.order.is_empty() {
        lines.push(format!("order: {}", song.order.join(" ")));
    }
    if !song.tags.is_empty() {
        lines.push(format!("tags: {}", one_line(&song.tags.join(", "))));
    }
    if let Some(url) = &song.tune_url {
        lines.push(format!("tune: {}", one_line(url)));
    }
    if let Some(key) = &song.key {
        lines.push(format!("key: {}", one_line(key)));
    }
    lines.push("---".into());
    lines.push(song.lyrics.clone());
    lines.join("\n") + "\n"
}

/// A header value must stay on its line.
fn one_line(text: &str) -> String {
    text.replace(['\r', '\n'], " ")
}

/// One song as an OpenLyrics 0.9 file. `modified` is the time to record
/// (ISO 8601), passed in so the output is the same in tests.
pub fn write_openlyrics(song: &Song, modified: &str) -> String {
    let mut x = String::new();
    x.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    x.push_str(&format!(
        "<song xmlns=\"http://openlyrics.info/namespace/2009/song\" version=\"0.9\" createdIn=\"webpresent\" modifiedIn=\"webpresent\" modifiedDate=\"{}\">\n",
        escape(modified)
    ));
    x.push_str("  <properties>\n    <titles>\n");
    x.push_str(&format!(
        "      <title lang=\"{}\">{}</title>\n",
        escape(&song.lang),
        escape(&song.title)
    ));
    // `translit="en"`: the same language written in English letters.
    if let Some(roman) = &song.title_roman {
        x.push_str(&format!(
            "      <title lang=\"{}\" translit=\"en\">{}</title>\n",
            escape(&song.lang),
            escape(roman)
        ));
    }
    x.push_str("    </titles>\n");
    if !song.authors.is_empty() {
        x.push_str("    <authors>\n");
        for author in &song.authors {
            x.push_str(&format!("      <author>{}</author>\n", escape(author)));
        }
        x.push_str("    </authors>\n");
    }
    if !song.copyright.is_empty() {
        x.push_str(&format!(
            "    <copyright>{}</copyright>\n",
            escape(&song.copyright)
        ));
    }
    if !song.order.is_empty() {
        x.push_str(&format!(
            "    <verseOrder>{}</verseOrder>\n",
            escape(song.order.join(" "))
        ));
    }
    if !song.songbooks.is_empty() {
        x.push_str("    <songbooks>\n");
        for book in &song.songbooks {
            x.push_str(&format!(
                "      <songbook name=\"{}\" entry=\"{}\"/>\n",
                escape(&book.name),
                escape(&book.entry)
            ));
        }
        x.push_str("    </songbooks>\n");
    }
    if !song.tags.is_empty() {
        x.push_str("    <themes>\n");
        for tag in &song.tags {
            x.push_str(&format!("      <theme>{}</theme>\n", escape(tag)));
        }
        x.push_str("    </themes>\n");
    }
    if let Some(key) = &song.key {
        x.push_str(&format!("    <key>{}</key>\n", escape(key)));
    }
    x.push_str("  </properties>\n  <lyrics>\n");
    verses(&mut x, &song.lyrics, &song.lang, None);
    if let Some(roman) = &song.lyrics_roman {
        verses(&mut x, roman, &song.lang, Some("en"));
    }
    x.push_str("  </lyrics>\n</song>\n");
    x
}

/// One line, escaped, with its chords as `<chord name="G"/>` at their places.
fn line_with_chords(line: &str, chords: Option<&Vec<lyrics::ChordAt>>) -> String {
    let Some(chords) = chords.filter(|c| !c.is_empty()) else {
        return escape(line).into_owned();
    };
    let letters: Vec<char> = line.chars().collect();
    let mut out = String::new();
    let mut from = 0;
    for chord in chords {
        let at = chord.at.min(letters.len());
        let piece: String = letters[from..at].iter().collect();
        out.push_str(&escape(&piece));
        out.push_str(&format!("<chord name=\"{}\"/>", escape(&chord.chord)));
        from = at;
    }
    let rest: String = letters[from..].iter().collect();
    out.push_str(&escape(&rest));
    out
}

/// Each section of `lyrics` as a `<verse>`, each stanza as `<lines>`, line
/// breaks as `<br/>`. Labels are not written: the verse name says it.
fn verses(x: &mut String, lyrics: &str, lang: &str, translit: Option<&str>) {
    let parsed = lyrics::parse(lyrics);
    for section in parsed.sections {
        let translit = translit.map_or(String::new(), |t| format!(" translit=\"{t}\""));
        x.push_str(&format!(
            "    <verse name=\"{}\" lang=\"{}\"{}>\n",
            escape(&section.name),
            escape(lang),
            translit
        ));
        for stanza in section.stanzas {
            // Chords (task 2c-01) go back in as OpenLyrics <chord name="G"/> elements.
            let chords = stanza.chords.as_ref();
            let lines: Vec<String> = stanza
                .lines
                .iter()
                .enumerate()
                .map(|(i, l)| line_with_chords(l, chords.and_then(|c| c.get(i))))
                .collect();
            x.push_str(&format!("      <lines>{}</lines>\n", lines.join("<br/>")));
        }
        x.push_str("    </verse>\n");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{read_openlyrics, read_plain_text};
    use songs::Songbook;

    // Invented sample text only (CLAUDE.md hard rule 10).
    fn sample() -> Song {
        let mut song = crate::blank_song();
        song.id = "s_namuna-git".into();
        song.title = "नमूना गीत".into();
        song.title_roman = Some("Namuna git".into());
        song.lang = "ne".into();
        song.songbooks = vec![Songbook {
            name: "Sample & Book".into(),
            entry: "7".into(),
        }];
        song.authors = vec!["A <one>".into(), "B".into()];
        song.copyright = "Invented \"sample\"".into();
        song.license = "permission".into();
        song.tags = vec!["Praise".into()];
        song.lyrics = "पद १\nपहिलो पङ्क्ति\nदोस्रो पङ्क्ति\n\nतेस्रो पङ्क्ति\n\nकोरस\nकोरस पङ्क्ति".into();
        song.lyrics_roman = Some(
            "Pad 1\nPahilo pankti\nDosro pankti\n\nTesro pankti\n\nKoras\nKoras pankti".into(),
        );
        song.order = vec!["v1".into(), "c1".into(), "v1".into()];
        song
    }

    /// Section names and their lines: what a slide shows, whatever the labels.
    fn shape(lyrics: &str) -> Vec<(String, Vec<Vec<String>>)> {
        lyrics::parse(lyrics)
            .sections
            .into_iter()
            .map(|s| (s.name, s.stanzas.into_iter().map(|st| st.lines).collect()))
            .collect()
    }

    #[test]
    fn plain_text_reads_back_the_same() {
        let mut second = sample();
        second.title = "Second Sample".into();
        second.title_roman = None;
        second.lang = "en".into();
        // Chords stay in the lyrics text, in ChordPro brackets (task 2c-01).
        second.lyrics = "Verse 1\n[G]A [C/E]line".into();
        second.lyrics_roman = None;
        second.order = vec![];
        second.tune_url = Some("https://example.org/tune".into());
        second.key = Some("Bb".into());
        let text = write_plain_text(&[sample(), second.clone()]);
        let back = read_plain_text(&text);
        assert_eq!(back.len(), 2);
        let first = &back[0].song;
        let original = sample();
        assert_eq!(first.title, original.title);
        assert_eq!(first.title_roman, original.title_roman);
        assert_eq!(first.songbooks, original.songbooks);
        assert_eq!(first.authors, original.authors);
        assert_eq!(first.copyright, original.copyright);
        assert_eq!(first.license, original.license);
        assert_eq!(first.tags, original.tags);
        assert_eq!(first.order, original.order);
        assert_eq!(first.lyrics, original.lyrics);
        assert!(back[0].warnings.is_empty(), "{:?}", back[0].warnings);
        assert_eq!(back[1].song.title, "Second Sample");
        assert_eq!(back[1].song.tune_url, second.tune_url);
        assert_eq!(back[1].song.key, second.key);
        assert_eq!(back[1].song.lyrics, second.lyrics);
    }

    #[test]
    fn openlyrics_reads_back_the_same() {
        let xml = write_openlyrics(&sample(), "2026-12-01T00:00:00Z");
        assert!(xml.contains("<songbook name=\"Sample &amp; Book\" entry=\"7\"/>"));
        assert!(xml.contains("<lines>पहिलो पङ्क्ति<br/>दोस्रो पङ्क्ति</lines>"));
        let back = read_openlyrics(&xml).unwrap();
        let original = sample();
        let song = &back.song;
        assert_eq!(song.title, original.title);
        assert_eq!(song.title_roman, original.title_roman);
        assert_eq!(song.lang, "ne");
        assert_eq!(song.songbooks, original.songbooks);
        assert_eq!(song.authors, original.authors);
        assert_eq!(song.copyright, original.copyright);
        assert_eq!(song.tags, original.tags);
        assert_eq!(song.order, original.order);
        assert_eq!(shape(&song.lyrics), shape(&original.lyrics));
        assert_eq!(
            shape(song.lyrics_roman.as_deref().unwrap()),
            shape(original.lyrics_roman.as_deref().unwrap())
        );
        assert!(back.warnings.is_empty(), "{:?}", back.warnings);
    }

    #[test]
    fn chords_and_key_go_through_openlyrics_and_back() {
        // Invented text only (CLAUDE.md hard rule 10).
        let mut song = sample();
        // "कोरस १": how the OpenLyrics reader labels a chorus.
        song.lyrics = "पद १\n[G]पहिलो [C/E]पङ्क्ति\nदोस्रो पङ्क्ति\n\nकोरस १\n[D]कोरस & नमूना".into();
        song.lyrics_roman = None;
        song.order = vec![];
        song.key = Some("G".into());
        let xml = write_openlyrics(&song, "2026-12-02T00:00:00Z");
        assert!(xml.contains("<key>G</key>"));
        assert!(
            xml.contains("<chord name=\"G\"/>पहिलो <chord name=\"C/E\"/>पङ्क्ति"),
            "{xml}"
        );
        // No ChordPro brackets in the XML text itself.
        assert!(!xml.contains("[G]"));
        let back = read_openlyrics(&xml).unwrap().song;
        assert_eq!(back.lyrics, song.lyrics);
        assert_eq!(back.key.as_deref(), Some("G"));
    }
}
