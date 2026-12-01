// Song shapes from docs/DATA_SHAPES.md sections 1 and 2.

export interface Song {
  id: string;
  title: string;
  titleRoman: string | null;
  lang: string;
  songbooks: { name: string; entry: string }[];
  authors: string[];
  copyright: string;
  license: 'public-domain' | 'permission' | 'unknown';
  tags: string[];
  tuneUrl: string | null;
  /** The key the chords are written in (task 2c-01), or null. */
  key: string | null;
  lyrics: string;
  lyricsRoman: string | null;
  order: string[];
  version: number;
  updatedAt: string;
}

/** Compact search row from songs/index.json. */
export interface SearchRow {
  id: string;
  /** Title. */
  t: string;
  /** Romanized title. */
  tr: string;
  /** First line. */
  f: string;
  /** Romanized first line. */
  fr: string;
  /** Song numbers (songbook entries). */
  n: string[];
  /** Language tag. */
  l: string;
  /** The song's own tags, for collections (task 2b-01). Missing when it has none. */
  g?: string[];
  /** A song kept only on this device (not in the public library). */
  device?: boolean;
}

export interface LibraryManifest {
  version: number;
  count: number;
  updatedAt: string;
  files: string[];
}
