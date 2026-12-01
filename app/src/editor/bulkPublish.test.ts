import { describe, expect, it } from 'vitest';
import { planPublish } from './bulkPublish';
import type { Review, SongRecord } from '../lib/api/client';
import type { Song } from '../lib/songs/types';

// Invented songs only (CLAUDE.md rule 10).
function record(id: string, change: Partial<SongRecord> = {}, song: Partial<Song> = {}): SongRecord {
  return {
    song: {
      id,
      title: `Song ${id}`,
      titleRoman: null,
      lang: 'en',
      songbooks: [],
      authors: [],
      copyright: 'Public domain',
      license: 'public-domain',
      tags: [],
      tuneUrl: null,
      key: null,
      lyrics: 'Verse 1\nan invented line',
      lyricsRoman: null,
      order: [],
      version: 2,
      updatedAt: '2026-11-30T00:00:00Z',
      ...song,
    },
    version: 2,
    publishedVersion: null,
    status: 'draft',
    updatedBy: null,
    updatedAt: '2026-11-30T00:00:00Z',
    review: null,
    ...change,
  };
}

const pending = (version: number): Review => ({
  id: 1,
  version,
  state: 'pending',
  submittedBy: null,
  submittedAt: '2026-11-30T00:00:00Z',
  decidedAt: null,
  note: null,
});

describe('planPublish', () => {
  it('publishes drafts and changed songs', () => {
    const plan = planPublish([record('s_a'), record('s_b', { status: 'changed', publishedVersion: 1 })], true);
    expect(plan.map((p) => [p.id, p.action, p.version])).toEqual([
      ['s_a', 'go', 2],
      ['s_b', 'go', 2],
    ]);
  });

  it('leaves published songs and unknown licenses, and says why', () => {
    const plan = planPublish(
      [record('s_a', { status: 'published', publishedVersion: 2 }), record('s_b', {}, { license: 'unknown' })],
      true,
    );
    expect(plan.map((p) => [p.action, p.reason])).toEqual([
      ['skip', 'published'],
      ['skip', 'license'],
    ]);
  });

  it('leaves songs the server would refuse: no lyrics, no copyright', () => {
    const plan = planPublish([record('s_a', {}, { lyrics: '  ' }), record('s_b', {}, { copyright: '' })], true);
    expect(plan.map((p) => p.reason)).toEqual(['lyrics', 'copyright']);
  });

  it('does not send a version again that already waits for approval', () => {
    const plan = planPublish([record('s_a', { review: pending(2) }), record('s_b', { review: pending(1) })], false);
    expect(plan.map((p) => [p.action, p.reason])).toEqual([
      ['skip', 'waiting'],
      ['go', null],
    ]);
  });
});
