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

/// Every song in a FreeShow file (task 2a-03): `file` is the parsed JSON
/// of a `.show` (`[id, show]`) or a `.project` (`{ project, shows }`). The
/// browser parses it, so this WASM needs no JSON library. A value that is
/// neither shape throws.
#[wasm_bindgen(js_name = readFreeShow)]
pub fn read_freeshow(file: JsValue) -> Result<JsValue, JsError> {
    let file: formats::FreeShowFile = from_js(file)?;
    to_js(&formats::read_freeshow(file))
}

/// The song in a ChordPro file (task 2c-01), as an `Imported` object.
#[wasm_bindgen(js_name = readChordPro)]
pub fn read_chordpro(text: &str) -> Result<JsValue, JsError> {
    to_js(&formats::read_chordpro(text))
}

/// One song as a ChordPro file (task 2c-01).
#[wasm_bindgen(js_name = writeChordPro)]
pub fn write_chordpro(song: JsValue) -> Result<String, JsError> {
    let song: songs::Song = from_js(song)?;
    Ok(formats::write_chordpro(&song))
}

/// Songs as one plain-text file (task 1b-08). `songs` is an array of Song
/// objects; `serde_wasm_bindgen::from_value` checks their shape.
#[wasm_bindgen(js_name = writePlainText)]
pub fn write_plain_text(songs: JsValue) -> Result<String, JsError> {
    let songs: Vec<songs::Song> = from_js(songs)?;
    Ok(formats::write_plain_text(&songs))
}

/// One song as an OpenLyrics file; `modified` is the time to record.
#[wasm_bindgen(js_name = writeOpenLyrics)]
pub fn write_openlyrics(song: JsValue, modified: &str) -> Result<String, JsError> {
    let song: songs::Song = from_js(song)?;
    Ok(formats::write_openlyrics(&song, modified))
}

/// One song as a FreeShow show (task 2a-04): `{ id, show }`, which the app
/// writes as `[id, show]` with `JSON.stringify`. `created_ms` is a plain
/// JavaScript number (milliseconds since 1970): a Rust `u64` would arrive
/// as a BigInt, so it is taken as `f64` and turned into whole milliseconds.
#[wasm_bindgen(js_name = writeFreeShow)]
pub fn write_freeshow(
    song: JsValue,
    lines_per_slide: u32,
    created_ms: f64,
) -> Result<JsValue, JsError> {
    let song: songs::Song = from_js(song)?;
    let created = created_ms.max(0.0) as u64;
    to_js(&formats::write_freeshow(
        &song,
        lines_per_slide as usize,
        created,
    ))
}

/// A JavaScript value into a Rust type, or an error naming what was wrong.
/// `T: DeserializeOwned` means "any type serde can build on its own".
fn from_js<T: serde::de::DeserializeOwned>(value: JsValue) -> Result<T, JsError> {
    serde_wasm_bindgen::from_value(value).map_err(|e| JsError::new(&e.to_string()))
}

/// `Option` fields become `null` (not `undefined`) so the objects match the
/// Song type the rest of the app uses.
fn to_js<T: Serialize>(value: &T) -> Result<JsValue, JsError> {
    let serializer = serde_wasm_bindgen::Serializer::json_compatible();
    value
        .serialize(&serializer)
        .map_err(|e| JsError::new(&e.to_string()))
}
