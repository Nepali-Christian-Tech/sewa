import { describe, expect, it } from 'vitest';
import { ApiClient, inviteLink, passwordLongEnough, tokenFromHash, type FetchLike } from './client';

function reply(status: number, body: unknown, headers: Record<string, string> = {}): Response {
  const isText = typeof body === 'string';
  return new Response(body === null ? null : isText ? body : JSON.stringify(body), {
    status,
    headers: { 'content-type': isText ? 'text/html' : 'application/json', ...headers },
  });
}

function client(answer: Response | Error) {
  const calls: { url: string; init?: RequestInit }[] = [];
  const fetcher: FetchLike = async (url, init) => {
    calls.push({ url, init });
    if (answer instanceof Error) throw answer;
    return answer;
  };
  return { api: new ApiClient('/', fetcher), calls };
}

const editor = { id: 1, email: 'a@example.org', role: 'admin', trusted: true, createdAt: 'x', disabledAt: null };

describe('ApiClient', () => {
  it('sends JSON with the cookie and returns the data', async () => {
    const { api, calls } = client(reply(200, editor));
    const result = await api.login('a@example.org', 'secret pass');
    expect(result).toEqual({ ok: true, status: 200, data: editor });
    expect(calls[0]?.url).toBe('/api/login');
    expect(calls[0]?.init?.method).toBe('POST');
    expect(calls[0]?.init?.credentials).toBe('same-origin');
    expect(JSON.parse(String(calls[0]?.init?.body))).toEqual({ email: 'a@example.org', password: 'secret pass' });
  });

  it('turns server errors into codes, with Retry-After', async () => {
    const { api } = client(reply(429, { error: 'too_many_attempts', message: 'wait' }, { 'retry-after': '120' }));
    expect(await api.login('a', 'b')).toMatchObject({ ok: false, error: 'too_many_attempts', retryAfterSecs: 120 });
  });

  it('passes on the field of an invalid song and the current version of a conflict', async () => {
    const invalid = await client(reply(400, { error: 'invalid', message: 'lyrics: ...', field: 'lyrics' })).api.createSong({});
    expect(invalid).toMatchObject({ ok: false, error: 'invalid', field: 'lyrics' });
    const record = { song: { id: 's_a' }, version: 4 };
    const conflict = await client(reply(409, { error: 'version_conflict', message: 'm', current: record })).api.saveSong('s_a', {}, 3);
    expect(conflict).toMatchObject({ ok: false, error: 'version_conflict', current: record });
  });

  it('handles empty replies', async () => {
    const { api } = client(reply(204, null));
    expect(await api.logout()).toMatchObject({ ok: true, status: 204 });
  });

  it('tells offline apart from a site without the server', async () => {
    expect(await client(new TypeError('Failed to fetch')).api.me()).toMatchObject({ ok: false, error: 'offline' });
    expect(await client(reply(404, '<!doctype html>')).api.me()).toMatchObject({ ok: false, error: 'no_server' });
    expect(await client(reply(502, 'Bad Gateway')).api.me()).toMatchObject({ ok: false, error: 'offline' });
  });

  it('does not trust unknown error codes', async () => {
    expect(await client(reply(400, { error: 'something_new' })).api.me()).toMatchObject({ ok: false, error: 'no_server' });
  });
});

describe('invite helpers', () => {
  const token = 'a'.repeat(64);

  it('puts the token after #, so it never reaches the server', () => {
    expect(inviteLink('https://example.org', '/', token)).toBe(`https://example.org/editor.html#invite=${token}`);
  });

  it('reads only a well-formed token', () => {
    expect(tokenFromHash(`#invite=${token}`)).toBe(token);
    expect(tokenFromHash('#invite=short')).toBeNull();
    expect(tokenFromHash('')).toBeNull();
  });

  it('counts password length in characters', () => {
    expect(passwordLongEnough('short')).toBe(false);
    expect(passwordLongEnough('मेरो गोप्य शब्द')).toBe(true);
  });
});
