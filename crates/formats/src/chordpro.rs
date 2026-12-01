//! ChordPro (task 2c-01): the plain-text format most chord sheets are
//! shared in (https://www.chordpro.org). One song per file.
//!
//! Read: lyric lines as they are (their `[G]` chords are the app's own
//! chord form); `{title}` / `{t}`, `{artist}` and `{composer}` (authors),
//! `{copyright}`, `{key}`; sections from `{start_of_verse}` / `{sov}`,
//! `{start_of_chorus}` / `{soc}`, `{start_of_bridge}` / `{sob}` (a label
//! after the colon is kept when the app knows it), or from a
//! `{comment: Verse 2}` / `{c: …}` that names a section; `{chorus}` sings
//! the last chorus again, which becomes the song order. Lines starting with
//! `#` are comments. Other directives are left out with a warning.
//!
//! Written: the same directives, the sections in the song order, each with
//! its label; a chorus sung again is written as `{chorus}`.

use lyrics::{ChordAt, parse, parse_label};
use songs::Song;

use crate::{ImportWarning, Imported, blank_song, finish, has_devanagari};

/// A directive line, `{name}` or `{name: value}`: its name (lower case) and value.
fn directive(line: &str) -> Option<(String, String)> {
    let inner = line.strip_prefix('{')?.strip_suffix('}')?;
    let (name, value) = match inner.split_once(':') {
        Some((name, value)) => (name, value.trim()),
        None => (inner, ""),
    };
    Some((name.trim().to_lowercase(), value.to_string()))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Verse,
    Chorus,
    Bridge,
}

impl Kind {
    fn word(self, nepali: bool) -> &'static str {
        match (self, nepali) {
            (Kind::Verse, true) => "पद",
            (Kind::Verse, false) => "Verse",
            (Kind::Chorus, true) => "कोरस",
            (Kind::Chorus, false) => "Chorus",
            (Kind::Bridge, _) => "Bridge",
        }
    }
}

/// A verse number: Devanagari digits in a Nepali song (पद १), else Latin.
fn number(n: usize, nepali: bool) -> String {
    let digits = n.to_string();
    if !nepali {
        return digits;
    }
    digits
        .chars()
        .map(|d| char::from_u32(0x0966 + d.to_digit(10).unwrap_or(0)).unwrap_or(d))
        .collect()
}

/// One section as read: its label line and its lines (blank lines kept).
struct Block {
    label: String,
    lines: Vec<String>,
    chorus: bool,
}

/// The song in a ChordPro file.
pub fn read_chordpro(text: &str) -> Imported {
    let mut song = blank_song();
    let mut warnings = Vec::new();
    let nepali = has_devanagari(text);

    let mut blocks: Vec<Block> = Vec::new();
    // Which written section each sung part is, in order (for `{chorus}`).
    let mut sung: Vec<usize> = Vec::new();
    // An open {start_of_…} section, or None for text outside one.
    let mut open: Option<usize> = None;
    let mut counts = [0usize; 3];
    let mut unknown: Vec<String> = Vec::new();

    let mut start =
        |kind: Kind, value: &str, blocks: &mut Vec<Block>, sung: &mut Vec<usize>| -> usize {
            let index = match kind {
                Kind::Verse => 0,
                Kind::Chorus => 1,
                Kind::Bridge => 2,
            };
            counts[index] += 1;
            // A label the app knows is kept; otherwise the kind and its number.
            let label = if !value.is_empty() && parse_label(value).is_some() {
                value.to_string()
            } else if kind == Kind::Verse {
                format!("{} {}", kind.word(nepali), number(counts[index], nepali))
            } else {
                kind.word(nepali).to_string()
            };
            blocks.push(Block {
                label,
                lines: Vec::new(),
                chorus: kind == Kind::Chorus,
            });
            sung.push(blocks.len() - 1);
            blocks.len() - 1
        };

    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with('#') {
            continue;
        }
        if let Some((name, value)) = directive(line) {
            match name.as_str() {
                "title" | "t" => song.title = value,
                "artist" | "composer" | "lyricist" => {
                    if !value.is_empty() {
                        song.authors.push(value);
                    }
                }
                "copyright" => song.copyright = value,
                "key" => song.key = Some(value),
                "start_of_verse" | "sov" => {
                    open = Some(start(Kind::Verse, &value, &mut blocks, &mut sung))
                }
                "start_of_chorus" | "soc" => {
                    open = Some(start(Kind::Chorus, &value, &mut blocks, &mut sung))
                }
                "start_of_bridge" | "sob" => {
                    open = Some(start(Kind::Bridge, &value, &mut blocks, &mut sung))
                }
                "end_of_verse" | "eov" | "end_of_chorus" | "eoc" | "end_of_bridge" | "eob" => {
                    open = None
                }
                // Sing the last chorus again.
                "chorus" => {
                    if let Some(last) = blocks.iter().rposition(|b| b.chorus) {
                        sung.push(last);
                    }
                }
                // A comment that names a section starts one (a common way to write sections).
                "comment" | "c" | "comment_italic" | "ci" | "comment_box" | "cb" => {
                    if parse_label(&value).is_some() {
                        let kind = match parse_label(&value).map(|l| l.kind) {
                            Some(lyrics::SectionKind::Chorus) => Kind::Chorus,
                            Some(lyrics::SectionKind::Bridge) => Kind::Bridge,
                            _ => Kind::Verse,
                        };
                        open = Some(start(kind, &value, &mut blocks, &mut sung));
                    }
                }
                other => {
                    if !unknown.iter().any(|u| u == other) {
                        unknown.push(other.to_string());
                    }
                }
            }
            continue;
        }
        // A lyric line (or a blank line, which ends a stanza). Text outside
        // any section starts a verse of its own, open until the next
        // directive; blank lines outside a section are nothing.
        let index = match open {
            Some(index) => index,
            None if line.is_empty() => continue,
            None => {
                let index = start(Kind::Verse, "", &mut blocks, &mut sung);
                open = Some(index);
                index
            }
        };
        blocks[index].lines.push(line.to_string());
    }

    for name in unknown {
        warnings.push(ImportWarning::UnknownField { name });
    }

    // The lyrics: each section's label line, then its lines.
    let mut parts = Vec::new();
    for block in &blocks {
        let body = block.lines.join("\n");
        parts.push(format!("{}\n{}", block.label, body.trim_matches('\n')));
    }
    song.lyrics = parts.join("\n\n");

    // The parser names the written sections; the order is what was sung,
    // kept only when it differs from singing each section once.
    let names: Vec<String> = parse(&song.lyrics)
        .sections
        .into_iter()
        .map(|s| s.name)
        .collect();
    let order: Vec<String> = sung.iter().filter_map(|&i| names.get(i).cloned()).collect();
    if order != names {
        song.order = order;
    }
    if let Some(key) = &song.key
        && !lyrics::is_key(key)
    {
        song.key = None;
    }
    finish(song, warnings)
}

/// One line with its chords put back as `[G]` at their places.
fn with_chords(text: &str, chords: Option<&Vec<ChordAt>>) -> String {
    let Some(chords) = chords.filter(|c| !c.is_empty()) else {
        return text.to_string();
    };
    let letters: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut from = 0;
    for chord in chords {
        let at = chord.at.min(letters.len());
        out.extend(&letters[from..at]);
        out.push('[');
        out.push_str(&chord.chord);
        out.push(']');
        from = at;
    }
    out.extend(&letters[from..]);
    out
}

/// The song as a ChordPro file.
pub fn write_chordpro(song: &Song) -> String {
    let mut out = vec![format!("{{title: {}}}", one_line(&song.title))];
    for author in &song.authors {
        out.push(format!("{{artist: {}}}", one_line(author)));
    }
    if !song.copyright.is_empty() {
        out.push(format!("{{copyright: {}}}", one_line(&song.copyright)));
    }
    if let Some(key) = &song.key {
        out.push(format!("{{key: {key}}}"));
    }
    let parsed = parse(&song.lyrics);
    let names: Vec<&str> = if song.order.is_empty() {
        parsed.sections.iter().map(|s| s.name.as_str()).collect()
    } else {
        song.order.iter().map(String::as_str).collect()
    };
    let mut written: Vec<&str> = Vec::new();
    for name in names {
        let Some(section) = parsed.sections.iter().find(|s| s.name == name) else {
            continue;
        };
        let chorus = name.starts_with('c');
        out.push(String::new());
        if chorus && written.contains(&name) {
            out.push("{chorus}".into());
            continue;
        }
        written.push(name);
        let (start, end) = match name.chars().next() {
            Some('c') => ("start_of_chorus", "end_of_chorus"),
            Some('b') => ("start_of_bridge", "end_of_bridge"),
            _ => ("start_of_verse", "end_of_verse"),
        };
        let label = section.label.clone().unwrap_or_else(|| {
            if song.lang == "ne" {
                "पद १"
            } else {
                "Verse 1"
            }
            .to_string()
        });
        out.push(format!("{{{start}: {label}}}"));
        for (s, stanza) in section.stanzas.iter().enumerate() {
            if s > 0 {
                out.push(String::new());
            }
            for (i, line) in stanza.lines.iter().enumerate() {
                out.push(with_chords(
                    line,
                    stanza.chords.as_ref().and_then(|c| c.get(i)),
                ));
            }
        }
        out.push(format!("{{{end}}}"));
    }
    out.join("\n") + "\n"
}

/// A directive value must stay on its line, and not close the directive early.
fn one_line(text: &str) -> String {
    text.replace(['\r', '\n'], " ").replace('}', ")")
}

#[cfg(test)]
mod tests;
