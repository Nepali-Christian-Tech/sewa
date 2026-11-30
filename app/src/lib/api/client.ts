// Small client for the server API (release 1b). Every call returns a
// result instead of throwing, so screens can show a clear message for
// each case: the server's error code, no internet, or no server at all
// (the static site without the Rust server behind it).
//
// Only editor screens use this. Presenting never calls the server
// (CLAUDE.md hard rule 1).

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
  /** The request did not reach anything: offline, or the server is down. */
  | 'offline'
  /** Something answered, but not our API (for example a static host). */
  | 'no_server';

export type ApiResult<T> =
  | { ok: true; status: number; data: T }
  | { ok: false; status: number; error: ApiErrorCode; message: string; retryAfterSecs: number | null };

export type FetchLike = (url: string, init?: RequestInit) => Promise<Response>;

export interface Editor {
  id: number;
  email: string;
  role: 'editor' | 'admin';
  trusted: boolean;
  createdAt: string;
  disabledAt: string | null;
}

export interface InviteReply {
  token: string;
  email: string;
  role: 'editor' | 'admin';
  expiresAt: string;
}

const KNOWN: ReadonlySet<string> = new Set([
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

    const code = (data as { error?: unknown } | null)?.error;
    if (typeof code === 'string' && KNOWN.has(code)) {
      const retry = Number(response.headers.get('retry-after'));
      return failure(
        response.status,
        code as ApiErrorCode,
        String((data as { message?: unknown }).message ?? code),
        Number.isFinite(retry) && retry > 0 ? retry : null,
      );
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
}

function failure(status: number, error: ApiErrorCode, message: string, retryAfterSecs: number | null = null) {
  return { ok: false as const, status, error, message, retryAfterSecs };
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
