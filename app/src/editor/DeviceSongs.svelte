<script lang="ts">
  // Songs on this device (task 1b-06): the list, with a reminder to back up
  // when something changed since the last backup. No account needed and
  // nothing here talks to the server (CLAUDE.md hard rule 4); the backup is
  // a file the user downloads.
  import { onMount } from 'svelte';
  import { localDigits, t } from '../lib/i18n/i18n.svelte';
  import {
    deleteDeviceSongs,
    lastBackupAt,
    listDeviceSongs,
    needsBackup,
    restoreDeviceSongs,
    saveDeviceSong,
  } from '../lib/songs/device';
  import { exportSongs } from '../lib/formats/exportSongs';
  import { addSongsToCurrentList } from '../lib/lists/addFromElsewhere';
  import { applyDetails, emptyDetailsChange, isEmptyChange, type DetailsChange } from './bulkDetails';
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

  // --- Bulk actions (task 1d-06) ---
  // "Send to shared library" is left out: device songs leave the device
  // only in a file the user exports (CLAUDE.md hard rule 4). Export, then
  // Import for the shared library, does it within that rule.
  let picked = $state(new Set<string>());
  /** What the last bulk change replaced, for Undo. */
  let undoSongs = $state.raw<{ songs: Song[]; deletedIds: string[] } | null>(null);
  let bulkNotice = $state<string | null>(null);
  let busy = $state(false);
  let detailsDialog = $state<HTMLDialogElement>();
  let change = $state<DetailsChange>(emptyDetailsChange());

  const chosen = $derived(sorted.filter((s) => picked.has(s.id)));
  const allShownPicked = $derived(shown.length > 0 && shown.every((s) => picked.has(s.id)));

  function toggle(id: string, on: boolean) {
    const next = new Set(picked);
    if (on) next.add(id);
    else next.delete(id);
    picked = next;
  }

  function toggleAllShown(on: boolean) {
    const next = new Set(picked);
    for (const s of shown) {
      if (on) next.add(s.id);
      else next.delete(s.id);
    }
    picked = next;
  }

  /** Runs a bulk action, showing a storage problem instead of failing silently. */
  async function run(action: () => Promise<void>) {
    busy = true;
    problem = null;
    try {
      await action();
    } catch (error) {
      console.error(error);
      problem = t('device.storageProblem');
    } finally {
      busy = false;
    }
  }

  function exportChosen(format: 'text' | 'openlyrics') {
    void run(async () => {
      const name = await exportSongs(chosen, format);
      bulkNotice = t('bulk.exported', { name });
      undoSongs = null;
    });
  }

  function addToList() {
    void run(async () => {
      const ids = chosen.map((s) => s.id);
      const title = await addSongsToCurrentList(ids, t('list.defaultTitle'));
      bulkNotice = t('bulk.added', { n: localDigits(ids.length), list: title });
      undoSongs = null;
    });
  }

  function openDetails() {
    change = emptyDetailsChange();
    detailsDialog?.showModal();
  }

  function applyDetailsChange(event: SubmitEvent) {
    event.preventDefault();
    if (isEmptyChange(change)) return;
    const before = chosen;
    void run(async () => {
      for (const song of before) await saveDeviceSong(applyDetails(song, change));
      detailsDialog?.close();
      undoSongs = { songs: before, deletedIds: [] };
      bulkNotice = t('bulk.detailsDone', { n: localDigits(before.length) });
      await load();
    });
  }

  /** Asks first, and offers Undo after (CLAUDE.md hard rule 6). */
  function deleteChosen() {
    const before = chosen;
    if (!window.confirm(t('bulk.deleteConfirm', { n: localDigits(before.length) }))) return;
    void run(async () => {
      await deleteDeviceSongs(before.map((s) => s.id));
      undoSongs = { songs: before, deletedIds: before.map((s) => s.id) };
      bulkNotice = t('bulk.deleted', { n: localDigits(before.length) });
      picked = new Set();
      await load();
    });
  }

  function undoBulk() {
    const last = undoSongs;
    if (!last) return;
    void run(async () => {
      await restoreDeviceSongs(last.songs);
      undoSongs = null;
      bulkNotice = t('bulk.undone');
      await load();
    });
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
  <!-- Outside the list, so Undo stays after the last song was deleted. -->
  {#if bulkNotice}
    <div class="bulk-notice" role="status">
      <span>{bulkNotice}</span>
      {#if undoSongs}<button type="button" class="small" disabled={busy} onclick={undoBulk}>{t('common.undo')}</button>{/if}
    </div>
  {/if}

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
    {#if picked.size > 0}
      <!-- Actions on the chosen songs (task 1d-06). -->
      <div class="bulk-bar" role="toolbar" aria-label={t('bulk.label')}>
        <span class="bulk-count">{t('bulk.selected', { n: localDigits(picked.size) })}</span>
        <button type="button" class="small" disabled={busy} onclick={() => exportChosen('text')}>{t('bulk.exportText')}</button>
        <button type="button" class="small" disabled={busy} onclick={() => exportChosen('openlyrics')}
          >{t('bulk.exportOpenLyrics')}</button
        >
        <button type="button" class="small" disabled={busy} onclick={addToList}>{t('bulk.addToList')}</button>
        <button type="button" class="small" disabled={busy} onclick={openDetails}>{t('bulk.setDetails')}</button>
        <button type="button" class="small danger" disabled={busy} onclick={deleteChosen}>{t('device.delete')}</button>
        <button type="button" class="small plain" onclick={() => (picked = new Set())}>{t('bulk.clear')}</button>
      </div>
    {/if}
    {#if shown.length === 0}
      <p class="note">{t('songs.noMatch')}</p>
    {:else}
      <table>
        <thead>
          <tr>
            <th scope="col" class="pick">
              <input
                type="checkbox"
                aria-label={t('bulk.selectAll')}
                title={t('bulk.selectAll')}
                checked={allShownPicked}
                onchange={(e) => toggleAllShown(e.currentTarget.checked)}
              />
            </th>
            <th scope="col" class="number">{t('songEditor.number')}</th>
            <th scope="col">{t('songEditor.title')}</th>
            <th scope="col" class="date">{t('device.changed')}</th>
          </tr>
        </thead>
        <tbody>
          {#each shown as song (song.id)}
            <tr class:picked={picked.has(song.id)}>
              <td class="pick">
                <input
                  type="checkbox"
                  aria-label={t('bulk.selectSong', { title: song.title })}
                  checked={picked.has(song.id)}
                  onchange={(e) => toggle(song.id, e.currentTarget.checked)}
                />
              </td>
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

<dialog bind:this={detailsDialog} aria-labelledby="details-title" class="details-dialog">
  <form onsubmit={applyDetailsChange}>
    <h2 id="details-title">{t('bulk.detailsTitle', { n: localDigits(picked.size) })}</h2>
    <p class="note">{t('bulk.detailsNote')}</p>
    <label>
      <span>{t('songEditor.songbook')}</span>
      <input bind:value={change.songbook} autocomplete="off" />
    </label>
    <label>
      <span>{t('songEditor.license')}</span>
      <select bind:value={change.license}>
        <option value="keep">{t('bulk.keepLicense')}</option>
        <option value="permission">{t('songEditor.licensePermission')}</option>
        <option value="public-domain">{t('songEditor.licensePublicDomain')}</option>
        <option value="unknown">{t('songEditor.licenseUnknown')}</option>
      </select>
    </label>
    <label>
      <span>{t('songEditor.authors')}</span>
      <input bind:value={change.authors} autocomplete="off" />
    </label>
    <label>
      <span>{t('songEditor.copyright')}</span>
      <input bind:value={change.copyright} autocomplete="off" />
    </label>
    <div class="dialog-buttons">
      <button type="button" class="small" onclick={() => detailsDialog?.close()}>{t('common.cancel')}</button>
      <button type="submit" disabled={busy || isEmptyChange(change)}>{t('bulk.apply')}</button>
    </div>
  </form>
</dialog>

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

  th.pick,
  td.pick {
    width: 2.5em;
  }

  .pick input {
    width: 18px;
    height: 18px;
    accent-color: var(--accent);
  }

  tr.picked {
    background: color-mix(in srgb, var(--accent) 10%, transparent);
  }

  .bulk-bar,
  .bulk-notice {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    flex-wrap: wrap;
    margin: var(--space-2) 0;
    padding: var(--space-3) var(--space-4);
    border-radius: var(--radius-md);
  }

  .bulk-bar {
    background: var(--raised);
    border: 1px solid var(--accent);
  }

  .bulk-notice {
    border: 1px solid var(--line);
    font-size: var(--text-secondary);
  }

  .bulk-count {
    margin-right: var(--space-3);
    font-weight: 700;
  }

  .small {
    height: var(--control-sm);
    padding: 0 var(--space-4);
    background: var(--raised);
    color: var(--text);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    font-size: var(--text-secondary);
    font-weight: 600;
    cursor: pointer;
  }

  .small.danger {
    color: var(--danger);
  }

  .small.plain {
    background: transparent;
    border-color: transparent;
    color: var(--text-muted);
  }

  .small:disabled {
    opacity: 0.5;
    cursor: default;
  }

  .details-dialog {
    width: min(460px, calc(100vw - 32px));
    padding: var(--space-8);
    background: var(--panel);
    color: var(--text);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-lg);
  }

  .details-dialog::backdrop {
    background: rgb(0 0 0 / 0.6);
  }

  .details-dialog form {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .details-dialog h2 {
    margin: 0;
    font-size: var(--text-title);
  }

  .details-dialog .note {
    margin: 0;
  }

  .details-dialog label {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  .details-dialog input,
  .details-dialog select {
    height: var(--control-md);
    padding: 0 var(--space-3);
    background: var(--bg);
    color: var(--text);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
  }

  .dialog-buttons {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-3);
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
