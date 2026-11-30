//! The 66 books the importer accepts, in canonical order.
//!
//! The chapter counts are the common Protestant ones. The importer only
//! warns when a source differs (some translations number Joel or Malachi
//! differently), it does not refuse.

/// One row of the book table.
///
/// `&'static str` is a string slice that lives for the whole program
/// (it is baked into the binary), so the table needs no allocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BookInfo {
    /// Standard three-letter USFM code, for example `PSA`.
    pub code: &'static str,
    pub name_en: &'static str,
    pub chapters: u16,
}

const fn b(code: &'static str, name_en: &'static str, chapters: u16) -> BookInfo {
    BookInfo {
        code,
        name_en,
        chapters,
    }
}

pub const BOOKS: [BookInfo; 66] = [
    b("GEN", "Genesis", 50),
    b("EXO", "Exodus", 40),
    b("LEV", "Leviticus", 27),
    b("NUM", "Numbers", 36),
    b("DEU", "Deuteronomy", 34),
    b("JOS", "Joshua", 24),
    b("JDG", "Judges", 21),
    b("RUT", "Ruth", 4),
    b("1SA", "1 Samuel", 31),
    b("2SA", "2 Samuel", 24),
    b("1KI", "1 Kings", 22),
    b("2KI", "2 Kings", 25),
    b("1CH", "1 Chronicles", 29),
    b("2CH", "2 Chronicles", 36),
    b("EZR", "Ezra", 10),
    b("NEH", "Nehemiah", 13),
    b("EST", "Esther", 10),
    b("JOB", "Job", 42),
    b("PSA", "Psalms", 150),
    b("PRO", "Proverbs", 31),
    b("ECC", "Ecclesiastes", 12),
    b("SNG", "Song of Songs", 8),
    b("ISA", "Isaiah", 66),
    b("JER", "Jeremiah", 52),
    b("LAM", "Lamentations", 5),
    b("EZK", "Ezekiel", 48),
    b("DAN", "Daniel", 12),
    b("HOS", "Hosea", 14),
    b("JOL", "Joel", 3),
    b("AMO", "Amos", 9),
    b("OBA", "Obadiah", 1),
    b("JON", "Jonah", 4),
    b("MIC", "Micah", 7),
    b("NAM", "Nahum", 3),
    b("HAB", "Habakkuk", 3),
    b("ZEP", "Zephaniah", 3),
    b("HAG", "Haggai", 2),
    b("ZEC", "Zechariah", 14),
    b("MAL", "Malachi", 4),
    b("MAT", "Matthew", 28),
    b("MRK", "Mark", 16),
    b("LUK", "Luke", 24),
    b("JHN", "John", 21),
    b("ACT", "Acts", 28),
    b("ROM", "Romans", 16),
    b("1CO", "1 Corinthians", 16),
    b("2CO", "2 Corinthians", 13),
    b("GAL", "Galatians", 6),
    b("EPH", "Ephesians", 6),
    b("PHP", "Philippians", 4),
    b("COL", "Colossians", 4),
    b("1TH", "1 Thessalonians", 5),
    b("2TH", "2 Thessalonians", 3),
    b("1TI", "1 Timothy", 6),
    b("2TI", "2 Timothy", 4),
    b("TIT", "Titus", 3),
    b("PHM", "Philemon", 1),
    b("HEB", "Hebrews", 13),
    b("JAS", "James", 5),
    b("1PE", "1 Peter", 5),
    b("2PE", "2 Peter", 3),
    b("1JN", "1 John", 5),
    b("2JN", "2 John", 1),
    b("3JN", "3 John", 1),
    b("JUD", "Jude", 1),
    b("REV", "Revelation", 22),
];

/// Finds a book by its USFM code. Returns its position in canonical order
/// too, which the importer uses to sort the manifest.
pub fn find(code: &str) -> Option<(usize, &'static BookInfo)> {
    BOOKS.iter().enumerate().find(|(_, book)| book.code == code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn has_1189_chapters_and_unique_codes() {
        let total: u32 = BOOKS.iter().map(|b| u32::from(b.chapters)).sum();
        assert_eq!(total, 1189);
        for (i, book) in BOOKS.iter().enumerate() {
            assert_eq!(find(book.code).map(|(pos, _)| pos), Some(i));
        }
    }

    #[test]
    fn unknown_code_is_none() {
        assert_eq!(find("TOB"), None);
        assert_eq!(find("psa"), None);
    }
}
