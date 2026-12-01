<script lang="ts">
  // Version history: every saved version, which one is live, who saved it.
  // View shows a version's text; Restore saves it again as the newest
  // (unpublished) version, so nothing is ever lost.
  import { tick } from 'svelte';
  import { localDigits, t } from '../lib/i18n/i18n.svelte';
  import type { ApiClient, SongRecord, VersionInfo } from '../lib/api/client';
  import type { Song } from '../lib/songs/types';
  import { errorText, shortDate } from './errors';

  interface Props {
    api: ApiClient;
    songId: string;
    currentVersion: number;
    /** Unsaved edits would be replaced by a restore. */
    dirty: boolean;
    onrestored: (record: SongRecord) => void;
  }

  let { api, songId, currentVersion, dirty, onrestored }: Props = $props();

  let versions = $state.raw<VersionInfo[]>([]);
  let problem = $state<string | null>(null);
  let viewing = $state.raw<{ version: number; song: Song } | null>(null);
  let restoring = $state<number | null>(null);
  let viewDialog: HTMLDialogElement;
  let restoreDialog: HTMLDialogElement;

  // Reload whenever a new version appears (save, publish, restore).
  $effect(() => {
    void currentVersion;
    void load();
  });

  async function load() {
    const result = await api.songVersions(songId);
    if (result.ok) {
      versions = result.data;
      problem = null;
    } else {
      problem = errorText(result);
    }
  }

  async function view(version: number) {
    const result = await api.songVersion(songId, version);
    if (!result.ok) {
      problem = errorText(result);
      return;
    }
    viewing = { version, song: result.data };
    await tick();
    viewDialog.showModal();
  }

  async function askRestore(version: number) {
    restoring = version;
    await tick();
    restoreDialog.showModal();
    restoreDialog.querySelector<HTMLButtonElement>('.cancel')?.focus();
  }

  async function confirmRestore() {
    if (restoring === null) return;
    const result = await api.restoreSong(songId, restoring);
    restoreDialog.close();
    if (result.ok) onrestored(result.data);
    else problem = errorText(result);
  }
</script>

<section class="history" aria-labelledby="history-title">
  <h2 id="history-title">{t('history.title')}</h2>
  {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
  <ol>
    {#each versions as v (v.version)}
      <li>
        <span class="what">
          {t('history.version', { n: localDigits(v.version) })}
          {#if v.published}<span class="live">{t('history.live')}</span>{/if}
          {#if v.version === currentVersion}<span class="newest">{t('history.newest')}</span>{/if}
        </span>
        <span class="who">{v.editedBy ?? t('history.imported')} · {shortDate(v.editedAt)}</span>
        <span class="actions">
          <button type="button" onclick={() => view(v.version)}>{t('history.view')}</button>
          {#if v.version !== currentVersion}
            <button type="button" onclick={() => askRestore(v.version)}>{t('history.restore')}</button>
          {/if}
        </span>
      </li>
    {/each}
  </ol>
</section>

<dialog bind:this={viewDialog} aria-labelledby="view-title" onclose={() => (viewing = null)}>
  {#if viewing}
    <h2 id="view-title">{viewing.song.title} · {t('history.version', { n: localDigits(viewing.version) })}</h2>
    <pre>{viewing.song.lyrics}</pre>
    <form method="dialog"><button type="submit">{t('common.close')}</button></form>
  {/if}
</dialog>

<dialog bind:this={restoreDialog} aria-labelledby="restore-title" onclose={() => (restoring = null)}>
  {#if restoring !== null}
    <h2 id="restore-title">{t('history.restoreTitle', { n: localDigits(restoring) })}</h2>
    <p>{t('history.restoreBody', { n: localDigits(currentVersion + 1) })}</p>
    {#if dirty}<p class="problem">{t('history.restoreDirty')}</p>{/if}
    <div class="dialog-actions">
      <button type="button" class="cancel" onclick={() => restoreDialog.close()}>{t('common.cancel')}</button>
      <button type="button" class="primary" onclick={confirmRestore}>{t('history.restore')}</button>
    </div>
  {/if}
</dialog>

<style>
  /* The side panel's small heading, as "On the screen" and "Song order". */
  h2 {
    margin: 0 0 var(--space-3);
    font-size: var(--text-label);
    font-weight: 600;
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
    color: var(--text-muted);
  }

  ol {
    list-style: none;
    margin: 0;
    padding: 0;
  }

  li {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 0 var(--space-3);
    padding: var(--space-2) 0;
    border-bottom: 1px solid var(--line);
    font-size: var(--text-secondary);
  }

  .who {
    grid-column: 1;
    color: var(--text-muted);
    font-size: var(--text-small);
  }

  .actions {
    grid-column: 2;
    grid-row: 1 / span 2;
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  .actions button {
    height: 26px;
    padding: 0 var(--space-3);
    background: var(--raised);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    font-size: var(--text-small);
    cursor: pointer;
  }

  .live,
  .newest {
    margin-left: var(--space-2);
    padding: 0 var(--space-2);
    border-radius: 999px;
    font-size: var(--text-label);
  }

  .live {
    background: var(--accent);
    color: var(--on-accent);
  }

  .newest {
    border: 1px solid var(--line-strong);
  }

  dialog {
    width: min(560px, calc(100vw - 32px));
    max-height: calc(100vh - 64px);
    padding: var(--space-8);
    background: var(--panel);
    color: var(--text);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-lg);
  }

  dialog::backdrop {
    background: rgb(0 0 0 / 0.6);
  }

  dialog h2 {
    font-size: var(--text-title);
  }

  pre {
    max-height: 50vh;
    overflow: auto;
    padding: var(--space-4);
    background: var(--bg);
    border-radius: var(--radius-md);
    font-family: inherit;
    line-height: var(--leading-lyrics);
    white-space: pre-wrap;
  }

  .dialog-actions {
    display: flex;
    gap: var(--space-3);
  }

  dialog button {
    height: var(--control-md);
    padding: 0 var(--space-6);
    border-radius: var(--radius-sm);
    font-weight: 700;
    cursor: pointer;
    background: var(--raised);
    color: var(--text);
    border: 1px solid var(--line-strong);
  }

  dialog .primary {
    background: var(--accent);
    color: var(--on-accent);
    border-color: var(--accent);
  }
</style>
