//! USFM parser: turns one book file into chapters of plain verse text.
//!
//! USFM is plain text with backslash markers: `\c 3` starts chapter 3,
//! `\v 16 text` starts verse 16, `\p` and `\q1` start paragraphs and poetry
//! lines, `\s1` is a section heading, `\f ... \f*` is a footnote.
//!
//! What we keep: the book code, the names in `\h` and `\toc1`-`\toc3`, and
//! the text of each verse. What we drop: introductions, headings, Psalm
//! titles (`\d`), footnotes, cross references, figures, and word attributes
//! such as Strong's numbers. Verse text is cleaned up (one space between
//! words) and normalized to NFC (CLAUDE.md hard rule 2).

use std::collections::HashSet;

use thiserror::Error;
use unicode_normalization::UnicodeNormalization;

/// Book names found in the file header.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BookNames {
    /// `\h`: running header, usually the short name.
    pub header: Option<String>,
    /// `\toc1`: long name, for example "The Gospel according to John".
    pub long: Option<String>,
    /// `\toc2`: short name, the one shown in the app.
    pub short: Option<String>,
    /// `\toc3`: abbreviation, used as an alias.
    pub abbrev: Option<String>,
}

/// One parsed book. `chapters[0][0]` is chapter 1 verse 1, as in
/// docs/DATA_SHAPES.md section 3.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedBook {
    pub code: String,
    pub names: BookNames,
    pub chapters: Vec<Vec<String>>,
    pub warnings: Vec<Warning>,
}

/// Something odd that did not stop the import. The person running the
/// tool should read these.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warning {
    /// Line in the source file, when there is one.
    pub line: Option<usize>,
    pub message: String,
}

/// A problem that stops the import of this file.
///
/// `#[derive(Error)]` comes from `thiserror`: it writes the `Display` and
/// `std::error::Error` impls for us from the `#[error("...")]` text.
#[derive(Debug, Error, PartialEq, Eq)]
#[error("line {line}: {kind}")]
pub struct UsfmError {
    pub line: usize,
    pub kind: ErrorKind,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ErrorKind {
    #[error("the file has no \\id line")]
    MissingId,
    #[error("\\id has no book code after it")]
    EmptyId,
    #[error("a second \\id line was found; put one book in each file")]
    SecondId,
    #[error("\\c needs a chapter number, found {0:?}")]
    BadChapterNumber(String),
    #[error("chapter {found} follows chapter {previous}; chapters must go up by one")]
    ChapterOrder { previous: usize, found: usize },
    #[error("chapter {0} has no verses")]
    EmptyChapter(usize),
    #[error("\\v comes before the first \\c")]
    VerseBeforeChapter,
    #[error("\\v needs a verse number like 5 or 5-6, found {0:?}")]
    BadVerseNumber(String),
    #[error("verse {found} comes after verse {previous} in chapter {chapter}")]
    VerseOrder {
        chapter: usize,
        previous: usize,
        found: usize,
    },
    #[error("\\{marker} is never closed with \\{marker}*")]
    UnclosedNote { marker: String },
}

/// Parses one USFM book.
///
/// `&str` borrows the text: the parser only reads it, and the caller keeps
/// ownership. The result owns its own `String`s, so it can outlive `src`.
pub fn parse(src: &str) -> Result<ParsedBook, UsfmError> {
    let mut parser = Parser::default();
    for token in tokenize(src) {
        parser.feed(token)?;
    }
    parser.finish()
}

// ---------------------------------------------------------------------------
// Tokens

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind<'a> {
    /// `\p`, `\v`, `\wj`: the marker name without the backslash.
    Marker(&'a str),
    /// `\wj*`, `\f*`: the name without the backslash or the star.
    End(&'a str),
    Text(&'a str),
}

/// A token and the line it starts on.
///
/// `'a` is a lifetime: it says the `&str` slices inside point into the
/// source text, so a `Token` cannot outlive the text it was cut from.
#[derive(Debug, Clone, Copy)]
struct Token<'a> {
    kind: Kind<'a>,
    line: usize,
}

/// Splits USFM into markers and text.
///
/// We walk bytes, not chars. That is safe here because a backslash, `*`,
/// `+`, and ASCII letters are single bytes that never appear inside a
/// multi-byte UTF-8 character, so every slice boundary is a char boundary.
fn tokenize(src: &str) -> Vec<Token<'_>> {
    let bytes = src.as_bytes();
    let mut tokens = Vec::new();
    let mut i = 0;
    let mut line = 1;

    while i < bytes.len() {
        if bytes[i] == b'\\' {
            let start = i + 1;
            let mut end = start;
            while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'+') {
                end += 1;
            }
            let name = &src[start..end];
            if end < bytes.len() && bytes[end] == b'*' {
                tokens.push(Token {
                    kind: Kind::End(name),
                    line,
                });
                i = end + 1;
            } else {
                tokens.push(Token {
                    kind: Kind::Marker(name),
                    line,
                });
                i = end;
            }
        } else {
            let start = i;
            while i < bytes.len() && bytes[i] != b'\\' {
                i += 1;
            }
            let text = &src[start..i];
            tokens.push(Token {
                kind: Kind::Text(text),
                line,
            });
            line += text.matches('\n').count();
        }
    }
    tokens
}

// ---------------------------------------------------------------------------
// Marker classes

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Header {
    Id,
    H,
    Toc1,
    Toc2,
    Toc3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Class {
    Header(Header),
    Chapter,
    Verse,
    /// Footnotes, cross references, figures, alternate numbers: skip
    /// everything up to the matching end marker.
    Note,
    /// A paragraph whose text is not verse text (headings, titles, intro).
    SkipParagraph,
    /// A paragraph or poetry line that continues the verse text.
    TextParagraph,
    /// Character style (`\wj`, `\nd`, `\w`): keep the text, drop the marker.
    Character,
    Unknown,
}

/// Decides what a marker does. Numbered markers like `\q2` or `\s1` are
/// looked up without their number.
fn classify(name: &str) -> Class {
    // `\+wj` is a character style nested inside another one.
    let name = name.strip_prefix('+').unwrap_or(name);
    match name {
        "id" => return Class::Header(Header::Id),
        "h" => return Class::Header(Header::H),
        "toc1" => return Class::Header(Header::Toc1),
        "toc2" => return Class::Header(Header::Toc2),
        "toc3" => return Class::Header(Header::Toc3),
        "c" => return Class::Chapter,
        "v" => return Class::Verse,
        _ => {}
    }
    let base = name.trim_end_matches(|c: char| c.is_ascii_digit());
    match base {
        "f" | "fe" | "ef" | "x" | "ex" | "fig" | "va" | "vp" | "ca" | "rq" | "pro" => Class::Note,

        "ide" | "rem" | "sts" | "usfm" | "h" | "toc" | "toca" | "cl" | "cp" | "cd" | "d" | "s"
        | "ms" | "mr" | "r" | "sr" | "sd" | "sp" | "mt" | "mte" | "imt" | "imte" | "is" | "ip"
        | "ipi" | "im" | "imi" | "ipq" | "imq" | "ipr" | "iq" | "ib" | "ili" | "iot" | "io"
        | "iex" | "ie" | "periph" | "lit" | "restore" | "qa" | "qd" => Class::SkipParagraph,

        "p" | "m" | "po" | "pr" | "cls" | "pmo" | "pm" | "pmc" | "pmr" | "pi" | "mi" | "nb"
        | "pc" | "ph" | "q" | "qr" | "qc" | "qm" | "b" | "li" | "lh" | "lf" | "lim" | "pb"
        | "tr" | "th" | "thr" | "tc" | "tcr" => Class::TextParagraph,

        "add" | "bk" | "dc" | "k" | "nd" | "ord" | "pn" | "png" | "addpn" | "qt" | "sig"
        | "sls" | "tl" | "wj" | "em" | "bd" | "it" | "bdit" | "no" | "sc" | "sup" | "w" | "rb"
        | "wg" | "wh" | "wa" | "jmp" | "qs" | "qac" | "litl" | "lik" | "liv" | "ndx" | "xt" => {
            Class::Character
        }

        _ => Class::Unknown,
    }
}

// ---------------------------------------------------------------------------
// Parser

/// Where the next piece of text goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Mode {
    /// Before the first chapter: introduction, ignored.
    #[default]
    Intro,
    Header(Header),
    /// Right after `\c`: the next text is the chapter number.
    ChapterNumber,
    /// Right after `\v`: the next text is the verse number, then verse text.
    VerseNumber,
    VerseText,
    /// Inside a heading or other non-verse paragraph.
    Skip,
}

#[derive(Debug, Default)]
struct Parser {
    code: Option<String>,
    names: BookNames,
    chapters: Vec<Vec<String>>,
    warnings: Vec<Warning>,
    mode: Mode,
    /// Index of the verse that text is added to, in the last chapter.
    open_verse: Option<usize>,
    /// Inside `\f ... \f*` and similar: the marker name and its line.
    note: Option<(String, usize)>,
    /// Inside a character style, after a `|`: drop text until its end
    /// marker. This removes `\w word|strong="H1234"\w*` attributes.
    dropping_attributes: bool,
    /// How many character styles are open (`\wj ... \wj*`).
    char_depth: usize,
    /// Verses left empty on purpose (gaps and joined verses), so the
    /// final check does not warn about them twice.
    filler: HashSet<(usize, usize)>,
    /// Unknown markers already warned about, so each is reported once.
    unknown: HashSet<String>,
    line: usize,
}

impl Parser {
    fn err(&self, kind: ErrorKind) -> UsfmError {
        UsfmError {
            line: self.line,
            kind,
        }
    }

    fn warn(&mut self, message: String) {
        self.warnings.push(Warning {
            line: Some(self.line),
            message,
        });
    }

    fn feed(&mut self, token: Token<'_>) -> Result<(), UsfmError> {
        self.line = token.line;

        // Inside a footnote: wait for its end marker, ignore the rest.
        if let Some((open, _)) = &self.note {
            if let Kind::End(name) = token.kind
                && name.strip_prefix('+').unwrap_or(name) == open.as_str()
            {
                self.note = None;
            }
            return Ok(());
        }

        match token.kind {
            Kind::Marker(name) => self.marker(name),
            Kind::End(_) => {
                self.char_depth = self.char_depth.saturating_sub(1);
                self.dropping_attributes = false;
                Ok(())
            }
            Kind::Text(text) => self.text(text),
        }
    }

    fn marker(&mut self, name: &str) -> Result<(), UsfmError> {
        // A marker straight after `\c` or `\v` means the number is missing.
        match self.mode {
            Mode::ChapterNumber => {
                return Err(self.err(ErrorKind::BadChapterNumber(format!("\\{name}"))));
            }
            Mode::VerseNumber => {
                return Err(self.err(ErrorKind::BadVerseNumber(format!("\\{name}"))));
            }
            _ => {}
        }

        let in_chapters = !self.chapters.is_empty();
        match classify(name) {
            Class::Header(field) => self.mode = Mode::Header(field),
            Class::Chapter => {
                self.open_verse = None;
                self.mode = Mode::ChapterNumber;
            }
            Class::Verse => {
                if !in_chapters {
                    return Err(self.err(ErrorKind::VerseBeforeChapter));
                }
                self.mode = Mode::VerseNumber;
            }
            Class::Note => {
                let base = name.strip_prefix('+').unwrap_or(name).to_string();
                self.note = Some((base, self.line));
            }
            Class::SkipParagraph => {
                self.mode = if in_chapters { Mode::Skip } else { Mode::Intro };
            }
            Class::TextParagraph => {
                if !in_chapters {
                    self.mode = Mode::Intro;
                } else {
                    // A new paragraph or poetry line inside a verse: keep
                    // the words apart.
                    self.append(" ");
                    self.mode = Mode::VerseText;
                }
            }
            Class::Character => self.char_depth += 1,
            Class::Unknown => {
                if self.unknown.insert(name.to_string()) {
                    self.warn(format!(
                        "unknown marker \\{name}: its text is kept as verse text"
                    ));
                }
            }
        }
        Ok(())
    }

    fn text(&mut self, text: &str) -> Result<(), UsfmError> {
        match self.mode {
            Mode::Intro | Mode::Skip => {}
            Mode::Header(field) => self.header(field, text)?,
            Mode::ChapterNumber => {
                let (word, rest) = first_word(text);
                let number = parse_number(word)
                    .ok_or_else(|| self.err(ErrorKind::BadChapterNumber(word.to_string())))?;
                if !rest.trim().is_empty() {
                    self.warn(format!(
                        "text after \\c {number} is ignored: {:?}",
                        rest.trim()
                    ));
                }
                self.start_chapter(number)?;
                // Text before the first `\v` (if any) is not verse text.
                self.mode = Mode::Skip;
            }
            Mode::VerseNumber => {
                let (word, rest) = first_word(text);
                let (first, last) = parse_verse_number(word)
                    .ok_or_else(|| self.err(ErrorKind::BadVerseNumber(word.to_string())))?;
                self.start_verse(first, last)?;
                self.mode = Mode::VerseText;
                self.verse_text(rest);
            }
            Mode::VerseText => {
                if self.open_verse.is_some() {
                    self.verse_text(text);
                } else if !text.trim().is_empty() {
                    self.warn(format!(
                        "text outside a verse is ignored: {:?}",
                        text.trim()
                    ));
                }
            }
        }
        Ok(())
    }

    fn header(&mut self, field: Header, text: &str) -> Result<(), UsfmError> {
        // Header markers take the rest of their line.
        let value = text.lines().next().unwrap_or("").trim();
        let value = (!value.is_empty()).then(|| clean(value));
        match field {
            Header::Id => {
                if self.code.is_some() {
                    return Err(self.err(ErrorKind::SecondId));
                }
                let (code, _) = first_word(text);
                if code.is_empty() {
                    return Err(self.err(ErrorKind::EmptyId));
                }
                self.code = Some(code.to_ascii_uppercase());
            }
            Header::H => self.names.header = value,
            Header::Toc1 => self.names.long = value,
            Header::Toc2 => self.names.short = value,
            Header::Toc3 => self.names.abbrev = value,
        }
        self.mode = if self.chapters.is_empty() {
            Mode::Intro
        } else {
            Mode::Skip
        };
        Ok(())
    }

    fn start_chapter(&mut self, number: usize) -> Result<(), UsfmError> {
        self.check_last_chapter_has_verses()?;
        let previous = self.chapters.len();
        if number != previous + 1 {
            return Err(self.err(ErrorKind::ChapterOrder {
                previous,
                found: number,
            }));
        }
        self.chapters.push(Vec::new());
        Ok(())
    }

    fn start_verse(&mut self, first: usize, last: usize) -> Result<(), UsfmError> {
        let chapter_number = self.chapters.len();
        let previous = self.chapters.last().map_or(0, Vec::len);
        if first <= previous {
            return Err(self.err(ErrorKind::VerseOrder {
                chapter: chapter_number,
                previous,
                found: first,
            }));
        }
        if first > previous + 1 {
            let gap = if first == previous + 2 {
                format!("verse {}", previous + 1)
            } else {
                format!("verses {}-{}", previous + 1, first - 1)
            };
            self.warn(format!(
                "chapter {chapter_number}: {gap} missing from the source, left empty"
            ));
        }
        if last > first {
            self.warn(format!(
                "chapter {chapter_number}: verses {first}-{last} are joined in the source; \
                 the text is kept on verse {first} and the others are left empty"
            ));
        }

        // `marker` already rejects `\v` before `\c`, so this is a safety net.
        let chapter = self.chapters.last_mut().ok_or(UsfmError {
            line: self.line,
            kind: ErrorKind::VerseBeforeChapter,
        })?;
        for verse in previous + 1..=last {
            chapter.push(String::new());
            if verse != first {
                self.filler.insert((chapter_number, verse));
            }
        }
        self.open_verse = Some(first - 1);
        self.dropping_attributes = false;
        Ok(())
    }

    /// Adds text to the open verse, leaving out word attributes after `|`.
    fn verse_text(&mut self, text: &str) {
        if self.dropping_attributes {
            return;
        }
        if self.char_depth == 0 {
            self.append(text);
            return;
        }
        match text.split_once('|') {
            Some((before, _)) => {
                self.append(before);
                self.dropping_attributes = true;
            }
            None => self.append(text),
        }
    }

    fn append(&mut self, text: &str) {
        if let (Some(index), Some(chapter)) = (self.open_verse, self.chapters.last_mut()) {
            chapter[index].push_str(text);
        }
    }

    fn check_last_chapter_has_verses(&self) -> Result<(), UsfmError> {
        match self.chapters.last() {
            Some(verses) if verses.is_empty() => {
                Err(self.err(ErrorKind::EmptyChapter(self.chapters.len())))
            }
            _ => Ok(()),
        }
    }

    /// Final checks, then tidies every verse.
    ///
    /// `self` (not `&mut self`) means this consumes the parser: after
    /// `finish` it is gone, and its fields move into the result.
    fn finish(mut self) -> Result<ParsedBook, UsfmError> {
        if let Some((marker, opened)) = self.note.take() {
            return Err(UsfmError {
                line: opened,
                kind: ErrorKind::UnclosedNote { marker },
            });
        }
        match self.mode {
            Mode::ChapterNumber => {
                return Err(self.err(ErrorKind::BadChapterNumber(String::new())));
            }
            Mode::VerseNumber => return Err(self.err(ErrorKind::BadVerseNumber(String::new()))),
            _ => {}
        }
        let Some(code) = self.code.take() else {
            return Err(UsfmError {
                line: 1,
                kind: ErrorKind::MissingId,
            });
        };
        // A book with no chapters at all is fine here: front matter files
        // (`\id FRT`) look like that. `build` rejects it for a Bible book.
        self.check_last_chapter_has_verses()?;

        for (c, verses) in self.chapters.iter_mut().enumerate() {
            for (v, verse) in verses.iter_mut().enumerate() {
                *verse = clean(verse);
                let position = (c + 1, v + 1);
                if verse.is_empty() && !self.filler.contains(&position) {
                    self.warnings.push(Warning {
                        line: None,
                        message: format!("chapter {} verse {} has no text", c + 1, v + 1),
                    });
                }
            }
        }

        Ok(ParsedBook {
            code,
            names: self.names,
            chapters: self.chapters,
            warnings: self.warnings,
        })
    }
}

// ---------------------------------------------------------------------------
// Small helpers

/// Splits off the first word: `"16 For God"` gives `("16", "For God")`.
fn first_word(text: &str) -> (&str, &str) {
    let text = text.trim_start();
    text.split_once(char::is_whitespace).unwrap_or((text, ""))
}

/// Reads a positive number in Latin (`23`) or Devanagari (`२३`) digits.
fn parse_number(word: &str) -> Option<usize> {
    if word.is_empty() {
        return None;
    }
    let mut number: usize = 0;
    for ch in word.chars() {
        let digit = match ch {
            '0'..='9' => ch as u32 - '0' as u32,
            '\u{0966}'..='\u{096F}' => ch as u32 - 0x0966,
            _ => return None,
        };
        // `?` on an Option returns None early if the number overflows.
        number = number.checked_mul(10)?.checked_add(digit as usize)?;
    }
    (number > 0).then_some(number)
}

/// Reads `5` as (5, 5) and a joined verse `5-6` as (5, 6).
fn parse_verse_number(word: &str) -> Option<(usize, usize)> {
    match word.split_once(['-', '\u{2013}']) {
        Some((a, b)) => {
            let (first, last) = (parse_number(a)?, parse_number(b)?);
            (last >= first).then_some((first, last))
        }
        None => parse_number(word).map(|n| (n, n)),
    }
}

/// Tidies text for display: USFM `~` (no-break space) and `//` (optional
/// line break) become plain spacing, runs of whitespace become one space,
/// and the result is NFC.
fn clean(text: &str) -> String {
    let text = text.replace("//", " ").replace('~', " ");
    let joined = text.split_whitespace().collect::<Vec<_>>().join(" ");
    joined.nfc().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Invented sample text only (CLAUDE.md hard rule 10).

    fn ok(src: &str) -> ParsedBook {
        match parse(src) {
            Ok(book) => book,
            Err(e) => panic!("parse failed: {e}"),
        }
    }

    fn err(src: &str) -> UsfmError {
        match parse(src) {
            Ok(book) => panic!("expected an error, got {book:?}"),
            Err(e) => e,
        }
    }

    #[test]
    fn reads_header_chapters_and_verses() {
        let book = ok(
            "\\id PSA Sample\n\\h भजन\n\\toc1 भजनसंग्रहको पुस्तक\n\\toc2 भजनसंग्रह\n\\toc3 भज\n\
             \\c 1\n\\p\n\\v 1 First sample line.\n\\v 2 Second sample line.\n\
             \\c 2\n\\p\n\\v 1 Another chapter.\n",
        );
        assert_eq!(book.code, "PSA");
        assert_eq!(book.names.header.as_deref(), Some("भजन"));
        assert_eq!(book.names.long.as_deref(), Some("भजनसंग्रहको पुस्तक"));
        assert_eq!(book.names.short.as_deref(), Some("भजनसंग्रह"));
        assert_eq!(book.names.abbrev.as_deref(), Some("भज"));
        assert_eq!(
            book.chapters,
            vec![
                vec!["First sample line.", "Second sample line."],
                vec!["Another chapter."],
            ]
        );
        assert!(book.warnings.is_empty(), "{:?}", book.warnings);
    }

    #[test]
    fn drops_intro_headings_titles_and_notes() {
        let book = ok(
            "\\id JHN\n\\mt1 Sample Book\n\\ip An introduction that is dropped.\n\
             \\c 1\n\\s1 A heading\n\\d A title line\n\\p\n\
             \\v 1 Words\\f + \\fr 1:1 \\ft a footnote\\f* stay\\x - \\xo 1:1 \\xt Ref 2:3\\x* here.\n",
        );
        assert_eq!(book.chapters, vec![vec!["Words stay here."]]);
    }

    #[test]
    fn joins_poetry_lines_and_paragraphs_with_spaces() {
        let book = ok(
            "\\id PSA\n\\c 1\n\\q1\n\\v 1 नमूना पहिलो पङ्क्ति\n\\q2 नमूना दोस्रो पङ्क्ति\n\
             \\s1 Heading between verses\n\\q1 तेस्रो पङ्क्ति।\n",
        );
        assert_eq!(
            book.chapters[0][0],
            "नमूना पहिलो पङ्क्ति नमूना दोस्रो पङ्क्ति तेस्रो पङ्क्ति।"
        );
    }

    #[test]
    fn keeps_character_styles_and_drops_word_attributes() {
        let book = ok(
            "\\id JHN\n\\c 1\n\\p\n\\v 1 \\wj Spoken \\+nd Name\\+nd*\\wj* and \
             \\w word|strong=\"G1234\"\\w* end.\n",
        );
        assert_eq!(book.chapters[0][0], "Spoken Name and word end.");
    }

    #[test]
    fn reads_devanagari_numbers() {
        let book = ok("\\id JHN\n\\c १\n\\p\n\\v १ एक\n\\v २ दुई\n");
        assert_eq!(book.chapters, vec![vec!["एक", "दुई"]]);
    }

    #[test]
    fn normalizes_to_nfc_and_tidies_spacing() {
        // NFC is the canonical form, not "always composed": क़ (U+0958) is a
        // composition exclusion, so NFC writes it as क + nukta. Either way
        // of typing it must give the same stored text.
        let expected = "a b c \u{0915}\u{093C}";
        let precomposed = ok("\\id JHN\n\\c 1\n\\p\n\\v 1   a~b //c  \u{0958}  \n");
        let decomposed = ok("\\id JHN\n\\c 1\n\\p\n\\v 1 a b c \u{0915}\u{093C}\n");
        assert_eq!(precomposed.chapters[0][0], expected);
        assert_eq!(decomposed.chapters[0][0], expected);
    }

    #[test]
    fn joined_verses_leave_later_numbers_empty_with_a_warning() {
        let book = ok("\\id JHN\n\\c 1\n\\p\n\\v 1-2 Joined text.\n\\v 3 Three.\n");
        assert_eq!(book.chapters[0], vec!["Joined text.", "", "Three."]);
        assert_eq!(book.warnings.len(), 1);
        assert!(book.warnings[0].message.contains("joined"));
    }

    #[test]
    fn missing_verses_are_left_empty_with_a_warning() {
        let book = ok("\\id JHN\n\\c 1\n\\p\n\\v 1 One.\n\\v 4 Four.\n");
        assert_eq!(book.chapters[0], vec!["One.", "", "", "Four."]);
        assert_eq!(book.warnings.len(), 1);
        assert!(book.warnings[0].message.contains("verses 2-3 missing"));
    }

    #[test]
    fn unknown_markers_warn_once_and_keep_text() {
        let book = ok("\\id JHN\n\\c 1\n\\p\n\\v 1 \\zz kept\\zz* \\zz too\n");
        assert_eq!(book.chapters[0][0], "kept too");
        assert_eq!(book.warnings.len(), 1);
        assert_eq!(book.warnings[0].line, Some(4));
    }

    #[test]
    fn empty_verse_warns() {
        let book = ok("\\id JHN\n\\c 1\n\\p\n\\v 1\n\\v 2 Two.\n");
        assert_eq!(book.chapters[0], vec!["", "Two."]);
        assert_eq!(book.warnings[0].message, "chapter 1 verse 1 has no text");
    }

    #[test]
    fn errors_name_the_line() {
        let e = err("\\id JHN\n\\c 1\n\\p\n\\v 1 One.\n\\c 3\n\\v 1 Three.\n");
        assert_eq!(e.line, 5);
        assert_eq!(
            e.kind,
            ErrorKind::ChapterOrder {
                previous: 1,
                found: 3
            }
        );
        assert_eq!(
            e.to_string(),
            "line 5: chapter 3 follows chapter 1; chapters must go up by one"
        );
    }

    #[test]
    fn malformed_input_errors() {
        assert_eq!(err("\\c 1\n\\v 1 x\n").kind, ErrorKind::MissingId);
        assert_eq!(err("\\id\n\\c 1\n\\v 1 x\n").kind, ErrorKind::EmptyId);
        assert_eq!(err("\\id JHN\n\\id ROM\n").kind, ErrorKind::SecondId);
        assert!(ok("\\id FRT\n\\mt Front matter\n").chapters.is_empty());
        assert_eq!(
            err("\\id JHN\n\\c one\n").kind,
            ErrorKind::BadChapterNumber("one".into())
        );
        assert_eq!(
            err("\\id JHN\n\\c\\p\n").kind,
            ErrorKind::BadChapterNumber("\\p".into())
        );
        assert_eq!(
            err("\\id JHN\n\\v 1 x\n").kind,
            ErrorKind::VerseBeforeChapter
        );
        assert_eq!(
            err("\\id JHN\n\\c 1\n\\v 2a x\n").kind,
            ErrorKind::BadVerseNumber("2a".into())
        );
        assert_eq!(
            err("\\id JHN\n\\c 1\n\\v 2 x\n\\v 2 y\n").kind,
            ErrorKind::VerseOrder {
                chapter: 1,
                previous: 2,
                found: 2
            }
        );
        assert_eq!(
            err("\\id JHN\n\\c 1\n\\c 2\n\\v 1 x\n").kind,
            ErrorKind::EmptyChapter(1)
        );
        assert_eq!(
            err("\\id JHN\n\\c 1\n\\v 1 x\n\\c 2\n").kind,
            ErrorKind::EmptyChapter(2)
        );
        let unclosed = err("\\id JHN\n\\c 1\n\\v 1 x\\f + note\n\\v 2 y\n");
        assert_eq!(unclosed.line, 3);
        assert_eq!(
            unclosed.kind,
            ErrorKind::UnclosedNote { marker: "f".into() }
        );
    }

    #[test]
    fn number_parsing() {
        assert_eq!(parse_number("12"), Some(12));
        assert_eq!(parse_number("१२"), Some(12));
        assert_eq!(parse_number("0"), None);
        assert_eq!(parse_number(""), None);
        assert_eq!(parse_number("99999999999999999999999"), None);
        assert_eq!(parse_verse_number("3-5"), Some((3, 5)));
        assert_eq!(parse_verse_number("5-3"), None);
    }
}
