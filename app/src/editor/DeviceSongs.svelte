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
  import { exportSongs, type ExportFormat } from '../lib/formats/exportSongs';
  import { printSongs } from '../lib/print/printSongs';
  import { addSongsToCurrentList } from '../lib/lists/addFromElsewhere';
  import { applyDetails, emptyDetailsChange, isEmptyChange, type DetailsChange } from './bulkDetails';
  import { backupBlob } from '../lib/backup/backup';
  import { downloadFile } from '../lib/download';
  import type { Song } from '../lib/songs/types';
  import { shortDate } from './errors';
  import { looseDevanagari, looseRoman } from '../lib/songs/normalize';
  import { loadLyrics, type LyricsEngine } from '../lib/lyrics';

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
        // "Title, words, or number": the words too (task 1d-05 design).
        (devanagari !== '' && looseDevanagari(s.lyrics).includes(devanagari)) ||
        (roman !== '' && looseRoman(`${s.title} ${s.titleRoman ?? ''}`).includes(roman)) ||
        // The id holds the romanized title (d_namuna-git-…), as in the shared song list.
        (roman !== '' && s.id.includes(roman.replace(/\s+/g, '-'))),
    );
  });
  const due = $derived(songs !== null && needsBackup(songs, lastBackup));

  // The lyrics engine counts each song's sections for the table. Until it
  // has loaded (or if it cannot), the column stays empty.
  let engine = $state<LyricsEngine | null>(null);

  onMount(() => {
    void load();
    void loadLyrics()
      .then((loaded) => (engine = loaded))
      .catch(() => {});
  });

  function sectionsOf(song: Song): string {
    if (!engine) return '';
    if (song.lyrics.trim() === '') return t('device.noSections');
    const n = engine.parse(song.lyrics).sections.length;
    return n === 1 ? t('songEditor.sectionOne') : t('songEditor.sectionCount', { n: localDigits(n) });
  }

  const LANGS: Record<string, string> = { ne: 'नेपाली', en: 'English' };

  /** The Export menu on the selection bar. */
  let exportOpen = $state(false);

  // A bulk notice (and its Undo) shows for ten seconds, then goes.
  $effect(() => {
    if (!bulkNotice) return;
    const timer = setTimeout(() => {
      bulkNotice = null;
      undoSongs = null;
    }, 10_000);
    return () => clearTimeout(timer);
  });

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

  function exportChosen(format: ExportFormat) {
    exportOpen = false;
    void run(async () => {
      const name = await exportSongs(chosen, format);
      bulkNotice = t('bulk.exported', { name });
      undoSongs = null;
    });
  }

  /** Lyric sheets for the chosen songs, in a new tab (task 2b-03). */
  async function printChosen() {
    const songs = chosen;
    if (!(await printSongs(t('print.title'), () => songs))) bulkNotice = t('print.blocked');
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

<!-- Laid out as the "Songs on this device" boards on the design canvas (task 1d-05). -->
<section class="songs-page" aria-labelledby="device-title">
  <div class="head">
    <div class="head-text">
      <h1 id="device-title">{t('device.title')}</h1>
      <p>
        {songs && songs.length > 0
          ? `${songs.length === 1 ? t('device.countOne') : t('device.count', { n: localDigits(songs.length) })} `
          : ''}{t('device.introShort')}
      </p>
    </div>
    <a class="button secondary" href="#import">{t('import.link')}</a>
    <a class="button primary" href="#device/new">
      <svg aria-hidden="true" width="14" height="14" viewBox="0 0 16 16"><path d="M8 3v10M3 8h10" /></svg>
      {t('songs.new')}
    </a>
  </div>
  {#if notice}<p class="notice" role="status">{notice}</p>{/if}
  {#if problem}<p class="problem" role="alert">{problem}</p>{/if}

  {#if songs !== null && songs.length > 0 && (due || done)}
    <div class="banner" role={due ? 'alert' : 'status'}>
      {#if due}
        <svg aria-hidden="true" width="18" height="18" viewBox="0 0 16 16" class="warn-icon"
          ><path d="M8 2 1.5 13.5h13L8 2z" /><path d="M8 6.5v3.2M8 11.6v.1" /></svg
        >
        <span class="banner-text">
          {lastBackup ? t('device.backupStale', { date: shortDate(lastBackup) }) : t('device.backupNone')}
        </span>
        <button type="button" class="small" onclick={backup}>{t('device.backupFile')}</button>
      {:else}
        <span class="banner-text">{t('device.backupDone')}</span>
      {/if}
    </div>
  {/if}

  {#if songs === null}
    <p class="note">{t('editor.checking')}</p>
  {:else if songs.length === 0}
    <p class="note">{t('device.none')}</p>
  {:else}
    <label class="find">
      {t('device.find')}
      <input type="search" placeholder={t('device.findPlaceholder')} bind:value={filter} autocomplete="off" />
    </label>

    {#if picked.size > 0}
      <!-- Actions on the chosen songs (task 1d-06). -->
      <div class="bulk-bar" role="toolbar" aria-label={t('bulk.label')}>
        <span class="bulk-count"
          >{picked.size === 1 ? t('bulk.songSelected') : t('bulk.songsSelected', { n: localDigits(picked.size) })}</span
        >
        <div class="menu-wrap">
          <button
            type="button"
            class="small strong"
            aria-haspopup="true"
            aria-expanded={exportOpen}
            disabled={busy}
            onclick={() => (exportOpen = !exportOpen)}
          >
            {t('bulk.export')}
            <svg aria-hidden="true" width="12" height="12" viewBox="0 0 16 16"><path d="m3 6 5 5 5-5" /></svg>
          </button>
          {#if exportOpen}
            <div class="menu" role="menu">
              <button type="button" role="menuitem" onclick={() => exportChosen('text')}>{t('bulk.exportText')}</button>
              <button type="button" role="menuitem" onclick={() => exportChosen('openlyrics')}>{t('bulk.exportOpenLyrics')}</button>
              <button type="button" role="menuitem" onclick={() => exportChosen('freeshow')}>{t('bulk.exportFreeShow')}</button>
              <button type="button" role="menuitem" onclick={() => exportChosen('chordpro')}>{t('bulk.exportChordPro')}</button>
            </div>
          {/if}
        </div>
        <button type="button" class="small" disabled={busy} onclick={addToList}>{t('bulk.addToList')}</button>
        <button type="button" class="small" disabled={busy} onclick={printChosen}>{t('print.button')}</button>
        <button type="button" class="small" disabled={busy} onclick={openDetails}>{t('bulk.setDetails')}</button>
        <span class="bar-divider" aria-hidden="true"></span>
        <button type="button" class="small" disabled={busy} onclick={deleteChosen}>
          <svg aria-hidden="true" width="14" height="14" viewBox="0 0 16 16"
            ><path d="M2.5 4.5h11M6 4.5V3h4v1.5M4 4.5l.7 8.5h6.6l.7-8.5M6.7 7v3.5M9.3 7v3.5" /></svg
          >
          {t('device.delete')}
        </button>
        <button type="button" class="link-btn" onclick={() => (picked = new Set())}>{t('bulk.clear')}</button>
      </div>
    {/if}

    {#if shown.length === 0}
      <p class="note">{t('songs.noMatch')}</p>
    {:else}
      <div class="table-wrap">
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
              <th scope="col">{t('device.colSong')}</th>
              <th scope="col">{t('songEditor.lang')}</th>
              <th scope="col">{t('device.colSections')}</th>
              <th scope="col">{t('device.changed')}</th>
              <th scope="col" class="actions">{t('device.colActions')}</th>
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
                <td>
                  <a class="title" href={`#device/${song.id}`}>{song.title}</a>
                  <div class="sub">
                    {[song.songbooks[0]?.entry ? localDigits(song.songbooks[0].entry) : '', song.titleRoman ?? '']
                      .filter(Boolean)
                      .join(' · ')}
                  </div>
                </td>
                <td class="muted">{LANGS[song.lang] ?? song.lang}</td>
                <td class="muted">{sectionsOf(song)}</td>
                <td class="muted">{shortDate(song.updatedAt)}</td>
                <td class="actions">
                  <a class="small edit" href={`#device/${song.id}`} aria-label={t('device.editSong', { title: song.title })}
                    >{t('device.edit')}</a
                  >
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  {/if}

  <!-- Outside the list, so Undo stays after the last song was deleted. -->
  {#if bulkNotice}
    <div class="toast" role="status">
      <span>{bulkNotice}</span>
      {#if undoSongs}<button type="button" class="small strong" disabled={busy} onclick={undoBulk}>{t('common.undo')}</button>{/if}
    </div>
  {/if}
</section>

<dialog bind:this={detailsDialog} aria-labelledby="details-title" class="details-dialog">
  <form onsubmit={applyDetailsChange}>
    <h2 id="details-title">{t('bulk.detailsTitle', { n: localDigits(picked.size) })}</h2>
    <p class="note">{t('bulk.detailsNote')}</p>
    <label>
      {t('songEditor.songbook')}
      <input bind:value={change.songbook} autocomplete="off" />
    </label>
    <label>
      {t('songEditor.license')}
      <select bind:value={change.license}>
        <option value="keep">{t('bulk.keepLicense')}</option>
        <option value="permission">{t('songEditor.licensePermission')}</option>
        <option value="public-domain">{t('songEditor.licensePublicDomain')}</option>
        <option value="unknown">{t('songEditor.licenseUnknown')}</option>
      </select>
    </label>
    <label>
      {t('songEditor.authors')}
      <input bind:value={change.authors} autocomplete="off" />
    </label>
    <label>
      {t('songEditor.copyright')}
      <input bind:value={change.copyright} autocomplete="off" />
    </label>
    <div class="dialog-buttons">
      <button type="button" class="small" onclick={() => detailsDialog?.close()}>{t('common.cancel')}</button>
      <button type="submit" class="small strong" disabled={busy || isEmptyChange(change)}>{t('bulk.apply')}</button>
    </div>
  </form>
</dialog>

<style>
  .songs-page {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
  }

  svg {
    flex: none;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.6;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-4);
  }

  .head-text {
    display: flex;
    flex-direction: column;
    gap: 2px;
    margin-right: auto;
  }

  h1 {
    margin: 0;
    font-size: var(--text-title);
    font-weight: 600;
  }

  .head-text p {
    margin: 0;
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  .button {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    height: var(--control-md);
    padding: 0 var(--space-6);
    border-radius: var(--radius-md);
    text-decoration: none;
  }

  .button.primary {
    background: var(--accent);
    color: var(--on-accent);
    font-weight: 700;
  }

  .button.secondary {
    background: var(--raised);
    color: var(--text);
    border: 1px solid var(--line-strong);
    font-weight: 500;
  }

  .notice {
    margin: 0;
    color: var(--text-muted);
    font-weight: 600;
  }

  .banner {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px var(--space-6);
    padding: 10px var(--space-5);
    background: var(--panel);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-lg);
  }

  .warn-icon {
    color: var(--accent);
  }

  .banner-text {
    flex: 1 1 320px;
    min-width: 0;
  }

  .find {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    max-width: 420px;
    color: var(--text-muted);
    font-size: var(--text-small);
  }

  input,
  select {
    height: var(--control-md);
    padding: 0 10px;
    background: var(--bg);
    color: var(--text);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-md);
    font: inherit;
    font-size: var(--text-body);
  }

  input:focus,
  select:focus {
    border-color: var(--accent);
    outline: none;
  }

  /* Small buttons: the selection bar, the banner, the table, the dialog. */
  .small {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    height: 32px;
    padding: 0 var(--space-4);
    background: var(--panel);
    color: var(--text);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    font: inherit;
    font-size: var(--text-secondary);
    text-decoration: none;
    cursor: pointer;
  }

  .small.strong {
    background: var(--accent);
    color: var(--on-accent);
    border-color: var(--accent);
    font-weight: 700;
  }

  .small:disabled {
    opacity: 0.5;
    cursor: default;
  }

  .link-btn {
    margin-left: auto;
    height: 32px;
    padding: 0 10px;
    background: transparent;
    color: var(--accent);
    border: 0;
    font: inherit;
    font-size: var(--text-secondary);
    font-weight: 500;
    text-decoration: underline;
    cursor: pointer;
  }

  .bulk-bar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3) var(--space-4);
    background: var(--raised);
    border: 1px solid var(--accent);
    border-radius: var(--radius-lg);
  }

  .bulk-count {
    margin-right: var(--space-3);
    font-weight: 600;
  }

  .bar-divider {
    width: 1px;
    height: 20px;
    background: var(--line-strong);
  }

  .menu-wrap {
    position: relative;
  }

  .menu {
    position: absolute;
    top: calc(100% + var(--space-1));
    left: 0;
    z-index: 5;
    display: flex;
    flex-direction: column;
    min-width: 200px;
    padding: var(--space-1);
    background: var(--panel);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-md);
    box-shadow: 0 12px 32px rgb(0 0 0 / 0.35);
  }

  .menu button {
    height: var(--control-md);
    padding: 0 var(--space-4);
    background: none;
    color: var(--text);
    border: 0;
    border-radius: var(--radius-sm);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  .menu button:hover,
  .menu button:focus-visible {
    background: var(--raised);
  }

  /* The table, in a bordered box that scrolls sideways on a narrow window. */
  .table-wrap {
    overflow-x: auto;
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
  }

  table {
    width: 100%;
    min-width: 680px;
    border-collapse: collapse;
    text-align: left;
  }

  thead tr {
    background: var(--panel);
    color: var(--text-muted);
    font-size: var(--text-label);
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
  }

  th {
    padding: 10px var(--space-5);
    font-weight: 600;
  }

  td {
    padding: 10px var(--space-5);
    border-top: 1px solid var(--line);
  }

  th.pick,
  td.pick {
    width: 44px;
    padding-right: 0;
  }

  .pick input {
    width: 18px;
    height: 18px;
    margin: 0;
    vertical-align: middle;
    accent-color: var(--accent);
  }

  tr.picked {
    background: var(--raised);
  }

  .title {
    color: var(--text);
    font-size: 15px;
    font-weight: 600;
    text-decoration: none;
  }

  .title:hover,
  .title:focus-visible {
    color: var(--accent);
    text-decoration: underline;
  }

  .sub {
    color: var(--text-muted);
    font-size: var(--text-small);
  }

  .muted {
    color: var(--text-muted);
  }

  .actions {
    text-align: right;
  }

  /* Undo after a bulk change: a notice at the bottom of the window. */
  .toast {
    position: sticky;
    bottom: var(--space-6);
    align-self: center;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3) var(--space-6);
    padding: 10px var(--space-6);
    background: var(--panel);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-lg);
    box-shadow: 0 12px 32px rgb(0 0 0 / 0.35);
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
    font-size: var(--text-small);
  }

  .dialog-buttons {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-3);
  }
</style>
