//! Writes the public song library files the app downloads
//! (docs/DATA_SHAPES.md section 2): `index.json`, `all.json`, and
//! `manifest.json`, from the published songs.
//!
//! Each file is written to a temporary name and then renamed into place.
//! A rename within a folder replaces the file in one step, so a browser
//! never downloads half a file. The manifest goes last: an app that sees
//! the new version number finds the new files already there.

use std::fs;
use std::io;
use std::path::Path;

use songs::{AllSongs, LibraryManifest, Song, search_row, sort_songs};

pub const FILES: [&str; 3] = ["index.json", "all.json", "manifest.json"];

pub fn write_library(
    dir: &Path,
    mut songs: Vec<Song>,
    version: u32,
    updated_at: &str,
) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    sort_songs(&mut songs);
    let rows: Vec<_> = songs.iter().map(search_row).collect();
    let manifest = LibraryManifest {
        version,
        count: songs.len(),
        updated_at: updated_at.to_string(),
        files: vec!["index.json".into(), "all.json".into()],
    };

    write_atomic(&dir.join("index.json"), &serde_json::to_vec(&rows)?)?;
    write_atomic(
        &dir.join("all.json"),
        &serde_json::to_vec(&AllSongs { songs })?,
    )?;
    write_atomic(&dir.join("manifest.json"), &serde_json::to_vec(&manifest)?)?;

    // The build made Brotli copies of these files. They are now out of
    // date and the server would send them first, so remove them.
    for name in FILES {
        match fs::remove_file(dir.join(format!("{name}.br"))) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
            _ => {}
        }
    }
    Ok(())
}

fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let temp = path.with_extension("json.tmp");
    fs::write(&temp, bytes)?;
    fs::rename(&temp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_the_three_files_and_removes_stale_brotli_copies() {
        let dir = std::env::temp_dir().join(format!("webpresent-library-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("all.json.br"), "old").unwrap();

        let song: Song = serde_json::from_value(serde_json::json!({
            "id": "s_a", "title": "नमूना", "titleRoman": "Namuna", "lang": "ne", "songbooks": [],
            "authors": [], "copyright": "c", "license": "permission", "tags": [], "tuneUrl": null,
            "lyrics": "नमूना पङ्क्ति", "lyricsRoman": null, "order": [], "version": 2, "updatedAt": "T"
        }))
        .unwrap();
        write_library(&dir, vec![song], 5, "2026-12-01T00:00:00Z").unwrap();

        let manifest: LibraryManifest =
            serde_json::from_slice(&fs::read(dir.join("manifest.json")).unwrap()).unwrap();
        assert_eq!((manifest.version, manifest.count), (5, 1));
        let all: AllSongs =
            serde_json::from_slice(&fs::read(dir.join("all.json")).unwrap()).unwrap();
        assert_eq!(all.songs[0].id, "s_a");
        let rows: serde_json::Value =
            serde_json::from_slice(&fs::read(dir.join("index.json")).unwrap()).unwrap();
        assert_eq!(rows[0]["f"], "नमूना पङ्क्ति");
        assert!(!dir.join("all.json.br").exists());
        assert!(!dir.join("all.json.tmp").exists());
        fs::remove_dir_all(&dir).unwrap();
    }
}
