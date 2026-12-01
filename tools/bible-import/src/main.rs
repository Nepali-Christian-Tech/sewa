//! `bible-import <input folder> <output folder>`
//!
//! The input folder holds one USFM file per book (`.usfm` or `.sfm`) and a
//! `translation.json` (see docs/DATA_SHAPES.md section 3). The output
//! folder receives `manifest.json`, one `<BOOK>.json` per book, and
//! `words.json`, the word index for keyword search (task 2a-02). The
//! folder above it (`bible/`) gets `index.json`, the list of every
//! translation found there, rebuilt on each run (task 2a-01).
//!
//! Errors use `anyhow`: any error type converts into `anyhow::Error`
//! with `?`, and `.context(...)` adds a line such as the file name on top.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use bible_import::words::build_word_index;
use bible_import::{IndexEntry, Metadata, build, build_index, usfm};

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // A slice pattern: matches only when there are exactly two arguments.
    let [input, output] = args.as_slice() else {
        bail!(
            "usage: bible-import <input folder> <output folder>\n\
             The input folder holds the USFM files and translation.json."
        );
    };
    run(Path::new(input), Path::new(output))
}

fn run(input: &Path, output: &Path) -> Result<()> {
    let meta_path = input.join("translation.json");
    let meta_text = fs::read_to_string(&meta_path)
        .with_context(|| format!("could not read {}", meta_path.display()))?;
    let meta: Metadata = serde_json::from_str(&meta_text)
        .with_context(|| format!("{} is not valid", meta_path.display()))?;

    let files = usfm_files(input)?;
    if files.is_empty() {
        bail!("no .usfm or .sfm files in {}", input.display());
    }

    let mut parsed = Vec::with_capacity(files.len());
    for path in &files {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let bytes = fs::read(path).with_context(|| format!("could not read {name}"))?;
        let text = String::from_utf8(bytes)
            .with_context(|| format!("{name} is not UTF-8; save it as UTF-8 and try again"))?;
        // Some editors put a byte order mark at the start.
        let text = text.strip_prefix('\u{feff}').unwrap_or(&text);

        let book = usfm::parse(text).with_context(|| format!("{name}"))?;
        for warning in &book.warnings {
            match warning.line {
                Some(line) => eprintln!("warning: {name}:{line}: {}", warning.message),
                None => eprintln!("warning: {name}: {}", warning.message),
            }
        }
        parsed.push(book);
    }

    let out = build(&meta, parsed)?;
    for warning in &out.warnings {
        eprintln!("warning: {warning}");
    }

    fs::create_dir_all(output).with_context(|| format!("could not create {}", output.display()))?;
    // Compact JSON: these files are downloaded by phones. They are
    // Brotli-compressed at build time as well.
    write_json(&output.join("manifest.json"), &out.manifest)?;
    for book in &out.books {
        write_json(&output.join(format!("{}.json", book.book)), book)?;
    }
    // `out.books` is in manifest order, which the index's verse numbers follow.
    let word_index = build_word_index(&out.books);
    let word_count = word_index.words.len();
    write_json(&output.join("words.json"), &word_index)?;

    let index_path = write_index(output)?;

    println!(
        "{} ({}): {} books written to {}",
        out.manifest.name,
        out.manifest.id,
        out.books.len(),
        output.display()
    );
    for (row, book) in out.manifest.books.iter().zip(&out.books) {
        let verses: usize = book.chapters.iter().map(Vec::len).sum();
        println!(
            "  {}  {:>3} chapters  {:>5} verses  {}",
            row.id, row.chapters, verses, row.name
        );
    }
    println!("{word_count} different words in the keyword index (words.json)");
    println!("translations listed in {}", index_path.display());
    Ok(())
}

/// Rewrites `index.json` in the folder above `output` from the
/// `manifest.json` of every translation folder there. Returns its path.
fn write_index(output: &Path) -> Result<PathBuf> {
    // `output` may be a bare folder name; its parent is then "" (the current folder).
    let parent = match output.parent() {
        Some(p) if !p.as_os_str().is_empty() => p.to_path_buf(),
        _ => PathBuf::from("."),
    };
    let mut entries = Vec::new();
    for entry in
        fs::read_dir(&parent).with_context(|| format!("could not open {}", parent.display()))?
    {
        let manifest = entry?.path().join("manifest.json");
        if !manifest.is_file() {
            continue;
        }
        let text = fs::read_to_string(&manifest)
            .with_context(|| format!("could not read {}", manifest.display()))?;
        let row: IndexEntry = serde_json::from_str(&text)
            .with_context(|| format!("{} is not a translation manifest", manifest.display()))?;
        entries.push(row);
    }
    let path = parent.join("index.json");
    write_json(&path, &build_index(entries))?;
    Ok(path)
}

/// The `.usfm` and `.sfm` files in a folder, sorted by name.
fn usfm_files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir).with_context(|| format!("could not open {}", dir.display()))? {
        let path = entry?.path();
        let ext = path
            .extension()
            .map(|e| e.to_string_lossy().to_ascii_lowercase());
        if path.is_file() && matches!(ext.as_deref(), Some("usfm" | "sfm")) {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

/// `impl serde::Serialize` accepts any type that can be written as JSON.
fn write_json(path: &Path, value: &impl serde::Serialize) -> Result<()> {
    let json = serde_json::to_string(value)?;
    fs::write(path, json).with_context(|| format!("could not write {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs the whole tool on the invented sample in tests/fixtures.
    #[test]
    fn imports_the_sample_folder() {
        let input = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sample");
        // A `bible/` folder of its own, so index.json lists only this run.
        let bible = std::env::temp_dir().join(format!("bible-import-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&bible);
        let output = bible.join("sample");

        run(&input, &output).unwrap();

        let index: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(bible.join("index.json")).unwrap()).unwrap();
        assert_eq!(
            index,
            serde_json::json!([{ "id": "sample", "name": manifest_name(&output), "lang": "ne" }])
        );

        let manifest: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(output.join("manifest.json")).unwrap())
                .unwrap();
        assert_eq!(manifest["id"], "sample");
        let ids: Vec<_> = manifest["books"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| b["id"].as_str().unwrap().to_string())
            .collect();
        // FRT (front matter) is skipped; the rest are in canonical order.
        assert_eq!(ids, ["PSA", "JHN"]);
        assert_eq!(
            manifest["books"][1]["aliases"],
            serde_json::json!(["यूह", "yuhanna"])
        );

        let john: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(output.join("JHN.json")).unwrap()).unwrap();
        assert_eq!(john["chapters"].as_array().unwrap().len(), 2);
        assert_eq!(john["chapters"][0][1], "नमूनाको दोस्रो पद, सुरु देखि अन्त सम्म।");
        assert!(!output.join("FRT.json").exists());

        let words: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(output.join("words.json")).unwrap()).unwrap();
        assert_eq!(words["books"], serde_json::json!(["PSA", "JHN"]));
        assert!(words["words"].as_object().unwrap().contains_key("नमूनाको"));

        fs::remove_dir_all(&bible).unwrap();
    }

    fn manifest_name(folder: &Path) -> String {
        let text = fs::read_to_string(folder.join("manifest.json")).unwrap();
        let manifest: serde_json::Value = serde_json::from_str(&text).unwrap();
        manifest["name"].as_str().unwrap().to_string()
    }

    #[test]
    fn missing_metadata_names_the_file() {
        let empty = std::env::temp_dir().join(format!("bible-import-empty-{}", std::process::id()));
        fs::create_dir_all(&empty).unwrap();
        let err = run(&empty, &empty.join("out")).unwrap_err();
        // Nothing was written, so no index either.
        assert!(!empty.join("index.json").exists());
        assert!(format!("{err}").contains("translation.json"));
        fs::remove_dir_all(&empty).unwrap();
    }
}
