<script lang="ts">
  // Export and backup (task 1b-08), on this device with no account:
  // - export songs (this device's, or the public library's) as plain text
  //   or OpenLyrics;
  // - download the full backup;
  // - restore a backup, after a summary and a confirmation (hard rule 6).
  // Files are made in the browser and downloaded; nothing is uploaded.
  import { onMount } from 'svelte';
  import { localDigits, t } from '../lib/i18n/i18n.svelte';
  import { getAll } from '../lib/db/db';
  import { loadFormats } from '../lib/formats';
  import { fileName, makeZip } from '../lib/formats/zipWrite';
  import { looseDevanagari, looseRoman } from '../lib/songs/normalize';
  import { listDeviceSongs } from '../lib/songs/device';
  import type { Song } from '../lib/songs/types';
  import { downloadFile } from '../lib/download';
  import {
    applyRestore,
    backupBlob,
    planRestoreHere,
    readBackup,
    type BackupProblem,
    type RestorePlan,
  } from '../lib/backup/backup';
  import { shortDate } from './errors';

  let device = $state.raw<Song[] | null>(null);
  let library = $state.raw<Song[] | null>(null);
  let source = $state<'device' | 'library'>('device');
  let format = $state<'text' | 'openlyrics'>('text');
  let filter = $state('');
  let picked = $state(new Set<string>());
  let exported = $state<string | null>(null);
  let backedUp = $state(false);

  let plan = $state.raw<RestorePlan | null>(null);
  let planFrom = $state('');
  let skipped = $state(0);
  let restoreProblem = $state<string | null>(null);
  let restored = $state(false);
  let restoreInput = $state<HTMLInputElement>();

  const songs = $derived([...((source === 'device' ? device : library) ?? [])].sort(byTitle));
  const shown = $derived.by(() => {
    const query = filter.trim();
    if (!query) return songs;
    const devanagari = looseDevanagari(query);
    const roman = looseRoman(query);
    return songs.filter(
      (s) =>
        s.songbooks.some((b) => b.entry === query) ||
        looseDevanagari(s.title).includes(devanagari) ||
        (roman !== '' && looseRoman(s.titleRoman ?? s.title).includes(roman)),
    );
  });
  const chosen = $derived(songs.filter((s) => picked.has(s.id)));

  function byTitle(a: Song, b: Song) {
    return a.title.localeCompare(b.title);
  }

  onMount(() => {
    void listDeviceSongs()
      .then((s) => {
        device = s;
        if (s.length === 0) source = 'library';
      })
      .catch(() => (device = []));
    void loadLibrary();
  });

  /** The public library as this device keeps it; fetched when it has none yet. */
  async function loadLibrary() {
    const here = await getAll<Song>('songs').catch(() => [] as Song[]);
    if (here.length > 0) {
      library = here;
      return;
    }
    try {
      const response = await fetch(`${import.meta.env.BASE_URL}songs/all.json`);
      library = response.ok ? ((await response.json()) as { songs: Song[] }).songs : [];
    } catch {
      library = [];
    }
  }

  function pickSource() {
    picked = new Set();
    exported = null;
  }

  function toggle(id: string, on: boolean) {
    const next = new Set(picked);
    if (on) next.add(id);
    else next.delete(id);
    picked = next;
  }

  async function exportNow() {
    if (chosen.length === 0) return;
    const formats = await loadFormats();
    const now = new Date();
    const day = now.toISOString().slice(0, 10);
    if (format === 'text') {
      const name = `songs-${day}.txt`;
      downloadFile(name, new Blob([formats.writePlainText(chosen)], { type: 'text/plain;charset=utf-8' }));
      exported = name;
      return;
    }
    const encoder = new TextEncoder();
    const used = new Set<string>();
    const files = chosen.map((song) => {
      // A readable, unique name: number and romanized title.
      let base = fileName([song.songbooks[0]?.entry, song.titleRoman ?? song.id.replace(/^[sd]_/, '')].filter(Boolean).join(' '));
      for (let n = 2; used.has(base); n++) base = `${fileName(song.titleRoman ?? song.id)}-${n}`;
      used.add(base);
      return { name: `${base}.xml`, bytes: encoder.encode(formats.writeOpenLyrics(song, now.toISOString())) };
    });
    if (files.length === 1 && files[0]) {
      downloadFile(files[0].name, new Blob([files[0].bytes as BlobPart], { type: 'application/xml' }));
      exported = files[0].name;
    } else {
      const name = `songs-openlyrics-${day}.zip`;
      downloadFile(name, new Blob([makeZip(files, now) as BlobPart], { type: 'application/zip' }));
      exported = name;
    }
  }

  async function backupNow() {
    const { blob, name } = await backupBlob();
    downloadFile(name, blob);
    backedUp = true;
  }

  const PROBLEMS: Record<BackupProblem, 'restore.notJson' | 'restore.notBackup' | 'restore.newerVersion'> = {
    notJson: 'restore.notJson',
    notBackup: 'restore.notBackup',
    newerVersion: 'restore.newerVersion',
  };

  async function readRestoreFile(event: Event) {
    const file = (event.currentTarget as HTMLInputElement).files?.[0];
    plan = null;
    restored = false;
    restoreProblem = null;
    if (!file) return;
    const read = readBackup(await file.text());
    if ('problem' in read) {
      restoreProblem = t(PROBLEMS[read.problem]);
      return;
    }
    skipped = read.skipped;
    planFrom = read.backup.exportedAt;
    plan = await planRestoreHere(read.backup);
  }

  async function restoreNow() {
    if (!plan || !window.confirm(t('restore.confirm'))) return;
    try {
      await applyRestore(plan);
      restored = true;
      plan = null;
      if (restoreInput) restoreInput.value = '';
      device = await listDeviceSongs();
    } catch (error) {
      console.error(error);
      restoreProblem = t('restore.failed');
    }
  }

  const n = (value: number) => localDigits(value);
</script>

<section class="card" aria-labelledby="export-title">
  <h1 id="export-title">{t('export.title')}</h1>

  <fieldset class="choice">
    <legend>{t('export.source')}</legend>
    <label
      ><input type="radio" bind:group={source} value="device" onchange={pickSource} />
      {t('export.sourceDevice', { n: n(device?.length ?? 0) })}</label
    >
    <label
      ><input type="radio" bind:group={source} value="library" onchange={pickSource} />
      {t('export.sourceLibrary', { n: n(library?.length ?? 0) })}</label
    >
  </fieldset>

  {#if (source === 'device' ? device : library) === null}
    <p class="note">{t('export.loading')}</p>
  {:else if songs.length === 0}
    <p class="note">{t('export.none')}</p>
  {:else}
    <div class="bar">
      <label class="visually-hidden" for="export-filter">{t('export.filter')}</label>
      <input id="export-filter" type="search" placeholder={t('export.filter')} bind:value={filter} autocomplete="off" />
      <button
        type="button"
        class="secondary"
        onclick={() => (picked = new Set([...picked, ...shown.map((s) => s.id)]))}>{t('export.selectAll')}</button
      >
      <button type="button" class="secondary" onclick={() => (picked = new Set())}>{t('export.selectNone')}</button>
    </div>
    <ul class="songs">
      {#each shown as song (song.id)}
        <li>
          <label>
            <input
              type="checkbox"
              checked={picked.has(song.id)}
              aria-label={t('export.pick', { title: song.title })}
              onchange={(e) => toggle(song.id, e.currentTarget.checked)}
            />
            {#if song.songbooks[0]?.entry}<span class="number">{localDigits(song.songbooks[0].entry)}</span>{/if}
            <span>{song.title}</span>
          </label>
        </li>
      {/each}
    </ul>

    <fieldset class="choice">
      <legend>{t('export.format')}</legend>
      <label><input type="radio" bind:group={format} value="text" /> {t('export.formatText')}</label>
      <label><input type="radio" bind:group={format} value="openlyrics" /> {t('export.formatOpenLyrics')}</label>
    </fieldset>
    <button type="button" disabled={chosen.length === 0} onclick={exportNow}>
      {t('export.download', { n: n(chosen.length) })}
    </button>
    {#if exported}<p class="note" role="status">{t('export.done', { name: exported })}</p>{/if}
  {/if}
</section>

<section class="card" aria-labelledby="backup-title">
  <h1 id="backup-title">{t('backup.title')}</h1>
  <p class="note">{t('backup.intro')}</p>
  <button type="button" onclick={backupNow}>{t('backup.download')}</button>
  {#if backedUp}<p class="note" role="status">{t('backup.done')}</p>{/if}
</section>

<section class="card" aria-labelledby="restore-title">
  <h1 id="restore-title">{t('restore.title')}</h1>
  <p class="note">{t('restore.intro')}</p>
  <label class="file">
    <span>{t('restore.choose')}</span>
    <input bind:this={restoreInput} type="file" accept=".json,application/json" onchange={readRestoreFile} />
  </label>
  {#if restoreProblem}<p class="problem" role="alert">{restoreProblem}</p>{/if}
  {#if plan}
    <ul class="summary">
      {#if planFrom}<li>{t('restore.from', { date: shortDate(planFrom) })}</li>{/if}
      <li>
        {t('restore.songs', { add: n(plan.songs.add.length), update: n(plan.songs.update.length), keep: n(plan.songs.keep) })}
      </li>
      <li>
        {t('restore.lists', { add: n(plan.lists.add.length), update: n(plan.lists.update.length), keep: n(plan.lists.keep) })}
      </li>
      <li>{t('restore.favorites', { n: n(plan.favorites.length) })}</li>
      <li>{t('restore.settings')}</li>
      {#if skipped > 0}<li>{t('restore.skipped', { n: n(skipped) })}</li>{/if}
    </ul>
    <button type="button" onclick={restoreNow}>{t('restore.button')}</button>
  {/if}
  {#if restored}<p class="note" role="status">{t('restore.done')}</p>{/if}
</section>

<style>
  section + section {
    margin-top: 0;
  }

  .choice {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: var(--space-4) 0;
    padding: var(--space-3) var(--space-4);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
  }

  .choice label,
  .songs label {
    display: flex;
    gap: var(--space-3);
    align-items: center;
  }

  .bar {
    display: flex;
    gap: var(--space-3);
    align-items: center;
    flex-wrap: wrap;
  }

  .bar input {
    flex: 1;
    min-width: 200px;
  }

  .secondary {
    background: var(--raised);
    color: var(--text);
    border: 1px solid var(--line-strong);
  }

  .songs {
    list-style: none;
    margin: var(--space-3) 0;
    padding: var(--space-2);
    max-height: 320px;
    overflow-y: auto;
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
  }

  .songs li {
    padding: var(--space-1) var(--space-2);
  }

  .songs input,
  .choice input {
    width: 18px;
    height: 18px;
  }

  .number {
    color: var(--text-muted);
    min-width: 3ch;
  }

  .file {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: var(--space-3) 0;
    font-weight: 600;
  }

  .file input {
    height: auto;
    padding: var(--space-3);
  }

  .summary {
    margin: var(--space-3) 0;
    padding-left: var(--space-6);
  }
</style>
