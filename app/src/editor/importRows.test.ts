import { describe, expect, it } from 'vitest';
import type { ImportRow, Imported } from '../lib/formats';
import type { SearchRow, Song } from '../lib/songs/types';
import { initiallySelected, notesFor, previewRows } from './importRows';

// Invented sample text only (CLAUDE.md hard rule 10).
function imported(title: string, over: Partial<Imported> = {}): Imported {
  const song: Song = {
    id: 's_x',
    title,
    titleRoman: null,
    lang: 'en',
    songbooks: [],
    authors: [],
    copyright: '',
    license: 'unknown',
    tags: [],
    tuneUrl: null,
    key: null,
    lyrics: `Verse 1\n${title} first line`,
    lyricsRoman: null,
    order: [],
    version: 0,
    updatedAt: '',
  };
  return { song, warnings: [], problem: null, ...over };
}

const library: SearchRow[] = [{ id: 's_old', t: 'Sample Old', tr: 'sample old', f: '', fr: '', n: ['3'], l: 'en' }];
const labels = (lyrics: string) => lyrics.split('\n').map((l) => l.startsWith('Verse'));

describe('import preview', () => {
  const rows: ImportRow[] = [
    { file: 'a.txt', imported: imported('Sample New', { warnings: [{ kind: 'convertedFromPreeti' }] }) },
    { file: 'a.txt', imported: imported('Sample Old') },
    { file: 'b.xml', imported: imported('Sample Bad', { problem: { field: 'lyrics', code: 'notUnicode' } }) },
    { file: 'c.zip', fileProblem: 'badZip' },
  ];
  const preview = previewRows(rows, library, labels);

  it('selects what can be imported and is not a duplicate', () => {
    expect(preview.map((r) => [r.selectable, r.duplicateOf])).toEqual([
      [true, null],
      [true, 'Sample Old'],
      [false, null],
      [false, null],
    ]);
    expect([...initiallySelected(preview)]).toEqual([0]);
  });

  it('explains each row', () => {
    expect(notesFor(preview[0]!)).toEqual({ problems: [], notes: [{ key: 'import.wConvertedFromPreeti' }] });
    expect(notesFor(preview[1]!).notes).toEqual([{ key: 'import.duplicate', values: { title: 'Sample Old' } }]);
    expect(notesFor(preview[2]!).problems).toEqual([{ key: 'import.pNotUnicode' }]);
    expect(notesFor(preview[3]!).problems).toEqual([{ key: 'import.fBadZip' }]);
  });

  it('shows what FreeShow lost, and leaves Bible passages unticked (task 2a-03)', () => {
    const freeShow = previewRows(
      [
        { file: 'song.show', imported: imported('Sample Song', { warnings: [{ kind: 'freeShowDropped', media: false, chords: true, notes: false }] }) },
        { file: 'passage.show', imported: imported('Sample Passage', { warnings: [{ kind: 'looksLikeScripture' }] }) },
      ],
      library,
      labels,
    );
    expect(notesFor(freeShow[0]!).notes.map((n) => n.key)).toEqual(['import.wFreeShowStyles', 'import.wFreeShowChords']);
    expect(notesFor(freeShow[1]!).notes.map((n) => n.key)).toEqual(['import.wLooksLikeScripture']);
    expect([...initiallySelected(freeShow)]).toEqual([0]);
    expect(freeShow[1]!.selectable).toBe(true);
  });
});

