//! Tests for the FreeShow reader. Every show here is invented (CLAUDE.md
//! hard rule 10), built to look like real FreeShow files: most slides are
//! named "Verse" or left blank, a few have children, layouts repeat slides.

use serde_json::{Value, json};

use super::*;
use crate::write_freeshow;

/// A text slide as FreeShow stores it.
fn slide(group: &str, global: &str, lines: &[&str]) -> Value {
    json!({
        "group": group,
        "color": null,
        "globalGroup": global,
        "settings": {},
        "notes": "",
        "items": [{
            "style": "top:88px;left:50px;height:904px;width:1820px;",
            "lines": lines.iter().map(|l| json!({ "align": "", "text": [{ "value": l, "style": "font-size: 100px;" }] })).collect::<Vec<_>>()
        }]
    })
}

/// A whole `.show` file: `[id, show]`, layout in the order given.
fn show_file(slides: Value, layout: &[&str], meta: Value) -> Value {
    json!(["abc123", {
        "name": "Show name",
        "category": null,
        "settings": { "activeLayout": "L1", "template": null },
        "timestamps": { "created": 1, "modified": null, "used": null },
        "quickAccess": {},
        "meta": meta,
        "slides": slides,
        "layouts": { "L1": { "name": "Default", "notes": "", "slides": layout.iter().map(|id| json!({ "id": id })).collect::<Vec<_>>() } },
        "media": {}
    }])
}

fn read(value: Value) -> Vec<Imported> {
    read_freeshow(serde_json::from_value(value).expect("the shape is a FreeShow file"))
}

fn one(value: Value) -> Imported {
    let mut songs = read(value);
    assert_eq!(songs.len(), 1);
    songs.remove(0)
}

#[test]
fn every_slide_named_verse_is_its_own_section_and_repeats_become_the_order() {
    let file = show_file(
        json!({
            "a": slide("Verse", "verse", &["First line one", "First line two"]),
            "b": slide("", "verse", &["Second line"]),
            "c": slide("Verse", "verse", &["Third line"]),
        }),
        &["a", "b", "a", "c"],
        json!({ "title": "A Sample Song" }),
    );
    let song = one(file).song;
    assert_eq!(song.title, "A Sample Song");
    assert_eq!(song.lang, "en");
    assert_eq!(
        song.lyrics,
        "Verse 1\nFirst line one\nFirst line two\n\nVerse 2\nSecond line\n\nVerse 3\nThird line"
    );
    assert_eq!(song.order, ["v1", "v2", "v1", "v3"]);
}

#[test]
fn children_are_more_stanzas_of_their_parents_section() {
    let mut parent = slide("Verse", "verse", &["Part one"]);
    parent["children"] = json!(["k1", "k2"]);
    let file = show_file(
        json!({
            "p": parent,
            "k1": slide("", "", &["Part two"]),
            "k2": slide("", "", &["Part three"]),
            "c": slide("Chorus", "chorus", &["Chorus line"]),
        }),
        &["p", "c"],
        json!({ "title": "Children" }),
    );
    let song = one(file).song;
    assert_eq!(
        song.lyrics,
        "Verse 1\nPart one\n\nPart two\n\nPart three\n\nChorus\nChorus line"
    );
    assert!(
        song.order.is_empty(),
        "each section once, as written: no order needed"
    );
}

#[test]
fn nepali_songs_get_nepali_labels_and_kinds_come_from_freeshow() {
    let file = show_file(
        json!({
            "a": slide("", "verse", &["नमूना पहिलो पङ्क्ति"]),
            "b": slide("Chorus", "chorus", &["नमूना कोरस"]),
            "c": slide("", "verse", &["नमूना दोस्रो पद"]),
            "d": slide("Tag", "tag", &["नमूना अन्त"]),
        }),
        &["a", "b", "c", "b", "d"],
        json!({ "title": "नमूना गीत" }),
    );
    let song = one(file).song;
    assert_eq!(song.lang, "ne");
    assert_eq!(
        song.lyrics,
        "पद १\nनमूना पहिलो पङ्क्ति\n\nकोरस\nनमूना कोरस\n\nपद २\nनमूना दोस्रो पद\n\nEnding\nनमूना अन्त"
    );
    assert_eq!(song.order, ["v1", "c1", "v2", "c1", "e1"]);
}

#[test]
fn details_from_the_show() {
    let file = show_file(
        json!({ "a": slide("Verse", "verse", &["A line"]) }),
        &["a"],
        json!({ "title": "", "author": "Writer", "composer": "Composer", "artist": "Singer", "copyright": "[COPYRIGHT]", "CCLI": 1234567, "number": 12 }),
    );
    let song = one(file).song;
    // No title in the details: the show's name.
    assert_eq!(song.title, "Show name");
    assert_eq!(song.authors, ["Writer", "Composer"]);
    assert_eq!(song.copyright, "[COPYRIGHT] (CCLI 1234567)");
    assert_eq!(song.songbooks.len(), 1);
    assert_eq!(song.songbooks[0].name, "FreeShow");
    assert_eq!(song.songbooks[0].entry, "12");

    // The artist only when there is no writer or composer.
    let file = show_file(
        json!({ "a": slide("Verse", "verse", &["A line"]) }),
        &["a"],
        json!({ "title": "T", "artist": "Singer", "author": "", "composer": "" }),
    );
    assert_eq!(one(file).song.authors, ["Singer"]);
}

#[test]
fn styles_media_chords_and_notes_are_dropped_and_said_so() {
    let mut s = slide("Verse", "verse", &[]);
    s["notes"] = json!("A note for the operator");
    s["items"] = json!([
        { "type": "media", "style": "", "src": "C:/pictures/sample.jpg" },
        { "style": "", "lines": [
            // Two text runs make one line; <br> ends a line; other tags go.
            { "align": "", "text": [{ "value": "<b>Bold</b> part", "style": "" }, { "value": " and more", "style": "" }],
              "chords": [{ "id": "x", "pos": 0, "key": "G" }] },
            { "align": "", "text": [{ "value": "One<br>Two", "style": "" }] },
            { "align": "", "text": [{ "value": "   ", "style": "" }] }
        ] }
    ]);
    let imported = one(show_file(
        json!({ "a": s }),
        &["a"],
        json!({ "title": "T" }),
    ));
    assert_eq!(
        imported.song.lyrics,
        "Verse 1\nBold part and more\nOne\nTwo"
    );
    assert!(imported.warnings.contains(&ImportWarning::FreeShowDropped {
        media: true,
        chords: true,
        notes: true
    }));
    assert!(
        !imported
            .warnings
            .contains(&ImportWarning::LooksLikeScripture)
    );
}

#[test]
fn a_plain_song_still_says_its_styles_were_not_kept() {
    let imported = one(show_file(
        json!({ "a": slide("Verse", "verse", &["Line"]) }),
        &["a"],
        json!({ "title": "T" }),
    ));
    assert!(imported.warnings.contains(&ImportWarning::FreeShowDropped {
        media: false,
        chords: false,
        notes: false
    }));
}

#[test]
fn a_bible_passage_is_marked_and_blank_slides_are_skipped() {
    let mut file = show_file(
        json!({
            "blank": slide("", "", &[]),
            "a": slide("Sample 1:1", "", &["Invented verse text"]),
        }),
        &["blank", "a"],
        json!({ "title": "Sample 1:1" }),
    );
    file[1]["reference"] = json!({ "type": "scripture", "data": {} });
    let imported = one(file);
    assert!(
        imported
            .warnings
            .contains(&ImportWarning::LooksLikeScripture)
    );
    assert_eq!(imported.song.lyrics, "Verse 1\nInvented verse text");
}

#[test]
fn preeti_text_is_converted() {
    let file = show_file(
        json!({ "a": slide("Verse", "verse", &["k|e' d]/f] Hof]lt"]) }),
        &["a"],
        json!({ "title": "k|e' d]/f]" }),
    );
    let imported = one(file);
    assert!(
        imported
            .warnings
            .contains(&ImportWarning::ConvertedFromPreeti)
    );
    assert_eq!(imported.song.lang, "ne");
    assert!(imported.song.lyrics.starts_with("पद १\n"));
}

#[test]
fn a_project_gives_its_songs_in_service_order_and_skips_other_items() {
    let show = |title: &str| {
        let file = show_file(
            json!({ "a": slide("Verse", "verse", &["A line"]) }),
            &["a"],
            json!({ "title": title }),
        );
        file[1].clone()
    };
    let project = json!({
        "project": { "name": "Sunday", "created": 1, "parent": "/", "shows": [
            { "id": "s2", "name": "Second", "type": "show" },
            { "id": "C:/videos/welcome.mp4", "type": "video" },
            { "id": "s1", "name": "First" }
        ] },
        "shows": { "s1": show("First"), "s2": show("Second"), "s3": show("Not in the order") }
    });
    let titles: Vec<String> = read(project).into_iter().map(|i| i.song.title).collect();
    assert_eq!(titles, ["Second", "First", "Not in the order"]);
}

#[test]
fn an_exported_song_reads_back_the_same() {
    // Task 2a-04's check: export, then import, gives the same song.
    let mut song = blank_song();
    song.id = "s_namuna".into();
    song.title = "नमूना गीत".into();
    song.lang = "ne".into();
    song.authors = vec!["A".into(), "B".into()];
    song.copyright = "[COPYRIGHT]".into();
    song.lyrics =
        "पद १\nपहिलो पङ्क्ति\nदोस्रो पङ्क्ति\n\nतेस्रो पङ्क्ति\n\nकोरस\nकोरस पङ्क्ति\n\nपद २\nचौथो पङ्क्ति"
            .into();
    song.order = vec!["v1".into(), "c1".into(), "v2".into(), "c1".into()];

    let exported = write_freeshow(&song, 2, 1);
    let file = json!([exported.id, serde_json::to_value(&exported.show).unwrap()]);
    let back = one(file).song;
    assert_eq!(back.title, song.title);
    assert_eq!(back.lyrics, song.lyrics);
    assert_eq!(back.order, song.order);
    assert_eq!(back.copyright, song.copyright);
    // FreeShow keeps writer and composer apart; the exporter writes them as one.
    assert_eq!(back.authors, ["A, B"]);
}
