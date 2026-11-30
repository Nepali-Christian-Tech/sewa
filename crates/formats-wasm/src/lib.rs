//! Browser bindings for the `formats` crate, loaded only by the editor's
//! import screen (task 1b-07), so the operator screen never downloads it.

use serde::Serialize;
use wasm_bindgen::prelude::*;

/// Every song in a plain-text file, as `Imported` objects.
#[wasm_bindgen(js_name = readPlainText)]
pub fn read_plain_text(text: &str) -> Result<JsValue, JsError> {
    to_js(&formats::read_plain_text(text))
}

/// The song in one OpenLyrics file. A broken file throws with a short
/// English message (the import screen shows its own translated text).
#[wasm_bindgen(js_name = readOpenLyrics)]
pub fn read_openlyrics(xml: &str) -> Result<JsValue, JsError> {
    let imported = formats::read_openlyrics(xml).map_err(|e| JsError::new(&e.to_string()))?;
    to_js(&imported)
}

/// `Option` fields become `null` (not `undefined`) so the objects match the
/// Song type the rest of the app uses.
fn to_js<T: Serialize>(value: &T) -> Result<JsValue, JsError> {
    let serializer = serde_wasm_bindgen::Serializer::json_compatible();
    value
        .serialize(&serializer)
        .map_err(|e| JsError::new(&e.to_string()))
}
