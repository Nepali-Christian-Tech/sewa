<script lang="ts">
  // Songs on this device (task 1b-06): the list, with a reminder to back up
  // when something changed since the last backup. No account needed and
  // nothing here talks to the server (CLAUDE.md hard rule 4); the backup is
  // a file the user downloads.
  import { onMount } from 'svelte';
  import { localDigits, t } from '../lib/i18n/i18n.svelte';
  import { lastBackupAt, listDeviceSongs, needsBackup } from '../lib/songs/device';
  import { backupBlob } from '../lib/backup/backup';
  import { downloadFile } from '../lib/download';
  import type { Song } from '../lib/songs/types';
  import { shortDate } from './errors';
  import { looseDevanagari, looseRoman } from '../lib/songs/normalize';

  interface Props {
    /** A notice to show once, e.g. after a delete. */
    notice?: string | null;
  }

  let { notice = null }: Props = $props();

  let songs = $state.raw<Song[] | null>(null);
  let lastBackup = $state<string | null>(null);
  let problem = $state<string | null>(null);
  let done = $state(false);
  let filter = $state('');

  const sorted = $derived([...(songs ?? [])].sort((a, b) => a.title.localeCompare(b.title)));
  // Loose matching, the same way as the operator's search (task 1d-05).
  const shown = $derived.by(() => {
    const query = filter.trim();
    if (!query) return sorted;
    const devanagari = looseDevanagari(query);
    const roman = looseRoman(query);
    return sorted.filter(
      (s) =>
        (s.songbooks[0]?.entry ?? '') === query ||
        looseDevanagari(s.title).includes(devanagari) ||
        (roman !== '' && looseRoman(`${s.title} ${s.titleRoman ?? ''}`).includes(roman)) ||
        // The id holds the romanized title (d_namuna-git-…), as in the shared song list.
        (roman !== '' && s.id.includes(roman.replace(/\s+/g, '-'))),
    );
  });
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

  /** The full backup (task 1b-08) as a file: it never goes over the network. */
  async function backup() {
    const now = new Date().toISOString();
    const { blob, name } = await backupBlob(now);
    downloadFile(name, blob);
    lastBackup = now;
    done = true;
  }
</script>

<section class="card" aria-labelledby="device-title">
  <div class="head">
    <h1 id="device-title">{t('device.title')}</h1>
    <span class="links">
      <a class="link" href="#import">{t('import.link')}</a>
      <a class="button" href="#device/new">+ {t('songs.new')}</a>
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
      <span class="links">
        <button type="button" onclick={backup}>{t('device.backup')}</button>
        <a class="link" href="#export">{t('export.link')}</a>
      </span>
      {#if done}<p class="note" role="status">{t('device.backupDone')}</p>{/if}
    </div>
  {/if}

  {#if songs === null}
    <p class="note">{t('editor.checking')}</p>
  {:else if songs.length === 0}
    <p class="note">{t('device.none')}</p>
  {:else}
    <label class="visually-hidden" for="device-filter">{t('songs.filter')}</label>
    <input id="device-filter" type="search" placeholder={t('songs.filter')} bind:value={filter} autocomplete="off" />
    {#if shown.length === 0}
      <p class="note">{t('songs.noMatch')}</p>
    {:else}
      <table>
        <thead>
          <tr>
            <th scope="col" class="number">{t('songEditor.number')}</th>
            <th scope="col">{t('songEditor.title')}</th>
            <th scope="col" class="date">{t('device.changed')}</th>
          </tr>
        </thead>
        <tbody>
          {#each shown as song (song.id)}
            <tr>
              <td class="number">{song.songbooks[0]?.entry ? localDigits(song.songbooks[0].entry) : ''}</td>
              <td class="title">
                <a href={`#device/${song.id}`}>{song.title}</a>
                {#if song.titleRoman}<span class="roman">{song.titleRoman}</span>{/if}
              </td>
              <td class="date">{shortDate(song.updatedAt)}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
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

  .link {
    color: var(--accent);
    font-weight: 700;
  }

  .links {
    align-items: center;
  }

  .button {
    display: inline-flex;
    align-items: center;
    height: var(--control-md);
    padding: 0 var(--space-6);
    background: var(--accent);
    color: var(--on-accent);
    border-radius: var(--radius-sm);
    text-decoration: none;
    font-weight: 700;
  }

  #device-filter {
    width: 100%;
    margin: var(--space-4) 0 var(--space-2);
  }

  table {
    width: 100%;
    border-collapse: collapse;
  }

  th {
    padding: var(--space-3) var(--space-2);
    border-bottom: 1px solid var(--line-strong);
    color: var(--text-muted);
    font-size: var(--text-secondary);
    font-weight: 600;
    text-align: left;
  }

  td {
    padding: var(--space-3) var(--space-2);
    border-bottom: 1px solid var(--line);
    vertical-align: baseline;
  }

  tbody tr:hover {
    background: var(--raised);
  }

  td.title a {
    color: var(--text);
    font-weight: 600;
    text-decoration: none;
  }

  td.title a:hover,
  td.title a:focus-visible {
    color: var(--accent);
    text-decoration: underline;
  }

  .roman {
    margin-left: var(--space-3);
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  th.number,
  td.number {
    width: 5em;
  }

  th.date,
  td.date {
    width: 9em;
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

  td.number,
  td.date {
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }
</style>
