// Bible shapes from docs/DATA_SHAPES.md section 3. Written by
// tools/bible-import and served from public/bible/<translation>/.

export interface ManifestBook {
  /** Three-letter USFM code, for example "JHN". */
  id: string;
  /** Name in the translation's language. */
  name: string;
  nameEn: string;
  aliases: string[];
  chapters: number;
}

export interface BibleManifest {
  id: string;
  name: string;
  lang: string;
  license: string;
  books: ManifestBook[];
}

/** One row of `bible/index.json`: a translation the app can offer (task 2a-01). */
export interface TranslationInfo {
  id: string;
  name: string;
  lang: string;
}

/** One book file. `chapters[0][0]` is chapter 1 verse 1. */
export interface BookFile {
  book: string;
  chapters: string[][];
}

/** A passage, as stored in a service list item. */
export interface Reference {
  translation: string;
  book: string;
  chapter: number;
  verseStart: number;
  verseEnd: number;
}
