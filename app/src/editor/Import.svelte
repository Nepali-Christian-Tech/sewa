<script lang="ts">
  // Import songs (task 1b-07): choose files, see every song in a table with
  // notes, pick the destination, then import. Nothing is saved before the
  // Import button. To this device needs no account; to the shared library
  // makes drafts (an editor checks and publishes each).
  import { onMount, tick } from 'svelte';
  import { localDigits, t } from '../lib/i18n/i18n.svelte';
  import { loadFormats, readImportFiles } from '../lib/formats';
  import { loadLyrics, type LyricsEngine } from '../lib/lyrics';
  import type { ApiClient, Editor } from '../lib/api/client';
  import { addDeviceSongs, deviceRows, listDeviceSongs } from '../lib/songs/device';
  import type { SearchRow, Song } from '../lib/songs/types';
  import { errorText } from './errors';
  import { initiallySelected, notesFor, previewRows, type Note, type PreviewRow } from './importRows';
  import type { ImportRow } from '../lib/formats';

  interface Props {
    api: ApiClient;
    /** Logged in: the shared library is offered too. */
    me: Editor | null;
  }

  let { api, me }: Props = $props();

  let destination = $state<'device' | 'server'>('device');
  let phase = $state<'choose' | 'reading' | 'preview' | 'saving' | 'done'>('choose');
  /** What the files held; a row's key is its place here. */
  let found = $state.raw<ImportRow[]>([]);
  /** Keys of rows already imported (removed from the table). */
  let done = $state(new Set<number>());
  /** Songs a new one might duplicate, by where they are. */
  let existing = $state.raw<{ library: SearchRow[]; device: SearchRow[]; server: SearchRow[] }>({
    library: [],
    device: [],
    server: [],
  });
  let selected = $state(new Set<number>());
  let progress = $state(0);
  let problem = $state<string | null>(null);
  let result = $state<{ count: number; failed: number; to: 'device' | 'server' } | null>(null);
  let engine = $state.raw<LyricsEngine | null>(null);
  let fileInput = $state<HTMLInputElement>();

  // Duplicates are checked where the songs are going: a song already on
  // this device is not in the shared library, and the other way round.
  const rows = $derived.by(() => {
    if (!engine) return [];
    const against =
      destination === 'device'
        ? [...existing.library, ...existing.device]
        : [...existing.library, ...existing.server];
    return previewRows(found, against, engine.labelLines).filter((r) => !done.has(r.key));
  });
  const importable = $derived(rows.filter((r) => r.selectable));
  const chosen = $derived(rows.filter((r) => r.selectable && selected.has(r.key)));

  onMount(() => {
    if (me) destination = 'server';
    // Start loading both WASM files while the user picks files.
    void loadFormats();
    void loadLyrics().then((e) => (engine = e));
  });

  /** Everything a new song might duplicate: the library, this device, and (logged in) server drafts. */
  async function existingRows(): Promise<typeof existing> {
    const [library, device, server] = await Promise.all([
      fetch(`${import.meta.env.BASE_URL}songs/index.json`)
        .then((r) => (r.ok ? (r.json() as Promise<SearchRow[]>) : []))
        .catch(() => [] as SearchRow[]),
      listDeviceSongs().catch(() => [] as Song[]),
      me ? api.listSongs() : null,
    ]);
    return {
      library: Array.isArray(library) ? library : [],
      device: deviceRows(device, null),
      server: server?.ok ? server.data.map((s) => ({ id: s.id, t: s.title, tr: '', f: '', fr: '', n: [], l: '' })) : [],
    };
  }

  async function read(event: Event) {
    const input = event.currentTarget as HTMLInputElement;
    const files = [...(input.files ?? [])];
    if (files.length === 0) return;
    phase = 'reading';
    problem = null;
    result = null;
    const [reader, lyrics, known, loaded] = await Promise.all([
      loadFormats(),
      loadLyrics(),
      existingRows(),
      Promise.all(files.map(async (f) => ({ name: f.name, bytes: new Uint8Array(await f.arrayBuffer()) }))),
    ]);
    engine = lyrics;
    existing = known;
    found = await readImportFiles(reader, loaded);
    done = new Set();
    selected = initiallySelected(rows);
    phase = 'preview';
  }

  function toggle(key: number, on: boolean) {
    const next = new Set(selected);
    if (on) next.add(key);
    else next.delete(key);
    selected = next;
  }

  async function importNow() {
    const songs = chosen.map((r) => r.imported!.song);
    if (songs.length === 0) return;
    phase = 'saving';
    progress = 0;
    problem = null;
    if (destination === 'device') {
      try {
        const romanize = engine?.romanize ?? ((text: string) => text);
        await addDeviceSongs(songs, (s) => s.titleRoman ?? romanize(s.title));
        done = new Set([...done, ...chosen.map((r) => r.key)]);
        result = { count: songs.length, failed: 0, to: 'device' };
        phase = 'done';
      } catch (error) {
        console.error(error);
        problem = t('import.storageProblem');
        phase = 'preview';
      }
      return;
    }
    const sent = chosen;
    const answer = await api.importSongs(
      songs.map(({ version: _v, updatedAt: _u, ...input }) => input),
      (n) => (progress = n),
    );
    const createdKeys = new Set(answer.created.map((c) => sent[c.index]?.key));
    done = new Set([...done, ...[...createdKeys].filter((k) => k !== undefined)]);
    result = { count: answer.created.length, failed: answer.failed.length, to: 'server' };
    if (answer.error) problem = errorText(answer.error);
    phase = answer.created.length > 0 ? 'done' : 'preview';
  }

  /** Another destination checks duplicates against other songs: choose again. */
  async function changeDestination() {
    await tick(); // let `destination` (and so `rows`) update first
    selected = initiallySelected(rows);
  }

  function again() {
    found = [];
    done = new Set();
    selected = new Set();
    result = null;
    problem = null;
    phase = 'choose';
    if (fileInput) fileInput.value = '';
  }

  function say(note: Note): string {
    return t(note.key, { ...note.values, ...(note.field ? { field: t(note.field) } : {}) });
  }

  function number(row: PreviewRow): string {
    const entry = row.imported?.song.songbooks[0]?.entry;
    return entry ? localDigits(entry) : '';
  }
</script>

<section class="card" aria-labelledby="import-title">
  <h1 id="import-title">{t('import.title')}</h1>
  <p class="note">{t('import.intro')}</p>

  {#if me}
    <fieldset class="dest">
      <legend>{t('import.dest')}</legend>
      <label
        ><input type="radio" bind:group={destination} value="server" onchange={changeDestination} />
        {t('import.destServer')}</label
      >
      <label
        ><input type="radio" bind:group={destination} value="device" onchange={changeDestination} />
        {t('import.destDevice')}</label
      >
    </fieldset>
  {:else}
    <p>{t('import.destDevice')}</p>
  {/if}

  <label class="files">
    <span>{t('import.choose')}</span>
    <input
      bind:this={fileInput}
      type="file"
      multiple
      accept=".txt,.xml,.cho,.chordpro,.chopro,.crd,.pro,.show,.project,.zip,text/plain,application/xml,application/zip"
      disabled={phase === 'reading' || phase === 'saving'}
      onchange={read}
    />
  </label>

  {#if phase === 'reading'}<p class="note" role="status">{t('import.reading')}</p>{/if}
  {#if problem}<p class="problem" role="alert">{problem}</p>{/if}

  {#if result}
    <div class="result" role="status">
      <p>
        {result.to === 'device'
          ? t('import.doneDevice', { n: localDigits(result.count) })
          : t('import.doneServer', { n: localDigits(result.count) })}
      </p>
      {#if result.failed > 0}<p class="problem">{t('import.failed', { n: localDigits(result.failed) })}</p>{/if}
      <p class="links">
        <a href={result.to === 'device' ? '#device' : '#'}>
          {result.to === 'device' ? t('import.openDevice') : t('import.openSongs')}
        </a>
        <button type="button" class="secondary" onclick={again}>{t('import.another')}</button>
      </p>
    </div>
  {/if}

  {#if (phase === 'preview' || phase === 'saving' || phase === 'done') && rows.length > 0}
    <div class="bar">
      <span>{t('import.selected', { n: localDigits(chosen.length), total: localDigits(importable.length) })}</span>
      <button type="button" class="secondary" onclick={() => (selected = new Set(importable.map((r) => r.key)))}
        >{t('import.selectAll')}</button
      >
      <button type="button" class="secondary" onclick={() => (selected = new Set())}>{t('import.selectNone')}</button>
      <span class="spacer"></span>
      {#if phase === 'saving' && destination === 'server'}
        <span role="status">{t('import.progress', { n: localDigits(progress), total: localDigits(chosen.length) })}</span>
      {/if}
      <button type="button" disabled={chosen.length === 0 || phase === 'saving'} onclick={importNow}>
        {t('import.button', { n: localDigits(chosen.length) })}
      </button>
    </div>

    <div class="table">
      <table>
        <thead>
          <tr>
            <th scope="col">{t('import.colInclude')}</th>
            <th scope="col">{t('import.colTitle')}</th>
            <th scope="col">{t('import.colNumber')}</th>
            <th scope="col">{t('import.colFile')}</th>
            <th scope="col">{t('import.colNotes')}</th>
          </tr>
        </thead>
        <tbody>
          {#each rows as row (row.key)}
            {@const notes = notesFor(row)}
            <tr class:off={!row.selectable}>
              <td>
                <input
                  type="checkbox"
                  aria-label={t('import.includeOne', { title: row.imported?.song.title ?? row.file })}
                  checked={selected.has(row.key)}
                  disabled={!row.selectable || phase === 'saving'}
                  onchange={(e) => toggle(row.key, e.currentTarget.checked)}
                />
              </td>
              <td class="title">{row.imported?.song.title ?? '—'}</td>
              <td>{number(row)}</td>
              <td class="file">{row.file}</td>
              <td>
                {#each notes.problems as note, i (i)}<p class="problem">{say(note)}</p>{/each}
                {#each notes.notes as note, i (i)}<p class="note">{say(note)}</p>{/each}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</section>

<style>
  .dest {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: var(--space-4) 0;
    padding: var(--space-3) var(--space-4);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
  }

  .dest label {
    display: flex;
    gap: var(--space-3);
    align-items: center;
  }

  .files {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    margin: var(--space-4) 0;
    font-weight: 600;
  }

  .files input {
    height: auto;
    padding: var(--space-3);
  }

  .bar {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    flex-wrap: wrap;
    margin: var(--space-4) 0;
  }

  .spacer {
    flex: 1;
  }

  .secondary {
    background: var(--raised);
    color: var(--text);
    border: 1px solid var(--line-strong);
  }

  .result {
    margin: var(--space-4) 0;
    padding: var(--space-4);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
  }

  .result p {
    margin: 0 0 var(--space-2);
  }

  .links {
    display: flex;
    gap: var(--space-6);
    align-items: center;
    flex-wrap: wrap;
  }

  .links a {
    color: var(--accent);
    font-weight: 700;
  }

  .table {
    overflow-x: auto;
  }

  table {
    width: 100%;
    border-collapse: collapse;
    font-size: var(--text-secondary);
  }

  th,
  td {
    padding: var(--space-2) var(--space-3);
    border-bottom: 1px solid var(--line);
    text-align: left;
    vertical-align: top;
  }

  th {
    color: var(--text-muted);
    font-weight: 600;
  }

  td p {
    margin: 0;
  }

  .title {
    font-weight: 600;
    font-size: var(--text-body);
  }

  .file {
    color: var(--text-muted);
    word-break: break-all;
  }

  tr.off .title {
    color: var(--text-muted);
  }

  input[type='checkbox'] {
    width: 18px;
    height: 18px;
  }
</style>
