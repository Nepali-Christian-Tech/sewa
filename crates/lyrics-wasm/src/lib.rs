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
