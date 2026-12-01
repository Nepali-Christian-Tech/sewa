//! Lyrics parser and slide builder (docs/DATA_SHAPES.md section 1).
//!
//! Used directly by the command-line tools, and by the app through the
//! `lyrics-wasm` crate. Plain Rust with no dependencies by default; the
//! optional `serde` feature lets the WASM crate hand results to JavaScript.

// `mod` declares a module, which lives in the file of the same name.
// `pub use` re-exports the public items, so callers write
// `lyrics::parse` instead of `lyrics::parse::parse`.
mod chords;
mod cleanup;
mod label;
mod parse;
mod roman;
mod slides;
mod typing;

pub use chords::{
    ChordAt, has_chords, is_chord, is_key, map_outside_chords, prefers_flats, split_chords,
    strip_chords, transpose_chord, transpose_key,
};
pub use cleanup::{Cleaned, cleanup};
pub use label::{Label, SectionKind, parse_label};
pub use parse::{ParsedSong, Section, Stanza, Warning, parse};
pub use roman::romanize;
pub use slides::{Slide, SlideDeck, build_slides};
pub use typing::devanagari_from_roman;
