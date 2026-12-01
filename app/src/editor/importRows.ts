// The import preview (task 1b-07): which rows can be imported, which are
// probably duplicates, and what each note says. Pure, so it is tested
// without a browser.
import type { MessageKey } from '../lib/i18n/i18n.svelte';
import type { FileProblem, ImportRow, ImportWarning, Imported } from '../lib/formats';
import type { SearchRow } from '../lib/songs/types';
import { firstLyricLine, likelyDuplicates } from './warnings';

export interface PreviewRow {
  key: number;
  file: string;
  imported: Imported | null;
  fileProblem: FileProblem | null;
  /** Title of a library song this one probably is. */
  duplicateOf: string | null;
  /** Can be imported at all (read, and no broken rule). */
  selectable: boolean;
}

/**
 * Rows for the table. `labels` marks the section-label lines of a lyrics
 * text (from the lyrics engine), to find each song's first lyric line.
 */
export function previewRows(rows: ImportRow[], library: SearchRow[], labels: (lyrics: string) => boolean[]): PreviewRow[] {
  return rows.map((row, key) => {
    if (!row.imported) {
      return { key, file: row.file, imported: null, fileProblem: row.fileProblem, duplicateOf: null, selectable: false };
    }
    const song = row.imported.song;
    const [duplicate] = likelyDuplicates(
      {
        id: null,
        title: song.title,
        titleRoman: song.titleRoman ?? '',
        firstLine: firstLyricLine(song.lyrics, labels(song.lyrics)),
      },
      library,
    );
    return {
      key,
      file: row.file,
      imported: row.imported,
      fileProblem: null,
      duplicateOf: duplicate?.title ?? null,
      selectable: row.imported.problem === null,
    };
  });
}

/** Selected at first: everything that can be imported and is not a likely duplicate. */
/**
 * Ticked at first: rows that can be imported, except likely duplicates and
 * FreeShow shows made from a Bible passage (task 2a-03), which are
 * probably not songs. The user can still tick those.
 */
export function initiallySelected(rows: PreviewRow[]): Set<number> {
  const scripture = (r: PreviewRow) => r.imported?.warnings.some((w) => w.kind === 'looksLikeScripture') ?? false;
  return new Set(rows.filter((r) => r.selectable && r.duplicateOf === null && !scripture(r)).map((r) => r.key));
}

/** A note to show, as a message key and its values (translated by the screen). */
export interface Note {
  key: MessageKey;
  values?: Record<string, string>;
  /** Field to name in the message, as a message key. */
  field?: MessageKey;
}

const FIELD_KEYS: Record<string, MessageKey> = {
  title: 'songEditor.title',
  titleRoman: 'songEditor.titleRoman',
  lang: 'songEditor.lang',
  songbooks: 'songEditor.songbook',
  authors: 'songEditor.authors',
  copyright: 'songEditor.copyright',
  tags: 'import.fieldTags',
  tuneUrl: 'songEditor.tune',
  key: 'songEditor.key',
  lyrics: 'songEditor.lyrics',
  lyricsRoman: 'songEditor.lyrics',
  order: 'songEditor.order',
};

const FILE_KEYS: Record<FileProblem, MessageKey> = {
  badXml: 'import.fBadXml',
  notOpenLyrics: 'import.fNotOpenLyrics',
  notFreeShow: 'import.fNotFreeShow',
  unknownType: 'import.fUnknownType',
  badZip: 'import.fBadZip',
  zipTooBig: 'import.fZipTooBig',
  empty: 'import.fEmpty',
};

/** The notes for one warning; a FreeShow warning can make several. */
function warningNotes(warning: ImportWarning): Note[] {
  switch (warning.kind) {
    case 'convertedFromPreeti':
      return [{ key: 'import.wConvertedFromPreeti' }];
    case 'titleFromFirstLine':
      return [{ key: 'import.wTitleFromFirstLine' }];
    case 'unknownField':
      return [{ key: 'import.wUnknownField', values: { name: warning.name } }];
    case 'unknownOrderName':
      return [{ key: 'import.wUnknownOrderName', values: { name: warning.name } }];
    case 'otherLanguageSkipped':
      return [{ key: 'import.wOtherLanguageSkipped', values: { lang: warning.lang } }];
    case 'verseTypeChanged':
      return [{ key: 'import.wVerseTypeChanged', values: { name: warning.name } }];
    case 'freeShowDropped': {
      // Styles are never kept; the rest only when the show had them.
      const notes: Note[] = [{ key: 'import.wFreeShowStyles' }];
      if (warning.media) notes.push({ key: 'import.wFreeShowMedia' });
      if (warning.chords) notes.push({ key: 'import.wFreeShowChords' });
      if (warning.notes) notes.push({ key: 'import.wFreeShowNotes' });
      return notes;
    }
    case 'looksLikeScripture':
      return [{ key: 'import.wLooksLikeScripture' }];
  }
}

function problemNote(problem: { field: string; code: string }): Note {
  const field = FIELD_KEYS[problem.field] ?? 'songEditor.lyrics';
  switch (problem.code) {
    case 'missing':
      return { key: 'import.pMissing', field };
    case 'tooLong':
      return { key: 'import.pTooLong', field };
    case 'tooMany':
      return { key: 'import.pTooMany', field };
    case 'notUnicode':
      return { key: 'import.pNotUnicode' };
    case 'numberWithoutSongbook':
      return { key: 'import.pNumberWithoutSongbook' };
    default:
      return { key: 'import.pOther', field };
  }
}

/** Problems first (why it cannot be imported), then the duplicate, then warnings. */
export function notesFor(row: PreviewRow): { problems: Note[]; notes: Note[] } {
  if (row.fileProblem) return { problems: [{ key: FILE_KEYS[row.fileProblem] }], notes: [] };
  const imported = row.imported;
  if (!imported) return { problems: [], notes: [] };
  const problems = imported.problem ? [problemNote(imported.problem)] : [];
  const notes: Note[] = [];
  if (row.duplicateOf) notes.push({ key: 'import.duplicate', values: { title: row.duplicateOf } });
  notes.push(...imported.warnings.flatMap(warningNotes));
  return { problems, notes };
}
