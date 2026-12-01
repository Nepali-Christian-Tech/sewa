// A translated sentence for each API failure (codes in lib/api/client.ts).
import { localDigits, t, type MessageKey } from '../lib/i18n/i18n.svelte';
import type { ApiErrorCode, ApiFailure } from '../lib/api/client';
import { displayDate } from '../lib/dates/displayDate';

const MESSAGES: Record<ApiErrorCode, MessageKey> = {
  bad_request: 'error.bad_request',
  not_logged_in: 'error.not_logged_in',
  wrong_login: 'error.wrong_login',
  forbidden: 'error.forbidden',
  not_found: 'error.not_found',
  invite_invalid: 'error.invite_invalid',
  email_taken: 'error.email_taken',
  too_many_attempts: 'error.too_many_attempts',
  internal: 'error.internal',
  invalid: 'error.invalid',
  song_exists: 'error.song_exists',
  version_conflict: 'error.version_conflict',
  needs_approval: 'error.needs_approval',
  busy: 'error.busy',
  conflict: 'error.bad_request',
  offline: 'error.offline',
  no_server: 'error.no_server',
};

export function errorText(result: ApiFailure): string {
  const minutes = Math.max(1, Math.ceil((result.retryAfterSecs ?? 60) / 60));
  return t(MESSAGES[result.error], { minutes: localDigits(minutes) });
}

/**
 * "2026-12-07T16:09:59Z" → "2026-12-07", in the interface's digits, with
 * the Bikram Sambat date beside it in the Nepali interface (task 2b-04).
 */
export function shortDate(iso: string): string {
  return displayDate(iso);
}
