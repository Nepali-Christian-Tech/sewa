//! `song-import <input folder> <output folder>`
//!
//! Reads every `.txt` song file in the input folder (format in lib.rs and
//! docs/DATA_SHAPES.md) and writes `manifest.json`, `index.json`, and
//! `all.json` to the output folder (normally `app/public/songs`). Running
//! it again on unchanged files changes nothing.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use song_import::{Song, build_library, parse_song_file};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Manifest {
    version: u32,
    count: usize,
    updated_at: String,
    files: Vec<String>,
}

#[derive(Serialize, Deserialize)]
struct AllSongs {
    songs: Vec<Song>,
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [input, output] = args.as_slice() else {
        bail!("usage: song-import <input folder> <output folder>");
    };
    run(Path::new(input), Path::new(output), &now_iso())
}

fn run(input: &Path, output: &Path, now: &str) -> Result<()> {
    let mut files: Vec<PathBuf> = fs::read_dir(input)
        .with_context(|| format!("could not open {}", input.display()))?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<Result<_, _>>()?;
    files.retain(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("txt")));
    files.sort();
    if files.is_empty() {
        bail!("no .txt song files in {}", input.display());
    }

    let mut songs = Vec::with_capacity(files.len());
    for path in &files {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let text = fs::read_to_string(path)
            .with_context(|| format!("{name} could not be read as UTF-8"))?;
        songs.push(parse_song_file(&text).with_context(|| name.to_string())?);
    }

    // The previous library, if any, so unchanged songs keep their versions.
    let previous_manifest: Option<Manifest> = read_json(&output.join("manifest.json"))?;
    let previous_songs = read_json::<AllSongs>(&output.join("all.json"))?
        .map(|all| all.songs)
        .unwrap_or_default();
    let previous_version = previous_manifest.as_ref().map_or(0, |m| m.version);

    let library = build_library(songs, &previous_songs, previous_version, now)?;
    if !library.changed {
        println!(
            "No changes: library version {} kept ({} songs).",
            library.version,
            library.songs.len()
        );
        return Ok(());
    }

    fs::create_dir_all(output).with_context(|| format!("could not create {}", output.display()))?;
    write_json(&output.join("index.json"), &library.rows)?;
    let count = library.songs.len();
    let version = library.version;
    write_json(
        &output.join("all.json"),
        &AllSongs {
            songs: library.songs,
        },
    )?;
    // The manifest last: a client that sees the new version finds the new files.
    write_json(
        &output.join("manifest.json"),
        &Manifest {
            version,
            count,
            updated_at: now.to_string(),
            files: vec!["index.json".into(), "all.json".into()],
        },
    )?;
    println!(
        "Library version {version}: {count} songs written to {}.",
        output.display()
    );
    Ok(())
}

/// `Ok(None)` when the file does not exist yet (first run).
fn read_json<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<Option<T>> {
    match fs::read_to_string(path) {
        Ok(text) => {
            Ok(Some(serde_json::from_str(&text).with_context(|| {
                format!("{} is not valid", path.display())
            })?))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e).with_context(|| format!("could not read {}", path.display())),
    }
}

fn write_json(path: &Path, value: &impl Serialize) -> Result<()> {
    // Pretty JSON keeps library changes readable in git diffs; the server
    // sends it Brotli-compressed, which removes most of the extra spaces.
    let json = serde_json::to_string_pretty(value)?;
    fs::write(path, json + "\n").with_context(|| format!("could not write {}", path.display()))
}

/// The current time as `2026-11-30T10:00:00Z`, without a date library.
fn now_iso() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let (days, rest) = (secs / 86_400, secs % 86_400);
    let (y, m, d) = civil_from_days(days as i64);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}

/// Days since 1970-01-01 to a calendar date (Howard Hinnant's algorithm).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + i64::from(m <= 2);
    (y, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(20_422), (2025, 11, 30));
        assert_eq!(civil_from_days(19_782), (2024, 2, 29));
    }

    #[test]
    fn imports_and_keeps_versions_on_a_second_run() {
        let dir = std::env::temp_dir().join(format!("song-import-test-{}", std::process::id()));
        let (input, output) = (dir.join("in"), dir.join("out"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&input).unwrap();
        fs::write(
            input.join("001.txt"),
            "title: नमूना\ncopyright: c\nlicense: permission\n---\nनमूना पङ्क्ति\n",
        )
        .unwrap();

        run(&input, &output, "2026-12-01T00:00:00Z").unwrap();
        let manifest: Manifest = read_json(&output.join("manifest.json")).unwrap().unwrap();
        assert_eq!((manifest.version, manifest.count), (1, 1));

        run(&input, &output, "2026-12-02T00:00:00Z").unwrap();
        let manifest: Manifest = read_json(&output.join("manifest.json")).unwrap().unwrap();
        assert_eq!(manifest.version, 1);
        assert_eq!(manifest.updated_at, "2026-12-01T00:00:00Z");

        fs::remove_dir_all(&dir).unwrap();
    }
}
