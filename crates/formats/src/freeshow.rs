//! Writing a song as a FreeShow show (task 2a-04). FreeShow
//! (<https://freeshow.app>, open source) keeps each song as a `.show` file:
//! JSON, `[showId, show]`.
//!
//! The shape follows FreeShow's own types and its text converter
//! (`src/types/Show.ts`, `src/frontend/converters/txt.ts`):
//! - each section is one *parent* slide with a `group` (its label) and,
//!   when the section needs more than one slide, `children` (more slide ids);
//! - a slide's text is one text item whose `lines` are the slide's lines;
//! - the layout lists parent slides only, in the song order, so a chorus
//!   sung twice is the same slide id listed twice.
//!
//! Slides are built with the same slide builder as the projector, from the
//! operator's lines per slide, so FreeShow shows the song the way this app
//! does. The text stays plain: no styles beyond FreeShow's default size.
//!
//! This crate has no JSON library (it is also built to WASM for the import
//! screen, and smaller is better). The writer returns the show as Rust
//! values that serde turns into a JavaScript object; the app writes the
//! JSON with the browser's own `JSON.stringify`.

use std::collections::BTreeMap;

use lyrics::{build_slides, parse};
use serde::Serialize;
use songs::Song;

/// FreeShow's default text box (its `DEFAULT_ITEM_STYLE`) and font size.
const ITEM_STYLE: &str = "top:88px;left:50px;height:904px;width:1820px;";
const TEXT_STYLE: &str = "font-size: 100px;";

/// The file is `[id, show]`; FreeShow's reader takes the id from the
/// outside, not from the show.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ShowFile {
    pub id: String,
    pub show: Show,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Show {
    pub name: String,
    /// No category: FreeShow puts it under none.
    pub category: Option<String>,
    pub private: bool,
    pub settings: ShowSettings,
    pub timestamps: Timestamps,
    pub quick_access: BTreeMap<String, String>,
    pub meta: Meta,
    pub slides: BTreeMap<String, ShowSlide>,
    pub layouts: BTreeMap<String, Layout>,
    /// Text only: no media.
    pub media: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShowSettings {
    pub active_layout: String,
    /// None: FreeShow uses its default template.
    pub template: Option<String>,
}

/// Milliseconds since 1970, as FreeShow stores them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Timestamps {
    pub created: u64,
    pub modified: Option<u64>,
    pub used: Option<u64>,
}

/// FreeShow's song details. Empty ones are left out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Meta {
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub copyright: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShowSlide {
    /// The section label on a parent slide; None on its children.
    pub group: Option<String>,
    pub color: Option<String>,
    /// FreeShow's kind of section (verse, chorus, ...), when it has one for ours.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub global_group: Option<String>,
    /// More slides of the same section, in order (parent slides only).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub children: Option<Vec<String>>,
    pub settings: BTreeMap<String, String>,
    pub notes: String,
    pub items: Vec<Item>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Item {
    #[serde(rename = "type")]
    pub kind: String,
    pub style: String,
    pub lines: Vec<Line>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Line {
    pub align: String,
    pub text: Vec<TextRun>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TextRun {
    pub value: String,
    pub style: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Layout {
    pub name: String,
    pub notes: String,
    pub slides: Vec<LayoutSlide>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LayoutSlide {
    pub id: String,
}

/// FreeShow's kind for one of our section names (`v1`, `c1`, ...). Only
/// the kinds seen in FreeShow's source are used; an ending or intro keeps
/// its label as the group, without a kind.
fn global_group(section_name: &str) -> Option<String> {
    let kind = match section_name.chars().next()? {
        'v' => "verse",
        'c' => "chorus",
        'p' => "pre_chorus",
        'b' => "bridge",
        _ => return None,
    };
    Some(kind.to_string())
}

/// The label shown for a section: as written, or "Verse 1" / "पद १" for
/// the verse a song starts with when it has no label line.
fn group_label(label: Option<&str>, lang: &str) -> String {
    match label {
        Some(text) => text.to_string(),
        None if lang == "ne" => "पद १".to_string(),
        None => "Verse 1".to_string(),
    }
}

/// A slide with these lines and nothing else (no group: a child slide).
/// `..text_slide(...)` above fills the other fields of a parent slide.
fn text_slide(lines: &[String]) -> ShowSlide {
    ShowSlide {
        group: None,
        color: None,
        global_group: None,
        children: None,
        settings: BTreeMap::new(),
        notes: String::new(),
        items: vec![Item {
            kind: "text".into(),
            style: ITEM_STYLE.into(),
            lines: lines
                .iter()
                .map(|text| Line {
                    align: String::new(),
                    text: vec![TextRun {
                        value: text.clone(),
                        style: TEXT_STYLE.into(),
                    }],
                })
                .collect(),
        }],
    }
}

/// The song as a FreeShow show. `lines_per_slide` is the operator's (2, 4,
/// or 6); `created_ms` is the time to record (milliseconds since 1970).
pub fn write_freeshow(song: &Song, lines_per_slide: usize, created_ms: u64) -> ShowFile {
    let parsed = parse(&song.lyrics);
    let deck = build_slides(&parsed, &song.order, lines_per_slide.max(1));

    // Slide ids only need to be unique within the show. The show id is made
    // from the song id, so exporting a song again replaces it in FreeShow.
    let show_id = format!("webpresent-{}", song.id);
    let layout_id = "layout".to_string();

    // A section's first pass becomes a parent slide plus children; a later
    // pass through the same section only lists the parent again.
    let mut parent_of: BTreeMap<String, String> = BTreeMap::new();
    let mut slides: BTreeMap<String, ShowSlide> = BTreeMap::new();
    let mut layout: Vec<LayoutSlide> = Vec::new();
    // The parent of the pass being read, or None while skipping a repeat.
    let mut current: Option<String> = None;

    for slide in &deck.slides {
        if slide.index_in_section == 0 {
            if let Some(parent) = parent_of.get(&slide.section_name) {
                layout.push(LayoutSlide { id: parent.clone() });
                current = None;
                continue;
            }
            let id = format!("slide{}", slides.len() + 1);
            let label = parsed
                .sections
                .iter()
                .find(|s| s.name == slide.section_name)
                .and_then(|s| s.label.as_deref());
            slides.insert(
                id.clone(),
                ShowSlide {
                    group: Some(group_label(label, &song.lang)),
                    global_group: global_group(&slide.section_name),
                    ..text_slide(&slide.lines)
                },
            );
            parent_of.insert(slide.section_name.clone(), id.clone());
            layout.push(LayoutSlide { id: id.clone() });
            current = Some(id);
        } else if let Some(parent_id) = &current {
            // A further slide of a first pass: a child of its parent.
            let id = format!("slide{}", slides.len() + 1);
            slides.insert(id.clone(), text_slide(&slide.lines));
            if let Some(parent) = slides.get_mut(parent_id) {
                parent.children.get_or_insert_with(Vec::new).push(id);
            }
        }
    }

    let non_empty = |text: &str| (!text.is_empty()).then(|| text.to_string());
    let book = song.songbooks.first();
    let show = Show {
        name: song.title.clone(),
        category: None,
        private: false,
        settings: ShowSettings {
            active_layout: layout_id.clone(),
            template: None,
        },
        timestamps: Timestamps {
            created: created_ms,
            modified: None,
            used: None,
        },
        quick_access: BTreeMap::new(),
        meta: Meta {
            title: song.title.clone(),
            author: non_empty(&song.authors.join(", ")),
            copyright: non_empty(&song.copyright),
            number: book.and_then(|b| non_empty(&b.entry)),
        },
        slides,
        layouts: BTreeMap::from([(
            layout_id,
            Layout {
                name: "Default".into(),
                notes: String::new(),
                slides: layout,
            },
        )]),
        media: BTreeMap::new(),
    };
    ShowFile { id: show_id, show }
}

#[cfg(test)]
mod tests {
    use super::*;
    use songs::Songbook;

    // Invented sample text only (CLAUDE.md hard rule 10).
    fn sample() -> Song {
        let mut song = crate::blank_song();
        song.id = "s_namuna-git".into();
        song.title = "नमूना गीत".into();
        song.lang = "ne".into();
        song.songbooks = vec![Songbook {
            name: "Sample Book".into(),
            entry: "7".into(),
        }];
        song.authors = vec!["A".into(), "B".into()];
        song.copyright = "[COPYRIGHT]".into();
        // Verse 1: a two-line stanza and a one-line stanza; then a chorus.
        song.lyrics = "पद १\nपहिलो पङ्क्ति\nदोस्रो पङ्क्ति\n\nतेस्रो पङ्क्ति\n\nकोरस\nकोरस पङ्क्ति".into();
        song.order = vec!["v1".into(), "c1".into(), "v1".into()];
        song
    }

    fn text_of(slide: &ShowSlide) -> Vec<&str> {
        slide.items[0]
            .lines
            .iter()
            .map(|l| l.text[0].value.as_str())
            .collect()
    }

    #[test]
    fn sections_become_parent_slides_with_children_in_song_order() {
        let file = write_freeshow(&sample(), 2, 1_700_000_000_000);
        let show = &file.show;
        assert_eq!(file.id, "webpresent-s_namuna-git");

        // At 2 lines per slide, verse 1 needs two slides: a parent and a child.
        let verse = &show.slides["slide1"];
        assert_eq!(verse.group.as_deref(), Some("पद १"));
        assert_eq!(verse.global_group.as_deref(), Some("verse"));
        assert_eq!(verse.children.as_deref(), Some(&["slide2".to_string()][..]));
        assert_eq!(text_of(verse), ["पहिलो पङ्क्ति", "दोस्रो पङ्क्ति"]);
        let child = &show.slides["slide2"];
        assert_eq!(child.group, None);
        assert_eq!(text_of(child), ["तेस्रो पङ्क्ति"]);
        let chorus = &show.slides["slide3"];
        assert_eq!(chorus.group.as_deref(), Some("कोरस"));
        assert_eq!(chorus.global_group.as_deref(), Some("chorus"));
        assert_eq!(show.slides.len(), 3, "the repeated verse adds no slides");

        // The layout lists parents only; verse 1 sung again is listed again.
        let order: Vec<&str> = show.layouts["layout"]
            .slides
            .iter()
            .map(|s| s.id.as_str())
            .collect();
        assert_eq!(order, ["slide1", "slide3", "slide1"]);
        assert_eq!(show.settings.active_layout, "layout");
    }

    #[test]
    fn lines_per_slide_decides_the_slides() {
        // At 4 lines per slide all three verse lines fit on one slide: no children.
        let file = write_freeshow(&sample(), 4, 0);
        assert_eq!(file.show.slides["slide1"].children, None);
        assert_eq!(text_of(&file.show.slides["slide1"]).len(), 3);
        assert_eq!(file.show.slides.len(), 2);
    }

    #[test]
    fn details_and_an_unlabelled_first_verse() {
        let mut song = sample();
        song.lang = "en".into();
        song.lyrics = "A first line\n\nChorus\nA chorus line\n\nEnding\nThe end".into();
        song.order = vec![];
        let file = write_freeshow(&song, 2, 5);
        let show = &file.show;
        // No label line: the first verse is named for the song's language.
        assert_eq!(show.slides["slide1"].group.as_deref(), Some("Verse 1"));
        // An ending keeps its label but has no FreeShow kind.
        assert_eq!(show.slides["slide3"].group.as_deref(), Some("Ending"));
        assert_eq!(show.slides["slide3"].global_group, None);
        assert_eq!(show.meta.title, "नमूना गीत");
        assert_eq!(show.meta.author.as_deref(), Some("A, B"));
        assert_eq!(show.meta.copyright.as_deref(), Some("[COPYRIGHT]"));
        assert_eq!(show.meta.number.as_deref(), Some("7"));
        assert_eq!(show.timestamps.created, 5);
    }

    #[test]
    fn json_uses_freeshows_key_names() {
        let json = serde_json::to_value(write_freeshow(&sample(), 2, 1).show).unwrap();
        assert_eq!(json["settings"]["activeLayout"], "layout");
        assert!(json["settings"]["template"].is_null());
        assert!(json["category"].is_null());
        assert_eq!(json["quickAccess"], serde_json::json!({}));
        assert_eq!(json["media"], serde_json::json!({}));
        let slide = &json["slides"]["slide1"];
        assert_eq!(slide["globalGroup"], "verse");
        assert!(slide["color"].is_null());
        assert_eq!(slide["notes"], "");
        assert_eq!(slide["items"][0]["type"], "text");
        assert_eq!(slide["items"][0]["style"], ITEM_STYLE);
        assert_eq!(slide["items"][0]["lines"][0]["align"], "");
        assert_eq!(
            slide["items"][0]["lines"][0]["text"][0]["style"],
            TEXT_STYLE
        );
        // A child slide has no `children` or `globalGroup` key at all.
        assert!(json["slides"]["slide2"].get("children").is_none());
        assert!(json["slides"]["slide2"].get("globalGroup").is_none());
        // Empty details are left out.
        let mut bare = sample();
        bare.copyright.clear();
        let bare = serde_json::to_value(write_freeshow(&bare, 2, 1).show).unwrap();
        assert!(bare["meta"].get("copyright").is_none());
    }
}
