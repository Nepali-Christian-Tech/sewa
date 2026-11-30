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

/// Preeti (legacy font) text to Unicode Devanagari (task 1b-05).
#[wasm_bindgen(js_name = preetiToUnicode)]
pub fn preeti_to_unicode(text: &str) -> String {
    preeti::convert(text)
}

/// Does this text look like Preeti rather than English or Unicode Nepali?
#[wasm_bindgen(js_name = looksLikePreeti)]
pub fn looks_like_preeti(text: &str) -> bool {
    preeti::looks_like_preeti(text)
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
