//! ChordPro tests. Invented text only (CLAUDE.md hard rule 10).

use super::*;

const SAMPLE: &str = "\
# An invented sample song
{title: Sample Song}
{artist: Sample Writer}
{composer: Sample Composer}
{copyright: [COPYRIGHT]}
{key: G}
{capo: 2}

{start_of_verse}
[G]First sample [C]line
Second line

Third line
{end_of_verse}

{start_of_chorus}
[D]Chorus [G/B]line
{end_of_chorus}

{start_of_verse: Verse 2}
[Em]Another verse
{end_of_verse}

{chorus}
";

#[test]
fn reads_details_sections_chords_and_the_order() {
    let imported = read_chordpro(SAMPLE);
    let song = &imported.song;
    assert_eq!(song.title, "Sample Song");
    assert_eq!(song.authors, ["Sample Writer", "Sample Composer"]);
    assert_eq!(song.copyright, "[COPYRIGHT]");
    assert_eq!(song.key.as_deref(), Some("G"));
    assert_eq!(song.lang, "en");
    assert_eq!(
        song.lyrics,
        "Verse 1\n[G]First sample [C]line\nSecond line\n\nThird line\n\nChorus\n[D]Chorus [G/B]line\n\nVerse 2\n[Em]Another verse"
    );
    // The chorus sung again at the end.
    assert_eq!(song.order, ["v1", "c1", "v2", "c1"]);
    // An unknown directive is left out, with a warning.
    assert!(imported.warnings.contains(&ImportWarning::UnknownField {
        name: "capo".into()
    }));
    assert_eq!(imported.problem, None);
}

#[test]
fn reads_sections_named_in_comments_and_text_outside_sections() {
    let text = "{t: नमूना गीत}\n[G]बाहिरको पङ्क्ति\n\n{c: कोरस}\n[C]कोरस पङ्क्ति\n{comment: an ordinary note}\nअर्को पङ्क्ति";
    let song = read_chordpro(text).song;
    assert_eq!(song.title, "नमूना गीत");
    assert_eq!(song.lang, "ne");
    // Text before any section is a verse; a comment that names a section starts it;
    // a comment that does not is left out.
    assert_eq!(
        song.lyrics,
        "पद १\n[G]बाहिरको पङ्क्ति\n\nकोरस\n[C]कोरस पङ्क्ति\nअर्को पङ्क्ति"
    );
    assert!(
        song.order.is_empty(),
        "sung once, as written: no order needed"
    );
}

#[test]
fn a_key_the_app_does_not_know_is_left_out() {
    let song = read_chordpro("{title: T}\n{key: Gmaj7}\nA line").song;
    assert_eq!(song.key, None);
}

#[test]
fn writes_and_reads_back_the_same_song() {
    let song = read_chordpro(SAMPLE).song;
    let written = write_chordpro(&song);
    assert!(
        written.starts_with("{title: Sample Song}\n{artist: Sample Writer}\n"),
        "{written}"
    );
    assert!(written.contains("{key: G}"));
    assert!(written.contains("{start_of_chorus: Chorus}\n[D]Chorus [G/B]line\n{end_of_chorus}"));
    // The chorus sung again is written as {chorus}, not a second copy.
    assert_eq!(written.matches("{start_of_chorus").count(), 1);
    assert!(written.trim_end().ends_with("{chorus}"));

    let back = read_chordpro(&written).song;
    assert_eq!(back.lyrics, song.lyrics);
    assert_eq!(back.order, song.order);
    assert_eq!(back.key, song.key);
    assert_eq!(back.authors, song.authors);
}

#[test]
fn a_brace_in_a_detail_does_not_end_the_directive() {
    let mut song = read_chordpro(SAMPLE).song;
    song.title = "A {braced} title".into();
    assert!(write_chordpro(&song).starts_with("{title: A {braced) title}"));
}
