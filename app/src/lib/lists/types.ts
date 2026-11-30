// Service list shape from docs/DATA_SHAPES.md section 4.
import type { Background } from '../live/messages';

export interface SongItem {
  id: string;
  type: 'song';
  songId: string;
  library: 'public' | 'device';
  /** Section order for this service, or null to use the song's own order. */
  order: string[] | null;
}

// Bible items arrive in task 1a-08.
export type ListItem = SongItem;

export interface ListSettings {
  background: Background;
  linesPerSlide: number;
  versesPerSlide: number;
  showRoman: boolean;
  showReference: boolean;
  textScale: number;
}

export interface ServiceList {
  id: string;
  title: string;
  /** Service date, YYYY-MM-DD in local time. */
  date: string;
  items: ListItem[];
  settings: ListSettings;
  updatedAt: string;
}

export const DEFAULT_SETTINGS: ListSettings = {
  background: { type: 'color', value: '#16233f' },
  linesPerSlide: 2,
  versesPerSlide: 1,
  showRoman: false,
  showReference: true,
  textScale: 1,
};
