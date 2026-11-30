<script lang="ts">
  // Changes waiting for approval (task 1b-10), for admins: open the song to
  // look, then approve (that version is published and the library rebuilt)
  // or send it back with a note the editor sees on the song.
  import { onMount } from 'svelte';
  import { localDigits, t } from '../lib/i18n/i18n.svelte';
  import type { ApiClient, PendingChange } from '../lib/api/client';
  import { errorText, shortDate } from './errors';

  interface Props {
    api: ApiClient;
  }

  let { api }: Props = $props();

  let rows = $state.raw<PendingChange[] | null>(null);
  let problem = $state<string | null>(null);
  let notice = $state<string | null>(null);
  let busy = $state<number | null>(null);
  /** The request being sent back, and the note typed for it. */
  let rejecting = $state<number | null>(null);
  let note = $state('');

  onMount(() => void load());

  async function load() {
    const result = await api.listPending();
    if (result.ok) rows = result.data;
    else problem = errorText(result);
  }

  async function approve(row: PendingChange) {
    busy = row.id;
    problem = null;
    const result = await api.approvePending(row.id);
    busy = null;
    if (!result.ok) {
      problem = errorText(result);
      return;
    }
    notice = t('admin.approved', { title: row.title });
    await load();
  }

  async function reject(event: SubmitEvent, row: PendingChange) {
    event.preventDefault();
    busy = row.id;
    problem = null;
    const result = await api.rejectPending(row.id, note);
    busy = null;
    if (!result.ok) {
      problem = errorText(result);
      return;
    }
    rejecting = null;
    note = '';
    notice = t('admin.rejected', { title: row.title });
    await load();
  }
</script>

<section class="card" aria-labelledby="pending-heading">
  <h1 id="pending-heading">{t('admin.tabPending')}</h1>
  <p class="note">{t('admin.pendingIntro')}</p>
  {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
  {#if notice}<p class="notice" role="status">{notice}</p>{/if}
  {#if rows === null}
    <p class="note">{t('editor.checking')}</p>
  {:else if rows.length === 0}
    <p class="note">{t('admin.pendingNone')}</p>
  {:else}
    <ul>
      {#each rows as row (row.id)}
        <li>
          <div class="head">
            <a href={`#song/${row.songId}`}>{row.title}</a>
            <span class="meta">
              {t('admin.pendingWhat', {
                n: localDigits(row.version),
                who: row.submittedBy ?? '—',
                date: shortDate(row.submittedAt),
              })}
            </span>
          </div>
          <p class="meta">
            {row.publishedVersion === null
              ? t('admin.pendingFirst')
              : t('admin.pendingLive', { n: localDigits(row.publishedVersion) })}
          </p>
          {#if rejecting === row.id}
            <form onsubmit={(e) => reject(e, row)}>
              <label for={`reject-${row.id}`}>{t('admin.rejectNote')}</label>
              <textarea id={`reject-${row.id}`} bind:value={note} maxlength="1000"></textarea>
              <div class="buttons">
                <button type="button" class="secondary" onclick={() => (rejecting = null)}>{t('common.cancel')}</button>
                <button type="submit" disabled={busy === row.id}>{t('admin.rejectSend')}</button>
              </div>
            </form>
          {:else}
            <div class="buttons">
              <button type="button" disabled={busy === row.id} onclick={() => approve(row)}>{t('admin.approve')}</button>
              <button
                type="button"
                class="secondary"
                onclick={() => {
                  rejecting = row.id;
                  note = '';
                }}>{t('admin.reject')}</button
              >
            </div>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }

  li {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-4) 0;
    border-bottom: 1px solid var(--line);
  }

  .head {
    display: flex;
    gap: var(--space-4);
    align-items: baseline;
    flex-wrap: wrap;
  }

  .head a {
    color: var(--accent);
    font-weight: 700;
  }

  .meta {
    margin: 0;
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  .notice {
    color: var(--text-muted);
    font-weight: 600;
  }

  form {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    max-width: none;
  }

  textarea {
    width: 100%;
    height: 80px;
    padding: var(--space-3);
    background: var(--bg);
    color: var(--text);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    font: inherit;
  }

  .buttons {
    display: flex;
    gap: var(--space-3);
    flex-wrap: wrap;
  }

  .secondary {
    background: var(--raised);
    color: var(--text);
    border: 1px solid var(--line-strong);
  }
</style>
