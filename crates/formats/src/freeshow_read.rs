//! Reading FreeShow files (task 2a-03): a `.show` (one song, JSON
//! `[id, show]`) or a `.project` (a service: `{ project, shows }`).
//!
//! FreeShow's model, checked against 3,551 real `.show` files (their
//! structure only; no lyrics were kept) and FreeShow's own source:
//! - the active layout lists the show's slides in the order they are sung;
//! - a *parent* slide (with a `group`) starts a section; its `children` are
//!   more slides of the same section, not listed in the layout;
//! - the same slide listed again in the layout is that section sung again;
//! - most songs name every slide "Verse" (or leave the name blank) and let
//!   FreeShow number them, so slides are never joined by their group name:
//!   each parent slide is its own section.
//!
//! Each slide becomes one stanza (the app re-splits stanzas into slides by
//! the operator's lines per slide). Text styles, media, chords, and notes
//! are dropped, and the song's warnings say so. Every song then goes through
//! `finish`, like the other readers: Preeti conversion, NFC, the draft rules.
//!
//! The browser parses the JSON (this crate has no JSON library, to keep the
//! WASM small) and hands the value over; serde checks its shape here. Every
//! field is optional or has a default, and unknown fields are ignored, so
//! files from other FreeShow versions still read.

use std::collections::BTreeMap;

use lyrics::parse;
use serde::Deserialize;
use serde::de::IgnoredAny;
use songs::Songbook;

use crate::{ImportWarning, Imported, blank_song, finish, has_devanagari};

/// A `.show` file (`[id, show]`) or a `.project` file (`{ project, shows }`).
/// `untagged`: serde tries each shape in turn and takes the first that fits.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum FreeShowFile {
    /// `Box`: a show is much bigger than a project's outer part; keeping it
    /// on the heap keeps every `FreeShowFile` small (a clippy rule).
    Show(String, Box<FsShow>),
    Project(FsProject),
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct FsProject {
    pub project: FsProjectInfo,
    /// Show id → show, the same show object as in a `.show` file.
    pub shows: BTreeMap<String, FsShow>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct FsProjectInfo {
    /// The service order: songs, media, sections, and more.
    pub shows: Vec<FsProjectItem>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct FsProjectItem {
    pub id: String,
    /// "show" for songs (often left out); media and other items have their own types.
    #[serde(rename = "type")]
    pub kind: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct FsShow {
    pub name: Option<Text>,
    pub meta: FsMeta,
    pub settings: FsSettings,
    pub slides: BTreeMap<String, FsSlide>,
    pub layouts: BTreeMap<String, FsLayout>,
    /// Set on shows FreeShow made from a Bible passage.
    pub reference: Option<IgnoredAny>,
}

/// FreeShow's song details. Values are usually text, sometimes numbers.
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct FsMeta {
    pub title: Option<Text>,
    pub author: Option<Text>,
    pub composer: Option<Text>,
    pub artist: Option<Text>,
    pub copyright: Option<Text>,
    #[serde(rename = "CCLI")]
    pub ccli: Option<Text>,
    pub number: Option<Text>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FsSettings {
    pub active_layout: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct FsLayout {
    pub slides: Vec<FsLayoutSlide>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct FsLayoutSlide {
    pub id: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FsSlide {
    pub group: Option<String>,
    pub global_group: Option<String>,
    pub children: Option<Vec<String>>,
    pub notes: Option<String>,
    pub items: Vec<FsItem>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct FsItem {
    /// Missing or "text" for a text box; "media" for a picture or video.
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub lines: Option<Vec<FsLine>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct FsLine {
    pub text: Vec<FsRun>,
    pub chords: Option<Vec<IgnoredAny>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct FsRun {
    pub value: String,
}

/// Text or a number (song numbers and CCLI numbers are sometimes numbers).
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Text {
    Text(String),
    Number(f64),
}

impl Text {
    fn get(&self) -> String {
        match self {
            Text::Text(text) => text.trim().to_string(),
            // 7.0 → "7"
            Text::Number(n) if n.fract() == 0.0 => format!("{}", *n as i64),
            Text::Number(n) => n.to_string(),
        }
    }
}

/// The non-empty text of an optional detail.
fn text(value: &Option<Text>) -> Option<String> {
    value.as_ref().map(Text::get).filter(|t| !t.is_empty())
}

/// Every song in a FreeShow file, in its order. A project's songs follow
/// the service order; its other items (media, sections) are skipped.
pub fn read_freeshow(file: FreeShowFile) -> Vec<Imported> {
    match file {
        FreeShowFile::Show(_, show) => vec![read_show(&show)],
        FreeShowFile::Project(mut project) => {
            let mut songs = Vec::new();
            for item in &project.project.shows {
                let is_show = item.kind.as_deref().is_none_or(|k| k == "show");
                if let (true, Some(show)) = (is_show, project.shows.remove(&item.id)) {
                    songs.push(read_show(&show));
                }
            }
            // Shows the order does not mention (an older or hand-made file): after them.
            for show in project.shows.values() {
                songs.push(read_show(show));
            }
            songs
        }
    }
}

/// The kind of section a slide starts, from FreeShow's kind or its name.
/// `Ord` lets a kind be a key in a sorted map (the per-kind counts below).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Verse,
    Chorus,
    PreChorus,
    Bridge,
    Ending,
    Intro,
}

fn kind_of(slide: &FsSlide) -> Kind {
    let named = |name: &str| match name.trim().to_lowercase().as_str() {
        "chorus" | "कोरस" => Some(Kind::Chorus),
        "pre_chorus" | "pre-chorus" | "prechorus" => Some(Kind::PreChorus),
        "bridge" => Some(Kind::Bridge),
        "tag" | "outro" | "ending" => Some(Kind::Ending),
        "intro" => Some(Kind::Intro),
        "verse" | "पद" => Some(Kind::Verse),
        _ => None,
    };
    slide
        .global_group
        .as_deref()
        .and_then(named)
        .or_else(|| slide.group.as_deref().and_then(named))
        .unwrap_or(Kind::Verse)
}

/// The label line the app's lyrics parser reads: "पद २", "Chorus", ...
fn label(kind: Kind, number: usize, numbered: bool, nepali: bool) -> String {
    let word = match (kind, nepali) {
        (Kind::Verse, true) => "पद",
        (Kind::Verse, false) => "Verse",
        (Kind::Chorus, true) => "कोरस",
        (Kind::Chorus, false) => "Chorus",
        (Kind::PreChorus, _) => "Pre-chorus",
        (Kind::Bridge, _) => "Bridge",
        (Kind::Ending, _) => "Ending",
        (Kind::Intro, _) => "Intro",
    };
    if !numbered {
        return word.to_string();
    }
    let digits = number.to_string();
    if nepali {
        let devanagari: String = digits
            .chars()
            .map(|d| char::from_u32(0x0966 + d.to_digit(10).unwrap_or(0)).unwrap_or(d))
            .collect();
        format!("{word} {devanagari}")
    } else {
        format!("{word} {digits}")
    }
}

/// A slide's lines: each FreeShow line is one lyric line, its text runs
/// joined. A `<br>` inside a run also ends a line; other HTML tags are removed.
fn slide_lines(slide: &FsSlide, dropped: &mut Dropped) -> Vec<String> {
    let mut lines = Vec::new();
    for item in &slide.items {
        if item.kind.as_deref().is_some_and(|k| k != "text") {
            dropped.media = true;
            continue;
        }
        for line in item.lines.iter().flatten() {
            if line.chords.as_ref().is_some_and(|c| !c.is_empty()) {
                dropped.chords = true;
            }
            let joined: String = line.text.iter().map(|r| r.value.as_str()).collect();
            for part in strip_html(&joined).split('\n') {
                let part = part.trim();
                if !part.is_empty() {
                    lines.push(part.to_string());
                }
            }
        }
    }
    if slide.notes.as_deref().is_some_and(|n| !n.trim().is_empty()) {
        dropped.notes = true;
    }
    lines
}

/// `<br>` becomes a line break; any other tag is removed.
fn strip_html(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('<') {
        out.push_str(&rest[..start]);
        let Some(end) = rest[start..].find('>') else {
            // A lone "<" is text, not a tag.
            out.push_str(&rest[start..]);
            return out;
        };
        let tag = rest[start + 1..start + end].trim().to_lowercase();
        if tag.starts_with("br") {
            out.push('\n');
        }
        rest = &rest[start + end + 1..];
    }
    out.push_str(rest);
    out
}

/// What FreeShow had that the app does not keep, for the song's warning.
#[derive(Default)]
struct Dropped {
    media: bool,
    chords: bool,
    notes: bool,
}

/// One show as one song.
fn read_show(show: &FsShow) -> Imported {
    let mut dropped = Dropped::default();
    // The active layout, or the first one if that is missing.
    let layout = show
        .settings
        .active_layout
        .as_ref()
        .and_then(|id| show.layouts.get(id))
        .or_else(|| show.layouts.values().next());
    let ids: Vec<&str> = layout
        .map(|l| l.slides.iter().map(|s| s.id.as_str()).collect())
        .unwrap_or_default();

    // Sections in the order they first appear: their kind and stanzas.
    let mut sections: Vec<(Kind, Vec<Vec<String>>)> = Vec::new();
    // Slide id → section index; and the sequence sung, as section indexes.
    let mut index_of: BTreeMap<&str, usize> = BTreeMap::new();
    let mut sung: Vec<usize> = Vec::new();
    for id in ids {
        if let Some(&index) = index_of.get(id) {
            sung.push(index);
            continue;
        }
        let Some(slide) = show.slides.get(id) else {
            continue;
        };
        let mut stanzas = vec![slide_lines(slide, &mut dropped)];
        for child in slide.children.iter().flatten() {
            if let Some(child) = show.slides.get(child) {
                stanzas.push(slide_lines(child, &mut dropped));
            }
        }
        stanzas.retain(|s| !s.is_empty());
        if stanzas.is_empty() {
            // A blank slide (a pause before the song, say): nothing to sing.
            continue;
        }
        index_of.insert(id, sections.len());
        sung.push(sections.len());
        sections.push((kind_of(slide), stanzas));
    }

    // Preeti (a legacy font; hard rule 2) is converted here, before the
    // labels are written: `finish` converts whole lyrics, labels included,
    // and would garble an English label such as "Verse 1".
    let lyric_text = sections
        .iter()
        .flat_map(|(_, st)| st.iter().flatten())
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join("\n");
    let from_preeti = preeti::looks_like_preeti(&lyric_text);
    if from_preeti {
        for (_, stanzas) in &mut sections {
            for line in stanzas.iter_mut().flatten() {
                *line = preeti::convert(line);
            }
        }
    }

    // Lyrics: a label line for every section, so the order can name them.
    let all_text: String = sections
        .iter()
        .flat_map(|(_, st)| st.iter().flatten())
        .map(String::as_str)
        .collect();
    let nepali = has_devanagari(&all_text);
    let mut counts: BTreeMap<Kind, usize> = BTreeMap::new();
    for (kind, _) in &sections {
        *counts.entry(*kind).or_default() += 1;
    }
    let mut seen: BTreeMap<Kind, usize> = BTreeMap::new();
    let mut blocks = Vec::new();
    for (kind, stanzas) in &sections {
        let number = {
            let n = seen.entry(*kind).or_default();
            *n += 1;
            *n
        };
        // Verses are always numbered; other kinds only when there are several.
        let numbered = *kind == Kind::Verse || counts[kind] > 1;
        let mut block = vec![label(*kind, number, numbered, nepali)];
        block.push(
            stanzas
                .iter()
                .map(|s| s.join("\n"))
                .collect::<Vec<_>>()
                .join("\n\n"),
        );
        blocks.push(block.join("\n"));
    }
    let lyrics = blocks.join("\n\n");

    // The parser names the sections (v1, c1, ...) in the order written,
    // which is the order of `sections`; the song order uses those names.
    let names: Vec<String> = parse(&lyrics)
        .sections
        .into_iter()
        .map(|s| s.name)
        .collect();
    let order: Vec<String> = sung.iter().filter_map(|&i| names.get(i).cloned()).collect();
    let as_written: Vec<String> = (0..sections.len())
        .filter_map(|i| names.get(i).cloned())
        .collect();

    let mut song = blank_song();
    song.title = text(&show.meta.title)
        .or_else(|| text(&show.name))
        .unwrap_or_default();
    // A Latin-letter title next to Preeti lyrics is almost certainly Preeti too.
    if from_preeti && !has_devanagari(&song.title) {
        song.title = preeti::convert(&song.title);
    }
    song.lyrics = lyrics;
    // Only when it differs from singing each section once, as written.
    song.order = if order == as_written {
        Vec::new()
    } else {
        order
    };
    // Authors: writer and composer; the artist (often the singer) only when neither is given.
    let mut authors: Vec<String> = [&show.meta.author, &show.meta.composer]
        .into_iter()
        .filter_map(text)
        .collect();
    if authors.is_empty() {
        authors.extend(text(&show.meta.artist));
    }
    authors.dedup();
    song.authors = authors;
    // The app has no CCLI field; the number is kept with the copyright line.
    song.copyright = match (text(&show.meta.copyright), text(&show.meta.ccli)) {
        (Some(c), Some(ccli)) => format!("{c} (CCLI {ccli})"),
        (Some(c), None) => c,
        (None, Some(ccli)) => format!("CCLI {ccli}"),
        (None, None) => String::new(),
    };
    // A number needs a songbook name (the draft rules), and FreeShow has
    // none: "FreeShow" for now, which Set details can change for many songs.
    if let Some(number) = text(&show.meta.number) {
        song.songbooks = vec![Songbook {
            name: "FreeShow".into(),
            entry: number,
        }];
    }

    let mut warnings = vec![ImportWarning::FreeShowDropped {
        media: dropped.media,
        chords: dropped.chords,
        notes: dropped.notes,
    }];
    if from_preeti {
        warnings.push(ImportWarning::ConvertedFromPreeti);
    }
    if show.reference.is_some() {
        warnings.push(ImportWarning::LooksLikeScripture);
    }
    finish(song, warnings)
}

#[cfg(test)]
mod tests;
