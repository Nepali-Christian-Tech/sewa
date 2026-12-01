// Small client for the server API (release 1b). Every call returns a
// result instead of throwing, so screens can show a clear message for
// each case: the server's error code, no internet, or no server at all
// (the static site without the Rust server behind it).
//
// Only editor screens use this. Presenting never calls the server
// (CLAUDE.md hard rule 1).
import type { Song } from '../songs/types';
import type { SharedList } from '../lists/share';

export type ApiErrorCode =
  | 'bad_request'
  | 'not_logged_in'
  | 'wrong_login'
  | 'forbidden'
  | 'not_found'
  | 'invite_invalid'
  | 'email_taken'
  | 'too_many_attempts'
  | 'internal'
  /** A song breaks a rule; `field` says which (see ApiFailure). */
  | 'invalid'
  | 'song_exists'
  /** Someone saved meanwhile; `current` is their version. */
  | 'version_conflict'
  /** A new editor's change waits for an admin (task 1b-10). */
  | 'needs_approval'
  /** The server is at a capacity limit, such as live rooms (task 1c-02). */
  | 'busy'
  /** Already exists (for example, a room's keys in use). */
  | 'conflict'
  /** The request did not reach anything: offline, or the server is down. */
  | 'offline'
  /** Something answered, but not our API (for example a static host). */
  | 'no_server';

export interface ApiFailure {
  ok: false;
  status: number;
  error: ApiErrorCode;
  message: string;
  retryAfterSecs: number | null;
  /** For `invalid`: the song field at fault (camelCase, as in the JSON). */
  field: string | null;
  /** For `version_conflict`: the record as it is now on the server. */
  current: SongRecord | null;
}

export type ApiResult<T> = { ok: true; status: number; data: T } | ApiFailure;

export type FetchLike = (url: string, init?: RequestInit) => Promise<Response>;

export interface Editor {
  id: number;
  email: string;
  role: 'editor' | 'admin';
  trusted: boolean;
  createdAt: string;
  disabledAt: string | null;
}

export type SongStatus = 'draft' | 'published' | 'changed';

export interface SongRecord {
  song: Song;
  version: number;
  publishedVersion: number | null;
  status: SongStatus;
  updatedBy: string | null;
  updatedAt: string;
  review: Review | null;
}

export interface SongSummary {
  id: string;
  title: string;
  /** Shown under the title in the song list (task 1d-07); older songs may lack it. */
  titleRoman: string | null;
  number: string | null;
  status: SongStatus;
  version: number;
  /** Email of whoever saved the newest version; null for imported songs. */
  updatedBy: string | null;
  updatedAt: string;
  /** Waiting for an admin's approval (task 1b-10). */
  pending: boolean;
  /** For the "Missing copyright" tab (task 1d-08). */
  license: string;
  hasCopyright: boolean;
}

/** A change made to many songs at once (task 1d-08). Empty fields change nothing. */
export interface DetailsChange {
  copyright?: string;
  license?: 'permission' | 'public-domain' | 'unknown';
  authors?: string[];
  songbook?: string;
}

export interface DetailsRequest {
  ids: string[];
  change: DetailsChange;
  /** Leave songs that already have a copyright line alone. */
  onlyMissing: boolean;
  /** Only say what would change; save nothing. */
  dryRun: boolean;
}

export interface DetailsResult {
  changed: { id: string; title: string; version: number }[];
  kept: string[];
  same: string[];
  notFound: string[];
}

/** The latest approval request for a song (task 1b-10). */
export interface Review {
  id: number;
  version: number;
  state: 'pending' | 'approved' | 'rejected' | 'replaced';
  submittedBy: string | null;
  submittedAt: string;
  decidedAt: string | null;
  note: string | null;
}

/** An open request, in the admin's list. */
export interface PendingChange {
  id: number;
  songId: string;
  title: string;
  version: number;
  publishedVersion: number | null;
  submittedBy: string | null;
  submittedAt: string;
}

export interface VersionInfo {
  version: number;
  editedBy: string | null;
  editedAt: string;
  published: boolean;
}

/** What the editor sends: a song without the fields the server sets. */
export type SongInput = Omit<Song, 'version' | 'updatedAt'>;

export interface Report {
  id: number;
  songId: string;
  /** The song's title now; null if it was removed. */
  songTitle: string | null;
  songVersion: number | null;
  note: string;
  createdAt: string;
  resolvedAt: string | null;
}

export interface MissingSearch {
  query: string;
  count: number;
  lastSeenAt: string;
}

/** A live room's keys (server/src/relay.rs). */
export interface RoomKeys {
  operatorToken: string;
  displayCode: string;
  remoteCode: string;
  /** For the congregation's phones (task 2d-03). Keys saved by an older app have none. */
  followCode?: string;
}

/** Songs per import request; the server allows 100 (server/src/api_songs.rs). */
export const IMPORT_BATCH = 50;

export interface ImportedDraft {
  index: number;
  id: string;
  title: string;
}

export interface ImportFailure {
  index: number;
  error: string;
  field: string;
}

export interface InviteReply {
  token: string;
  email: string;
  role: 'editor' | 'admin';
  expiresAt: string;
}

const KNOWN: ReadonlySet<string> = new Set([
  'invalid',
  'song_exists',
  'version_conflict',
  'needs_approval',
  'busy',
  'conflict',
  'bad_request',
  'not_logged_in',
  'wrong_login',
  'forbidden',
  'not_found',
  'invite_invalid',
  'email_taken',
  'too_many_attempts',
  'internal',
]);

export class ApiClient {
  readonly #base: string;
  readonly #fetch: FetchLike;

  constructor(base: string, fetcher: FetchLike = (url, init) => fetch(url, init)) {
    this.#base = base;
    this.#fetch = fetcher;
  }

  async request<T>(method: string, path: string, body?: unknown): Promise<ApiResult<T>> {
    let response: Response;
    try {
      response = await this.#fetch(`${this.#base}api/${path}`, {
        method,
        // The session cookie goes along (same site), and answers are never cached.
        credentials: 'same-origin',
        cache: 'no-store',
        headers: body === undefined ? {} : { 'Content-Type': 'application/json' },
        body: body === undefined ? undefined : JSON.stringify(body),
      });
    } catch {
      return failure(0, 'offline', 'The server could not be reached.');
    }

    if (response.status === 204) return { ok: true, status: 204, data: undefined as T };
    const isJson = (response.headers.get('content-type') ?? '').includes('application/json');
    const data: unknown = isJson ? await response.json().catch(() => null) : null;

    if (response.ok && isJson) return { ok: true, status: response.status, data: data as T };

    const answer = data as { error?: unknown; message?: unknown; field?: unknown; current?: unknown } | null;
    const code = answer?.error;
    if (typeof code === 'string' && KNOWN.has(code)) {
      const retry = Number(response.headers.get('retry-after'));
      return {
        ...failure(
          response.status,
          code as ApiErrorCode,
          String(answer?.message ?? code),
          Number.isFinite(retry) && retry > 0 ? retry : null,
        ),
        field: typeof answer?.field === 'string' ? answer.field : null,
        current: (answer?.current as SongRecord | undefined) ?? null,
      };
    }
    // A 502/504 from Caddy, or HTML from a static host: no API here.
    return failure(response.status, response.status >= 500 && response.status !== 501 ? 'offline' : 'no_server', `HTTP ${response.status}`);
  }

  me() {
    return this.request<Editor>('GET', 'me');
  }

  login(email: string, password: string) {
    return this.request<Editor>('POST', 'login', { email, password });
  }

  logout() {
    return this.request<undefined>('POST', 'logout');
  }

  acceptInvite(token: string, password: string) {
    return this.request<Editor>('POST', 'invites/accept', { token, password });
  }

  listEditors() {
    return this.request<Editor[]>('GET', 'admin/editors');
  }

  invite(email: string, role: Editor['role']) {
    return this.request<InviteReply>('POST', 'admin/editors/invite', { email, role });
  }

  removeEditor(id: number) {
    return this.request<undefined>('DELETE', `admin/editors/${id}`);
  }

  listSongs() {
    return this.request<SongSummary[]>('GET', 'songs');
  }

  /** Sets copyright, license, authors, or songbook on many songs (task 1d-08). */
  setDetails(request: DetailsRequest) {
    return this.request<DetailsResult>('POST', 'songs/details', request);
  }

  getSong(id: string) {
    return this.request<SongRecord>('GET', `songs/${encodeURIComponent(id)}`);
  }

  createSong(song: Partial<SongInput>) {
    return this.request<SongRecord>('POST', 'songs', { song });
  }

  /**
   * Bulk import as new drafts (task 1b-07). Sends at most IMPORT_BATCH
   * songs per request (the server's limit, and under its 1 MB body limit);
   * `onprogress` gets the number sent so far. Stops at the first failed
   * request and returns it, with what was created before it.
   */
  async importSongs(
    songs: Partial<SongInput>[],
    onprogress?: (sent: number) => void,
  ): Promise<{ created: ImportedDraft[]; failed: ImportFailure[]; error: ApiFailure | null }> {
    const created: ImportedDraft[] = [];
    const failed: ImportFailure[] = [];
    for (let start = 0; start < songs.length; start += IMPORT_BATCH) {
      const batch = songs.slice(start, start + IMPORT_BATCH).map((song) => ({ ...song, id: undefined }));
      const answer = await this.request<{ created: ImportedDraft[]; failed: ImportFailure[] }>('POST', 'songs/import', {
        songs: batch,
      });
      if (!answer.ok) return { created, failed, error: answer };
      // The server counts within the batch; make positions count from the start.
      created.push(...answer.data.created.map((c) => ({ ...c, index: c.index + start })));
      failed.push(...answer.data.failed.map((f) => ({ ...f, index: f.index + start })));
      onprogress?.(Math.min(start + IMPORT_BATCH, songs.length));
    }
    return { created, failed, error: null };
  }

  // --- Live relay rooms (task 1c-02). No login.

  /** A new room, or with `restore` the same keys again (after a server restart). */
  createRoom(restore?: RoomKeys) {
    return this.request<RoomKeys>('POST', 'rooms', restore ? { restore } : {});
  }

  endRoom(operatorToken: string) {
    return this.request<null>('POST', 'rooms/end', { operatorToken });
  }

  /** Does this code (or token) open a room? Tells "wrong or ended" from "offline". */
  roomExists(key: string) {
    return this.request<null>('GET', `rooms/exists/${encodeURIComponent(key)}`);
  }

  // --- Shared lists (task 1c-01). No login.

  shareList(list: SharedList) {
    return this.request<{ id: string }>('POST', 'lists', { list });
  }

  openSharedList(id: string) {
    return this.request<{ list: SharedList; createdAt: string }>('GET', `lists/${encodeURIComponent(id)}`);
  }

  // --- Approval (task 1b-10).

  submitSong(id: string, version: number) {
    return this.request<SongRecord>('POST', `songs/${encodeURIComponent(id)}/submit`, { version });
  }

  listPending() {
    return this.request<PendingChange[]>('GET', 'admin/pending');
  }

  approvePending(id: number) {
    return this.request<null>('POST', `admin/pending/${id}/approve`);
  }

  rejectPending(id: number, note: string) {
    return this.request<null>('POST', `admin/pending/${id}/reject`, { note });
  }

  setTrust(editorId: number, trusted: boolean) {
    return this.request<null>('PUT', `admin/editors/${editorId}/trust`, { trusted });
  }

  // --- Reports and the missing-song log (task 1b-09). Sending needs no login.

  sendReport(songId: string, songVersion: number | null, note: string) {
    return this.request<null>('POST', 'reports', { songId, songVersion, note });
  }

  sendMissing(query: string) {
    return this.request<null>('POST', 'missing', { query });
  }

  listReports() {
    return this.request<Report[]>('GET', 'admin/reports');
  }

  resolveReport(id: number) {
    return this.request<null>('POST', `admin/reports/${id}/resolve`);
  }

  listMissing() {
    return this.request<MissingSearch[]>('GET', 'admin/missing');
  }

  dismissMissing(query: string) {
    return this.request<null>('POST', 'admin/missing/dismiss', { query });
  }

  saveSong(id: string, song: Partial<SongInput>, baseVersion: number) {
    return this.request<SongRecord>('PUT', `songs/${encodeURIComponent(id)}`, { song, baseVersion });
  }

  publishSong(id: string, version: number) {
    return this.request<SongRecord>('POST', `songs/${encodeURIComponent(id)}/publish`, { version });
  }

  songVersions(id: string) {
    return this.request<VersionInfo[]>('GET', `songs/${encodeURIComponent(id)}/versions`);
  }

  songVersion(id: string, version: number) {
    return this.request<Song>('GET', `songs/${encodeURIComponent(id)}/versions/${version}`);
  }

  restoreSong(id: string, version: number) {
    return this.request<SongRecord>('POST', `songs/${encodeURIComponent(id)}/restore/${version}`);
  }
}

function failure(status: number, error: ApiErrorCode, message: string, retryAfterSecs: number | null = null): ApiFailure {
  return { ok: false, status, error, message, retryAfterSecs, field: null, current: null };
}

/** Same rule as the server (server/src/auth.rs), checked first so the message is translated. */
export const MIN_PASSWORD_CHARS = 10;

export function passwordLongEnough(password: string): boolean {
  return [...password].length >= MIN_PASSWORD_CHARS;
}

/**
 * The link an admin passes on. The token goes after `#`, so browsers never
 * send it to the server, and it never appears in server or proxy logs.
 */
export function inviteLink(origin: string, base: string, token: string): string {
  return `${origin}${base}editor.html#invite=${token}`;
}

/** The invite token from a page address, if it has one. */
export function tokenFromHash(hash: string): string | null {
  const match = /^#invite=([0-9a-f]{64})$/.exec(hash.trim());
  return match?.[1] ?? null;
}
