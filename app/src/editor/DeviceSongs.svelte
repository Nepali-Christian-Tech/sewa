<script lang="ts">
  // Songs on this device (task 1b-06): the list, with a reminder to back up
  // when something changed since the last backup. No account needed and
  // nothing here talks to the server (CLAUDE.md hard rule 4); the backup is
  // a file the user downloads.
  import { onMount } from 'svelte';
  import { localDigits, t } from '../lib/i18n/i18n.svelte';
  import {
    backupFile,
    lastBackupAt,
    listDeviceSongs,
    markBackedUp,
    needsBackup,
  } from '../lib/songs/device';
  import type { Song } from '../lib/songs/types';
  import { shortDate } from './errors';

  interface Props {
    /** A notice to show once, e.g. after a delete. */
    notice?: string | null;
  }

  let { notice = null }: Props = $props();

  let songs = $state.raw<Song[] | null>(null);
  let lastBackup = $state<string | null>(null);
  let problem = $state<string | null>(null);
  let done = $state(false);

  const sorted = $derived([...(songs ?? [])].sort((a, b) => a.title.localeCompare(b.title)));
  const due = $derived(songs !== null && needsBackup(songs, lastBackup));

  onMount(() => void load());

  async function load() {
    try {
      [songs, lastBackup] = await Promise.all([listDeviceSongs(), lastBackupAt()]);
    } catch (error) {
      console.error(error);
      problem = t('device.storageProblem');
      songs = [];
    }
  }

  /** Downloads the backup as a file: it never goes over the network. */
  async function backup() {
    if (!songs) return;
    const now = new Date().toISOString();
    const blob = new Blob([JSON.stringify(backupFile(songs, now), null, 2)], { type: 'application/json' });
    const link = document.createElement('a');
    link.href = URL.createObjectURL(blob);
    link.download = `songs-backup-${now.slice(0, 10)}.json`;
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 1000);
    await markBackedUp(now);
    lastBackup = now;
    done = true;
  }
</script>

<section class="card" aria-labelledby="device-title">
  <div class="head">
    <h1 id="device-title">{t('device.title')}</h1>
    <span class="links">
      <a class="new" href="#import">{t('import.link')}</a>
      <a class="new" href="#device/new">+ {t('device.new')}</a>
    </span>
  </div>
  <p class="note">{t('device.intro')}</p>
  {#if notice}<p class="notice" role="status">{notice}</p>{/if}
  {#if problem}<p class="problem" role="alert">{problem}</p>{/if}

  {#if songs !== null && songs.length > 0}
    <div class="backup" class:due>
      {#if due}<p>{t('device.backupDue')}</p>{/if}
      <p class="note">
        {lastBackup ? t('device.backupLast', { date: shortDate(lastBackup) }) : t('device.backupNever')}
      </p>
      <button type="button" onclick={backup}>{t('device.backup')}</button>
      {#if done}<p class="note" role="status">{t('device.backupDone')}</p>{/if}
    </div>
  {/if}

  {#if songs === null}
    <p class="note">{t('editor.checking')}</p>
  {:else if songs.length === 0}
    <p class="note">{t('device.none')}</p>
  {:else}
    <ul>
      {#each sorted as song (song.id)}
        <li>
          <a href={`#device/${song.id}`}>
            {#if song.songbooks[0]?.entry}<span class="number">{localDigits(song.songbooks[0].entry)}</span>{/if}
            <span class="title">{song.title}</span>
            <span class="date">{shortDate(song.updatedAt)}</span>
          </a>
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  .head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--space-4);
    flex-wrap: wrap;
  }

  .links {
    display: flex;
    gap: var(--space-6);
    flex-wrap: wrap;
  }

  .new {
    color: var(--accent);
    font-weight: 700;
  }

  .notice {
    margin: 0;
    color: var(--text-muted);
    font-weight: 600;
  }

  .backup {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: var(--space-4) 0;
    padding: var(--space-4);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
  }

  .backup.due {
    border-color: var(--accent);
  }

  .backup p {
    margin: 0;
  }

  ul {
    list-style: none;
    margin: var(--space-4) 0 0;
    padding: 0;
  }

  li a {
    display: flex;
    align-items: baseline;
    gap: var(--space-4);
    padding: var(--space-3) var(--space-2);
    border-bottom: 1px solid var(--line);
    color: var(--text);
    text-decoration: none;
  }

  li a:hover {
    background: var(--raised);
  }

  .number {
    color: var(--text-muted);
    min-width: 3ch;
  }

  .title {
    flex: 1;
    font-weight: 600;
  }

  .date {
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }
</style>
