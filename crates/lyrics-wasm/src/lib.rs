//! Browser bindings for the `lyrics` crate. Kept separate so the core crate
//! has no browser code and the command-line tools can use it as it is.
//!
//! `#[wasm_bindgen]` generates the JavaScript glue: the function becomes
//! importable from TypeScript, and strings and arrays are copied across.

use serde::Serialize;
use wasm_bindgen::prelude::*;

/// Parse lyrics text into sections and stanzas.
/// The caller must pass NFC-normalized text.
#[wasm_bindgen(js_name = parseLyrics)]
pub fn parse_lyrics(text: &str) -> Result<JsValue, JsError> {
    to_js(&lyrics::parse(text))
}

/// Parse lyrics text and build its slides in one call.
#[wasm_bindgen(js_name = buildSlides)]
pub fn build_slides(
    text: &str,
    order: Vec<String>,
    lines_per_slide: usize,
) -> Result<JsValue, JsError> {
    let song = lyrics::parse(text);
    to_js(&lyrics::build_slides(&song, &order, lines_per_slide))
}

/// Write Devanagari in plain Latin letters, line by line.
/// Returns a plain string, so no conversion through serde is needed.
#[wasm_bindgen]
pub fn romanize(text: &str) -> String {
    lyrics::romanize(text)
}

/// For each line of `text`, 1 if it is a section label (`Verse 2`, `कोरस`)
/// and 0 if not: the same rule the parser uses. The song editor uses it
/// to highlight labels. `Vec<u8>` arrives in JavaScript as a Uint8Array.
#[wasm_bindgen(js_name = labelLines)]
pub fn label_lines(text: &str) -> Vec<u8> {
    text.split('\n')
        .map(|line| u8::from(lyrics::parse_label(line).is_some()))
        .collect()
}

/// Preeti (legacy font) text to Unicode Devanagari (task 1b-05). Chords
/// (task 2c-01) are kept as written; only the text around them changes.
#[wasm_bindgen(js_name = preetiToUnicode)]
pub fn preeti_to_unicode(text: &str) -> String {
    lyrics::map_outside_chords(text, preeti::convert)
}

/// Does this text look like Preeti rather than English or Unicode Nepali?
/// Chords are Latin letters, so they are taken out first.
#[wasm_bindgen(js_name = looksLikePreeti)]
pub fn looks_like_preeti(text: &str) -> bool {
    preeti::looks_like_preeti(&strip_chords(text))
}

/// The text with its chords taken out, line by line (task 2c-01).
#[wasm_bindgen(js_name = stripChords)]
pub fn strip_chords(text: &str) -> String {
    text.lines()
        .map(lyrics::strip_chords)
        .collect::<Vec<_>>()
        .join("\n")
}

/// A chord moved by `steps` semitones (task 2c-01), spelled with flats or sharps.
#[wasm_bindgen(js_name = transposeChord)]
pub fn transpose_chord(chord: &str, steps: i32, flats: bool) -> String {
    lyrics::transpose_chord(chord, steps, flats)
}

/// A key moved by `steps` semitones, spelled the usual way for the new key.
#[wasm_bindgen(js_name = transposeKey)]
pub fn transpose_key(key: &str, steps: i32) -> String {
    lyrics::transpose_key(key, steps)
}

/// Are this key's chords usually spelled with flats?
#[wasm_bindgen(js_name = prefersFlats)]
pub fn prefers_flats(key: &str) -> bool {
    lyrics::prefers_flats(key)
}

/// Is this a key the song rules accept (`G`, `Bb`, `F#m`)?
#[wasm_bindgen(js_name = isKey)]
pub fn is_key(key: &str) -> bool {
    lyrics::is_key(key)
}

/// Paste and clean up: tidy text, and turn a written-out chorus into
/// labels plus a song order. Returns `{ text, order, chorusFound }`.
#[wasm_bindgen(js_name = cleanupLyrics)]
pub fn cleanup_lyrics(text: &str, lang: &str) -> Result<JsValue, JsError> {
    to_js(&lyrics::cleanup(text, lang))
}

/// Roman typing: `prabhu` → प्रभु.
#[wasm_bindgen(js_name = romanToDevanagari)]
pub fn roman_to_devanagari(text: &str) -> String {
    lyrics::devanagari_from_roman(text)
}

/// Convert a Rust value into a plain JavaScript object.
/// `json_compatible` turns `None` into `null` (not `undefined`) and maps
/// into plain objects, matching the shapes in docs/DATA_SHAPES.md.
///
/// `T: Serialize` is a trait bound: this works for any type that serde
/// knows how to serialize, and the compiler checks that at each call.
fn to_js<T: Serialize>(value: &T) -> Result<JsValue, JsError> {
    value
        .serialize(&serde_wasm_bindgen::Serializer::json_compatible())
        .map_err(|e| JsError::new(&e.to_string()))
}
