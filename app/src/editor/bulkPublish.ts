// Bulk publish on the shared song list (task 1d-06). Decides, for each
// chosen song, what one press will do: publish it, send it for approval
// (editors who are not trusted yet, task 1b-10), or leave it as it is and
// say why. Pure and unit tested; the page does the requests one by one.
import type { SongRecord } from '../lib/api/client';

export type SkipReason = 'published' | 'lyrics' | 'copyright' | 'license' | 'waiting';

export interface PlanItem {
  id: string;
  title: string;
  version: number;
  action: 'go' | 'skip';
  reason: SkipReason | null;
}

/**
 * `trusted` editors publish; others send for approval. A song the server
 * would refuse to publish (the same checks as `validate` with
 * `Mode::Publish` in crates/songs: lyrics, copyright, a known license) is
 * left as a draft, with the reason.
 */
export function planPublish(records: SongRecord[], trusted: boolean): PlanItem[] {
  return records.map((record) => {
    const base = { id: record.song.id, title: record.song.title, version: record.version };
    if (record.status === 'published') return { ...base, action: 'skip', reason: 'published' };
    if (record.song.lyrics.trim() === '') return { ...base, action: 'skip', reason: 'lyrics' };
    if (record.song.copyright.trim() === '') return { ...base, action: 'skip', reason: 'copyright' };
    if (record.song.license !== 'permission' && record.song.license !== 'public-domain') {
      return { ...base, action: 'skip', reason: 'license' };
    }
    const waiting = record.review?.state === 'pending' && record.review.version === record.version;
    if (!trusted && waiting) return { ...base, action: 'skip', reason: 'waiting' };
    return { ...base, action: 'go', reason: null };
  });
}
