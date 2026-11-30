<script lang="ts">
  // The song editor (docs/DESIGN.md section 4; task 1b-04): fields, lyrics
  // with highlighted section labels, live slide preview, song order chips,
  // Save draft, Publish, and version history.
  //
  // Work is never lost silently: saving names the version it was based on,
  // so if someone else saved meanwhile the server refuses and this screen
  // shows their version next to a choice. Leaving with unsaved changes asks
  // first (CLAUDE.md hard rule 6).
  import { onMount, tick, untrack } from 'svelte';
  import { localDigits, t, type MessageKey } from '../lib/i18n/i18n.svelte';
  import { loadLyrics, type LyricsEngine } from '../lib/lyrics';
  import type { ApiClient, ApiFailure, Editor, SongRecord } from '../lib/api/client';
  import { errorText, shortDate } from './errors';
  import { emptyForm, formChanged, formFromSong, songFromForm, type SongForm } from './songForm';
  import LyricsField from './LyricsField.svelte';
  import OrderChips from './OrderChips.svelte';
  import SlidePreview from './SlidePreview.svelte';
  import VersionHistory from './VersionHistory.svelte';

  interface Props {
    api: ApiClient;
    me: Editor;
    /** null for a new song. */
    songId: string | null;
    /** A new song was saved: show it under its id. */
    oncreated: (id: string) => void;
    /** Out: there are unsaved changes (the page asks before leaving). */
    dirty?: boolean;
  }

  let { api, me, songId, oncreated, dirty = $bindable(false) }: Props = $props();

  let engine = $state<LyricsEngine | null>(null);
  let record = $state.raw<SongRecord | null>(null);
  let form = $state<SongForm>(emptyForm());
  let saved = $state.raw<SongForm>(emptyForm());
  let loading = $state(true);
  let busy = $state(false);
  let problem = $state<string | null>(null);
  let problemField = $state<string | null>(null);
  let notice = $state<string | null>(null);
  /** Someone else's version, after a refused save. */
  let conflict = $state.raw<SongRecord | null>(null);
  let linesPerSlide = $state(4);

  const changed = $derived(formChanged(form, saved));
  // Tell the page, so its own links can ask before leaving.
  $effect(() => {
    dirty = changed;
  });
  const labels = $derived(engine ? engine.labelLines(form.lyrics) : []);
  const parsed = $derived(engine ? engine.parse(form.lyrics) : null);
  const sections = $derived(parsed?.sections.map((s) => ({ name: s.name, label: s.label })) ?? []);
  const deck = $derived(engine ? engine.buildSlides(form.lyrics, form.order, linesPerSlide) : null);

  const STATUS: Record<SongRecord['status'], MessageKey> = {
    draft: 'songs.statusDraft',
    published: 'songs.statusPublished',
    changed: 'songs.statusChanged',
  };

  /** Where each server field is on this screen, to point at it. */
  const FIELD_INPUTS: Record<string, string> = {
    title: 'song-title',
    titleRoman: 'song-title-roman',
    lang: 'song-lang',
    songbooks: 'song-songbook',
    authors: 'song-authors',
    copyright: 'song-copyright',
    license: 'song-license',
    lyrics: 'song-lyrics',
  };

  // Follow the address: load the song it names. After the first save of a
  // new song the address gains its id, but that song is already on screen,
  // so nothing reloads and the "Saved" notice stays.
  $effect(() => {
    const wanted = songId;
    untrack(() => {
      if (wanted === (record?.song.id ?? null)) {
        loading = false;
        return;
      }
      clearMessages();
      if (wanted) {
        void load(wanted);
      } else {
        record = null;
        form = emptyForm();
        saved = emptyForm();
        loading = false;
      }
    });
  });

  onMount(() => {
    void loadLyrics().then((loaded) => (engine = loaded));
    // Closing the tab or reloading with unsaved changes: the browser asks.
    const beforeUnload = (event: BeforeUnloadEvent) => {
      if (changed) event.preventDefault();
    };
    window.addEventListener('beforeunload', beforeUnload);
    return () => window.removeEventListener('beforeunload', beforeUnload);
  });

  async function load(id: string) {
    loading = true;
    const result = await api.getSong(id);
    loading = false;
    if (result.ok) show(result.data);
    else problem = errorText(result);
  }

  /** Puts a record on screen as the saved state. */
  function show(next: SongRecord) {
    record = next;
    form = formFromSong(next.song);
    saved = formFromSong(next.song);
    conflict = null;
  }

  function clearMessages() {
    problem = null;
    problemField = null;
    notice = null;
  }

  async function fail(result: ApiFailure) {
    if (result.error === 'version_conflict' && result.current) {
      conflict = result.current;
      return;
    }
    problem = errorText(result);
    problemField = result.field;
    const input = result.field ? FIELD_INPUTS[result.field] : undefined;
    if (input) {
      await tick();
      document.getElementById(input)?.focus();
    }
  }

  async function save(baseVersion?: number) {
    clearMessages();
    busy = true;
    const result = record
      ? await api.saveSong(record.song.id, songFromForm(form, record.song), baseVersion ?? record.version)
      : await api.createSong(songFromForm(form, null));
    busy = false;
    if (!result.ok) return fail(result);
    const wasNew = record === null;
    show(result.data);
    notice = t('songEditor.saved', { n: localDigits(result.data.version) });
    if (wasNew) oncreated(result.data.song.id);
  }

  async function publish() {
    if (!record) return;
    clearMessages();
    busy = true;
    const result = await api.publishSong(record.song.id, record.version);
    busy = false;
    if (!result.ok) return fail(result);
    show(result.data);
    notice = t('songEditor.published');
  }

  function keepTheirs() {
    if (conflict) show(conflict);
    notice = t('songEditor.loadedTheirs');
  }

  function invalid(field: string) {
    return problemField === field;
  }
</script>

{#if loading}
  <p class="note" role="status">{t('editor.checking')}</p>
{:else}
  <div class="editor">
    <header class="top">
      <div class="heading">
        <h1>{form.title || t('songEditor.untitled')}</h1>
        {#if record}
          <span class="status status-{record.status}">{t(STATUS[record.status])}</span>
          <span class="meta">
            {t('history.version', { n: localDigits(record.version) })}
            · {record.updatedBy ?? t('history.imported')} · {shortDate(record.updatedAt)}
          </span>
        {:else}
          <span class="status">{t('songEditor.new')}</span>
        {/if}
        {#if changed}<span class="dirty" role="status">{t('songEditor.unsaved')}</span>{/if}
      </div>
      <div class="buttons">
        <button type="button" class="primary" disabled={busy || !changed} onclick={() => save()}>
          {t('songEditor.save')}
        </button>
        {#if record}
          <button
            type="button"
            disabled={busy || changed || record.status === 'published'}
            title={changed ? t('songEditor.saveFirst') : undefined}
            onclick={publish}
          >
            {t('songEditor.publish', { n: localDigits(record.version) })}
          </button>
        {/if}
      </div>
    </header>

    {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
    {#if notice}<p class="notice" role="status">{notice}</p>{/if}
    {#if record && !me.trusted && record.status !== 'published'}
      <p class="note">{t('songEditor.untrustedPublish')}</p>
    {/if}

    {#if conflict}
      <div class="conflict" role="alert">
        <p>
          {t('songEditor.conflict', {
            who: conflict.updatedBy ?? t('history.imported'),
            n: localDigits(conflict.version),
          })}
        </p>
        <div class="buttons">
          <button type="button" onclick={keepTheirs}>{t('songEditor.loadTheirs')}</button>
          <button type="button" class="primary" onclick={() => conflict && save(conflict.version)}>
            {t('songEditor.saveMine')}
          </button>
        </div>
      </div>
    {/if}

    <div class="columns">
      <div class="left">
        <!-- The lyrics come right after the title: they are what an editor works on.
             The song's details follow below them. -->
        <div class="fields">
          <label class="span2">
            <span>{t('songEditor.title')}</span>
            <input id="song-title" bind:value={form.title} aria-invalid={invalid('title')} required />
          </label>
          <label>
            <span>{t('songEditor.lang')}</span>
            <select id="song-lang" bind:value={form.lang}>
              <option value="ne">नेपाली</option>
              <option value="en">English</option>
            </select>
          </label>
          <label class="wide">
            <span>{t('songEditor.titleRoman')}</span>
            <input
              id="song-title-roman"
              bind:value={form.titleRoman}
              placeholder={t('songEditor.titleRomanAuto')}
              aria-invalid={invalid('titleRoman')}
            />
          </label>
        </div>

        <div class="lyrics">
          <label for="song-lyrics">{t('songEditor.lyrics')}</label>
          <p id="lyrics-hint" class="note">{t('songEditor.lyricsHint')}</p>
          <LyricsField
            id="song-lyrics"
            bind:value={form.lyrics}
            {labels}
            invalid={invalid('lyrics')}
            describedBy="lyrics-hint"
          />
        </div>

        <fieldset class="fields">
          <legend>{t('songEditor.details')}</legend>
          <label>
            <span>{t('songEditor.songbook')}</span>
            <input id="song-songbook" bind:value={form.songbook} aria-invalid={invalid('songbooks')} />
          </label>
          <label>
            <span>{t('songEditor.number')}</span>
            <input id="song-number" bind:value={form.number} inputmode="numeric" />
          </label>
          <label>
            <span>{t('songEditor.license')}</span>
            <select id="song-license" bind:value={form.license} aria-invalid={invalid('license')}>
              <option value="permission">{t('songEditor.licensePermission')}</option>
              <option value="public-domain">{t('songEditor.licensePublicDomain')}</option>
              <option value="unknown">{t('songEditor.licenseUnknown')}</option>
            </select>
          </label>
          <label class="wide">
            <span>{t('songEditor.authors')}</span>
            <input id="song-authors" bind:value={form.authors} aria-invalid={invalid('authors')} />
          </label>
          <label class="wide">
            <span>{t('songEditor.copyright')}</span>
            <input id="song-copyright" bind:value={form.copyright} aria-invalid={invalid('copyright')} />
          </label>
        </fieldset>
      </div>

      <div class="right">
        <OrderChips bind:order={form.order} {sections} />
        {#if invalid('order')}<p class="problem">{problem}</p>{/if}
        <SlidePreview slides={deck?.slides ?? []} bind:linesPerSlide />
        {#if record}
          <VersionHistory {api} songId={record.song.id} currentVersion={record.version} dirty={changed} onrestored={show} />
        {/if}
      </div>
    </div>
  </div>
{/if}

<style>
  .editor {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
    flex-wrap: wrap;
  }

  .heading {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    flex-wrap: wrap;
  }

  h1 {
    margin: 0;
    font-size: var(--text-title);
  }

  .meta {
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  .status {
    padding: 0 var(--space-3);
    border: 1px solid var(--line-strong);
    border-radius: 999px;
    font-size: var(--text-small);
  }

  .status-published {
    background: var(--accent);
    color: var(--on-accent);
    border-color: var(--accent);
  }

  .status-changed {
    border-color: var(--accent);
    color: var(--accent);
  }

  .dirty {
    color: var(--accent);
    font-size: var(--text-secondary);
    font-weight: 700;
  }

  .buttons {
    display: flex;
    gap: var(--space-3);
    flex-wrap: wrap;
  }

  button {
    height: var(--control-md);
    padding: 0 var(--space-6);
    background: var(--raised);
    color: var(--text);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    font-weight: 700;
    cursor: pointer;
  }

  button.primary {
    background: var(--accent);
    color: var(--on-accent);
    border-color: var(--accent);
  }

  button:disabled {
    opacity: 0.45;
    cursor: default;
  }

  .notice {
    margin: 0;
    color: var(--text-muted);
    font-weight: 600;
  }

  .conflict {
    padding: var(--space-4) var(--space-6);
    border: 2px solid var(--accent);
    border-radius: var(--radius-md);
    background: var(--raised);
  }

  .conflict p {
    margin-top: 0;
  }

  .columns {
    display: grid;
    grid-template-columns: minmax(0, 3fr) minmax(280px, 2fr);
    gap: var(--space-8);
    align-items: start;
  }

  .left,
  .right {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
    min-width: 0;
  }

  .fields {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--space-3) var(--space-4);
  }

  .fields label {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    font-size: var(--text-secondary);
    color: var(--text-muted);
  }

  .fields .wide {
    grid-column: span 3;
  }

  .fields .span2 {
    grid-column: span 2;
  }

  fieldset.fields {
    margin: 0;
    padding: var(--space-4);
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
  }

  legend {
    padding: 0 var(--space-2);
    font-size: var(--text-label);
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
    color: var(--text-muted);
  }

  .fields input,
  .fields select {
    height: var(--control-md);
    padding: 0 var(--space-3);
    background: var(--bg);
    color: var(--text);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
  }

  [aria-invalid='true'] {
    border-color: var(--danger) !important;
  }

  .lyrics {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    min-height: 380px;
  }

  .lyrics > label {
    font-size: var(--text-secondary);
    color: var(--text-muted);
  }

  .lyrics :global(.field) {
    flex: 1;
  }

  @media (max-width: 900px) {
    .columns {
      grid-template-columns: 1fr;
    }
  }
</style>
