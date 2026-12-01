<script lang="ts">
  // The song editor (docs/DESIGN.md section 4; task 1b-04): fields, lyrics
  // with highlighted section labels, live slide preview, song order chips,
  // Save draft, Publish, and version history.
  //
  // Work is never lost silently: saving names the version it was based on,
  // so if someone else saved meanwhile the server refuses and this screen
  // shows their version next to a choice. Leaving with unsaved changes asks
  // first (CLAUDE.md hard rule 6).
  //
  // With `device` set (task 1b-06) the same screen edits a song kept only in
  // this browser: saved to IndexedDB, no account, no publishing or history,
  // and it never reaches the server (hard rule 4).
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
  import PasteDialog from './PasteDialog.svelte';
  import type { Cleaned } from '../lib/lyrics';
  import type { SearchRow } from '../lib/songs/types';
  import { firstLyricLine, likelyDuplicates, longLines } from './warnings';
  import {
    countMatches,
    countVerses,
    deleteLines,
    duplicateLines,
    joinLines,
    makeSection,
    moveLines,
    replaceAll,
    selectedLines,
    splitLongLines,
    verseLabel,
    type Edited,
  } from './lineOps';
  import {
    deleteDeviceSong,
    deviceRows,
    getDeviceSong,
    listDeviceSongs,
    prepareDeviceSong,
    saveDeviceSong,
  } from '../lib/songs/device';
  import type { Song } from '../lib/songs/types';

  interface Props {
    /** null in device mode. */
    api: ApiClient | null;
    me: Editor | null;
    /** Edit a song on this device only (no server). */
    device?: boolean;
    /** null for a new song. */
    songId: string | null;
    /** A new song starts with this title (from the missing-song log). */
    initialTitle?: string;
    /** A new song was saved: show it under its id. */
    oncreated: (id: string) => void;
    /** Device mode: the song was deleted. */
    ondeleted?: () => void;
    /** Out: there are unsaved changes (the page asks before leaving). */
    dirty?: boolean;
  }

  let {
    api,
    me,
    device = false,
    songId,
    initialTitle = '',
    oncreated,
    ondeleted,
    dirty = $bindable(false),
  }: Props = $props();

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

  // --- Editor tools (task 1b-05) ---
  // Reactive, because the dialog only exists once the lyrics engine has loaded.
  let pasteDialog = $state<ReturnType<typeof PasteDialog>>();
  let romanTyping = $state(false);
  /** Lyrics and order before the last tool changed them, for Undo. */
  let undo = $state.raw<{ lyrics: string; order: string[] } | null>(null);
  /** Where Preeti text was just pasted, while the convert offer is shown. */
  let preetiPaste = $state.raw<{ start: number; end: number } | null>(null);
  /** The published library's search rows, to spot likely duplicates. */
  let libraryRows = $state.raw<SearchRow[]>([]);

  const changed = $derived(formChanged(form, saved));
  // Tell the page, so its own links can ask before leaving.
  $effect(() => {
    dirty = changed;
  });
  const labels = $derived(engine ? engine.labelLines(form.lyrics) : []);
  const parsed = $derived(engine ? engine.parse(form.lyrics) : null);
  const sections = $derived(parsed?.sections.map((s) => ({ name: s.name, label: s.label })) ?? []);
  const deck = $derived(engine ? engine.buildSlides(form.lyrics, form.order, linesPerSlide) : null);
  const tooLong = $derived(longLines(form.lyrics, labels));
  const duplicates = $derived(
    likelyDuplicates(
      {
        id: record?.song.id ?? null,
        title: form.title,
        titleRoman: form.titleRoman,
        firstLine: firstLyricLine(form.lyrics, labels),
      },
      libraryRows,
    ),
  );

  /**
   * What duplicates are checked against: every song on the server, drafts
   * included (titles), and the published library file (first lines too).
   * Advice only: whatever cannot be read simply gives no warnings.
   */
  async function loadDuplicateSources() {
    const [library, server, mine] = await Promise.all([
      fetch(`${import.meta.env.BASE_URL}songs/index.json`)
        .then((r) => (r.ok ? (r.json() as Promise<SearchRow[]>) : []))
        .catch(() => [] as SearchRow[]),
      api ? api.listSongs() : null,
      device ? listDeviceSongs().catch(() => [] as Song[]) : [],
    ]);
    const rows = new Map<string, SearchRow>();
    for (const row of deviceRows(mine, null)) rows.set(row.id, row);
    if (server?.ok) {
      for (const s of server.data) {
        rows.set(s.id, { id: s.id, t: s.title, tr: '', f: '', fr: '', n: s.number ? [s.number] : [], l: '' });
      }
    }
    // The library row has the first line; the server's title is newer when they differ.
    for (const row of Array.isArray(library) ? library : []) {
      const fromServer = rows.get(row.id);
      rows.set(row.id, fromServer ? { ...row, t: fromServer.t, n: fromServer.n } : row);
    }
    libraryRows = [...rows.values()];
  }

  /** A tool is about to change the lyrics: keep what was there for Undo. */
  function rememberForUndo() {
    undo = { lyrics: form.lyrics, order: [...form.order] };
  }

  function undoTool() {
    if (!undo) return;
    form.lyrics = undo.lyrics;
    form.order = undo.order;
    undo = null;
    preetiPaste = null;
  }

  function usePasted(cleaned: Cleaned) {
    rememberForUndo();
    form.lyrics = cleaned.text;
    form.order = cleaned.order;
    notice = cleaned.chorusFound ? t('tools.usedWithChorus') : t('tools.used');
  }

  /** Converts the selected text, or all of it when nothing is selected. */
  function convertPreeti() {
    if (!engine) return;
    const area = document.getElementById('song-lyrics') as HTMLTextAreaElement | null;
    const start = area?.selectionStart ?? 0;
    const end = area?.selectionEnd ?? 0;
    rememberForUndo();
    if (start !== end) {
      form.lyrics = form.lyrics.slice(0, start) + engine.preetiToUnicode(form.lyrics.slice(start, end)) + form.lyrics.slice(end);
    } else {
      form.lyrics = engine.preetiToUnicode(form.lyrics);
    }
    notice = t('tools.converted');
  }

  function convertPasted() {
    if (!engine || !preetiPaste) return;
    const { start, end } = preetiPaste;
    rememberForUndo();
    form.lyrics = form.lyrics.slice(0, start) + engine.preetiToUnicode(form.lyrics.slice(start, end)) + form.lyrics.slice(end);
    preetiPaste = null;
    notice = t('tools.converted');
  }

  const STATUS: Record<SongRecord['status'], MessageKey> = {
    draft: 'songs.statusDraft',
    published: 'songs.statusPublished',
    changed: 'songs.statusChanged',
  };

  // --- Selected lines and find and replace (task 1d-06) ---
  let lyricsField = $state<ReturnType<typeof LyricsField>>();
  let selection = $state({ start: 0, end: 0 });
  /** The lines a real selection covers; null for a plain caret. */
  const lineRange = $derived(
    selection.start !== selection.end ? selectedLines(form.lyrics, selection.start, selection.end) : null,
  );
  let findOpen = $state(false);
  let findText = $state('');
  let replaceText = $state('');
  const findCount = $derived(countMatches(form.lyrics, findText));

  /** Applies a line action: the old text goes to Undo, the result is selected. */
  function applyLines(edit: Edited, message: string | null = null) {
    rememberForUndo();
    form.lyrics = edit.text;
    notice = message;
    void lyricsField?.selectRange(edit.selStart, edit.selEnd);
  }

  function sectionFromSelection() {
    if (!lineRange) return;
    applyLines(makeSection(form.lyrics, lineRange, verseLabel(form.lang, countVerses(form.lyrics) + 1)));
  }

  function deleteSelected() {
    if (!lineRange) return;
    const n = lineRange.last - lineRange.first + 1;
    applyLines(deleteLines(form.lyrics, lineRange), t('lines.deleted', { n: localDigits(n) }));
  }

  async function toggleFind() {
    findOpen = !findOpen;
    if (!findOpen) return;
    // Start from the selected text, if any is selected on one line.
    const picked = form.lyrics.slice(selection.start, selection.end);
    if (picked && !picked.includes('\n')) findText = picked;
    await tick();
    document.getElementById('find-text')?.focus();
  }

  function replaceEverywhere(event: SubmitEvent) {
    event.preventDefault();
    const done = replaceAll(form.lyrics, findText, replaceText);
    if (done.count === 0) return;
    rememberForUndo();
    form.lyrics = done.text;
    notice = t('find.replaced', { n: localDigits(done.count) });
  }

  // --- Layout (task 1d-05) ---
  /** Details (songbook, license, authors, copyright) sit folded under the lyrics. */
  let detailsOpen = $state(false);
  const DETAIL_INPUTS = new Set(['song-songbook', 'song-number', 'song-license', 'song-authors', 'song-copyright']);
  /** Lines too long for a slide, marked in the lyrics box itself. */
  const warnLines = $derived(new Set(tooLong.map((long) => long.line)));
  const LICENSE_NAMES: Record<string, MessageKey> = {
    permission: 'songEditor.licensePermission',
    'public-domain': 'songEditor.licensePublicDomain',
    unknown: 'songEditor.licenseUnknown',
  };
  /** One line saying what Details holds, shown while it is folded. */
  const detailsSummary = $derived(
    [
      LICENSE_NAMES[form.license] ? t(LICENSE_NAMES[form.license]!) : '',
      [form.songbook.trim(), form.number.trim() ? localDigits(form.number.trim()) : ''].filter(Boolean).join(' '),
      form.authors.trim(),
    ]
      .filter(Boolean)
      .join(' · '),
  );

  /** Points at a field: opens Details first if the field is inside it. */
  async function focusField(id: string) {
    if (DETAIL_INPUTS.has(id)) detailsOpen = true;
    await tick();
    document.getElementById(id)?.focus();
  }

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
        // A new song from the missing-song log starts with its title.
        if (wanted === null && initialTitle && form.title === '') form.title = initialTitle;
        loading = false;
        return;
      }
      clearMessages();
      if (wanted) {
        void load(wanted);
      } else {
        record = null;
        form = { ...emptyForm(), title: initialTitle };
        saved = emptyForm();
        loading = false;
      }
    });
  });

  onMount(() => {
    void loadLyrics().then((loaded) => (engine = loaded));
    void loadDuplicateSources();
    // Closing the tab or reloading with unsaved changes: the browser asks.
    const beforeUnload = (event: BeforeUnloadEvent) => {
      if (changed) event.preventDefault();
    };
    window.addEventListener('beforeunload', beforeUnload);
    return () => window.removeEventListener('beforeunload', beforeUnload);
  });

  async function load(id: string) {
    loading = true;
    if (!api) {
      const song = await getDeviceSong(id).catch(() => undefined);
      loading = false;
      if (song) show(deviceRecord(song));
      else problem = t('error.not_found');
      return;
    }
    const result = await api.getSong(id);
    loading = false;
    if (result.ok) show(result.data);
    else problem = errorText(result);
  }

  /** A device song in the shape the screen shows (never published, no editor). */
  function deviceRecord(song: Song): SongRecord {
    return {
      song,
      version: song.version,
      publishedVersion: null,
      status: 'draft',
      updatedBy: null,
      updatedAt: song.updatedAt,
      review: null,
    };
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
    if (input) await focusField(input);
  }

  async function saveOnDevice() {
    clearMessages();
    if (!engine) return;
    const input = songFromForm(form, record?.song ?? null);
    const base: Song = { ...(record?.song ?? { id: '', version: 0, updatedAt: '' }), ...input } as Song;
    const checked = prepareDeviceSong(base, engine.looksLikePreeti);
    if ('problem' in checked) {
      problem = t(`device.${checked.problem}`);
      problemField = checked.field;
      await focusField(FIELD_INPUTS[checked.field] ?? '');
      return;
    }
    busy = true;
    try {
      const wasNew = record === null;
      const song = checked.song;
      const stored = await saveDeviceSong(song, undefined, song.titleRoman ?? engine.romanize(song.title));
      show(deviceRecord(stored));
      notice = t('device.saved');
      if (wasNew) oncreated(stored.id);
    } catch (error) {
      console.error(error);
      problem = t('device.storageProblem');
    } finally {
      busy = false;
    }
  }

  /** Asks first (hard rule 6); a device song has no other copy. */
  async function deleteOnDevice() {
    if (!record) return;
    if (!window.confirm(t('device.deleteConfirm', { title: record.song.title }))) return;
    await deleteDeviceSong(record.song.id);
    dirty = false;
    ondeleted?.();
  }

  async function save(baseVersion?: number) {
    if (!api) return saveOnDevice();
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

  /** An open request for exactly this saved version: nothing more to send. */
  const waiting = $derived(record?.review?.state === 'pending' && record.review.version === record.version);

  async function submitForApproval() {
    if (!record || !api) return;
    clearMessages();
    busy = true;
    const result = await api.submitSong(record.song.id, record.version);
    busy = false;
    if (!result.ok) return fail(result);
    show(result.data);
    notice = t('songEditor.submitted');
  }

  async function publish() {
    if (!record || !api) return;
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
        {#if device}
          <span class="status">{t('device.status')}</span>
        {:else if record}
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
          {device ? t('device.save') : t('songEditor.save')}
        </button>
        {#if device && record}
          <button type="button" class="danger" disabled={busy} onclick={deleteOnDevice}>{t('device.delete')}</button>
        {:else if record && me && !me.trusted}
          <!-- New editors ask an admin to publish (task 1b-10). -->
          <button
            type="button"
            disabled={busy || changed || record.status === 'published' || waiting}
            title={changed ? t('songEditor.saveFirst') : undefined}
            onclick={submitForApproval}
          >
            {t('songEditor.submit', { n: localDigits(record.version) })}
          </button>
        {:else if record}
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
    {#if record?.review && !device}
      {@const review = record.review}
      {#if review.state === 'pending'}
        <p class="review" role="status">{t('review.pending', { n: localDigits(review.version) })}</p>
      {:else if review.state === 'rejected'}
        <div class="review rejected" role="status">
          <p>{t('review.rejected', { n: localDigits(review.version) })}</p>
          {#if review.note}<p>{t('review.rejectedNote', { note: review.note })}</p>{/if}
        </div>
      {:else if review.state === 'approved' && review.version === record.publishedVersion}
        <p class="note">{t('review.approved', { n: localDigits(review.version) })}</p>
      {/if}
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
             The song's details follow below them, folded. -->
        <div class="title-row">
          <label class="grow">
            <span>{t('songEditor.title')}</span>
            <input id="song-title" bind:value={form.title} aria-invalid={invalid('title')} required />
          </label>
          <label class="grow">
            <span>{t('songEditor.titleRoman')}</span>
            <input
              id="song-title-roman"
              bind:value={form.titleRoman}
              placeholder={t('songEditor.titleRomanAuto')}
              aria-invalid={invalid('titleRoman')}
            />
          </label>
          <label class="lang">
            <span>{t('songEditor.lang')}</span>
            <select id="song-lang" bind:value={form.lang}>
              <option value="ne">नेपाली</option>
              <option value="en">English</option>
            </select>
          </label>
        </div>

        <div class="lyrics">
          <div class="lyrics-head">
            <label for="song-lyrics">{t('songEditor.lyrics')}</label>
            {#if engine}
              <div class="tools" role="group" aria-label={t('tools.label')}>
                <button type="button" class="tool" onclick={() => pasteDialog?.open()}>{t('tools.paste')}</button>
                <button type="button" class="tool" onclick={convertPreeti}>{t('tools.convertPreeti')}</button>
                <button
                  type="button"
                  class="tool"
                  aria-pressed={romanTyping}
                  title={t('tools.romanHint')}
                  onclick={() => (romanTyping = !romanTyping)}>{t('tools.romanTyping')}</button
                >
                <button type="button" class="tool" aria-pressed={findOpen} onclick={toggleFind}>{t('find.open')}</button>
                {#if undo}
                  <button type="button" class="tool undo" onclick={undoTool}>{t('common.undo')}</button>
                {/if}
              </div>
            {/if}
          </div>
          <p id="lyrics-hint" class="note">
            {romanTyping ? t('tools.romanHint') : t('songEditor.lyricsHint')}
          </p>
          {#if preetiPaste}
            <div class="suggest" role="status">
              <span>{t('tools.preetiPasted')}</span>
              <button type="button" class="tool" onclick={convertPasted}>{t('tools.convertIt')}</button>
              <button type="button" class="tool" onclick={() => (preetiPaste = null)}>{t('tools.keepAsIs')}</button>
            </div>
          {/if}
          {#if findOpen}
            <!-- Find and replace (task 1d-06): exact text, all at once, undoable. -->
            <form class="find" onsubmit={replaceEverywhere}>
              <label>
                <span>{t('find.find')}</span>
                <input id="find-text" bind:value={findText} autocomplete="off" />
              </label>
              <label>
                <span>{t('find.replace')}</span>
                <input bind:value={replaceText} autocomplete="off" />
              </label>
              <span class="find-count" role="status">{findText ? t('find.count', { n: localDigits(findCount) }) : ''}</span>
              <button type="submit" class="tool" disabled={findCount === 0}>{t('find.replaceAll')}</button>
              <button type="button" class="tool" onclick={() => (findOpen = false)}>{t('common.close')}</button>
            </form>
          {/if}
          {#if lineRange && engine}
            <!-- Actions on the selected lines (task 1d-06). Each can be undone. -->
            <div class="line-bar" role="toolbar" aria-label={t('lines.label')}>
              <span class="line-count">{t('lines.selected', { n: localDigits(lineRange.last - lineRange.first + 1) })}</span>
              <button type="button" class="tool" onclick={sectionFromSelection}>{t('lines.makeSection')}</button>
              <button type="button" class="tool" onclick={() => applyLines(splitLongLines(form.lyrics, lineRange!))}
                >{t('lines.split')}</button
              >
              <button type="button" class="tool" onclick={() => applyLines(joinLines(form.lyrics, lineRange!))}
                >{t('lines.join')}</button
              >
              <button type="button" class="tool" onclick={convertPreeti}>{t('tools.convertPreeti')}</button>
              <button type="button" class="tool" onclick={() => applyLines(duplicateLines(form.lyrics, lineRange!))}
                >{t('lines.duplicate')}</button
              >
              <button
                type="button"
                class="tool"
                aria-label={t('lines.moveUp')}
                title={t('lines.moveUp')}
                onclick={() => applyLines(moveLines(form.lyrics, lineRange!, -1))}>↑</button
              >
              <button
                type="button"
                class="tool"
                aria-label={t('lines.moveDown')}
                title={t('lines.moveDown')}
                onclick={() => applyLines(moveLines(form.lyrics, lineRange!, 1))}>↓</button
              >
              <button type="button" class="tool danger" onclick={deleteSelected}>{t('lines.delete')}</button>
            </div>
          {/if}
          <div class="lyrics-box">
            <LyricsField
              bind:this={lyricsField}
              onselection={(start, end) => (selection = { start, end })}
              id="song-lyrics"
              bind:value={form.lyrics}
              {labels}
              {warnLines}
              invalid={invalid('lyrics')}
              describedBy="lyrics-hint"
              romanTyping={romanTyping && engine ? engine.romanToDevanagari : null}
              isPreeti={engine?.looksLikePreeti}
              onpreetipaste={(start, end) => (preetiPaste = { start, end })}
            />
            {#if form.lyrics === '' && engine}
              <!-- A new song: the first step is the lyrics. Clicks outside the
                   button reach the box underneath, so typing works too. -->
              <div class="empty">
                <p class="empty-title">{t('songEditor.emptyTitle')}</p>
                <button type="button" class="primary" onclick={() => pasteDialog?.open()}>{t('tools.paste')}</button>
                <p class="empty-hint">{t('songEditor.emptyHint')}</p>
              </div>
            {/if}
          </div>
        </div>

        {#if tooLong.length > 0 || duplicates.length > 0}
          <ul class="warnings" aria-label={t('tools.warnings')}>
            {#each duplicates as dup (dup.id)}
              <li>
                {dup.by === 'title' ? t('tools.duplicateTitle') : t('tools.duplicateFirstLine')}
                {#if device && !dup.id.startsWith('d_')}
                  <span>{dup.number ? `${localDigits(dup.number)} · ` : ''}{dup.title}</span>
                {:else}
                  <a href={device ? `#device/${dup.id}` : `#song/${dup.id}`}
                    >{dup.number ? `${localDigits(dup.number)} · ` : ''}{dup.title}</a
                  >
                {/if}
              </li>
            {/each}
            {#each tooLong as long (long.line)}
              <li>{t('tools.longLine', { line: localDigits(long.line), n: localDigits(long.length) })}</li>
            {/each}
          </ul>
        {/if}

        <details class="details" bind:open={detailsOpen}>
          <summary>
            <span class="details-name">{t('songEditor.details')}</span>
            {#if !detailsOpen}<span class="details-summary">{detailsSummary}</span>{/if}
          </summary>
        <div class="fields">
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
        </div>
        </details>
      </div>

      <div class="right">
        <SlidePreview slides={deck?.slides ?? []} bind:linesPerSlide />
        <OrderChips bind:order={form.order} {sections} />
        {#if invalid('order')}<p class="problem">{problem}</p>{/if}
        {#if record && api}
          <VersionHistory {api} songId={record.song.id} currentVersion={record.version} dirty={changed} onrestored={show} />
        {/if}
      </div>
    </div>
  </div>
{/if}

{#if engine}
  <PasteDialog bind:this={pasteDialog} {engine} lang={form.lang} replacing={form.lyrics.trim() !== ''} onuse={usePasted} />
{/if}

<style>
  .editor {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  /* Save and the unsaved state stay in view while scrolling (task 1d-05). */
  .top {
    position: sticky;
    top: 0;
    z-index: 10;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
    flex-wrap: wrap;
    margin: 0 calc(-1 * var(--space-6));
    padding: var(--space-3) var(--space-6);
    background: var(--bg);
    border-bottom: 1px solid var(--line);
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

  .review {
    margin: 0;
    padding: var(--space-3) var(--space-4);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
  }

  .review.rejected {
    border-color: var(--danger);
  }

  .review p {
    margin: 0;
  }

  button.danger {
    color: var(--danger);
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
    grid-template-columns: minmax(0, 3fr) minmax(300px, 2fr);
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

  /* Slides and order: a side panel that stays in view beside long lyrics. */
  .right {
    position: sticky;
    top: 72px;
    max-height: calc(100vh - 88px);
    overflow-y: auto;
    padding: var(--space-6);
    background: var(--side);
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
  }

  /* Title, romanized title, and language in one row. */
  .title-row {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3) var(--space-4);
  }

  .title-row label {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    font-size: var(--text-secondary);
    color: var(--text-muted);
  }

  .title-row .grow {
    flex: 2 1 200px;
  }

  .title-row .lang {
    flex: 1 1 120px;
  }

  .title-row input,
  .title-row select {
    height: var(--control-md);
    padding: 0 var(--space-3);
    background: var(--bg);
    color: var(--text);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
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

  /* Details, folded: one row that says what is inside. */
  .details {
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
    background: var(--panel);
  }

  .details summary {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    min-height: 44px;
    padding: 0 var(--space-4);
    cursor: pointer;
  }

  .details-name {
    font-weight: 700;
  }

  .details-summary {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  .details .fields {
    padding: 0 var(--space-4) var(--space-4);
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

  /* The lyrics box fills the window height below the title row. */
  .lyrics {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    height: max(380px, calc(100vh - 290px));
  }

  .lyrics-box {
    position: relative;
    flex: 1;
    min-height: 0;
  }

  .lyrics-box :global(.field) {
    height: 100%;
    min-height: 0;
  }

  /* The empty state sits over the empty box; only its button takes clicks. */
  .empty {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-4);
    padding: var(--space-8);
    text-align: center;
    pointer-events: none;
  }

  .empty button {
    pointer-events: auto;
  }

  .empty-title {
    margin: 0;
    font-size: var(--text-title);
    font-weight: 700;
  }

  .empty-hint {
    margin: 0;
    max-width: 420px;
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  .lyrics-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
    flex-wrap: wrap;
  }

  .lyrics-head label {
    font-size: var(--text-secondary);
    color: var(--text-muted);
  }

  .tools {
    display: flex;
    gap: var(--space-2);
    flex-wrap: wrap;
  }

  button.tool {
    height: var(--control-sm);
    padding: 0 var(--space-3);
    font-size: var(--text-secondary);
    font-weight: 600;
  }

  button.tool[aria-pressed='true'] {
    border-color: var(--accent);
    color: var(--accent);
  }

  button.undo {
    border-color: var(--accent);
  }

  /* Selected lines: a bar of actions right above the box. */
  .line-bar {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    flex-wrap: wrap;
    padding: var(--space-2) var(--space-3);
    background: var(--raised);
    border: 1px solid var(--accent);
    border-radius: var(--radius-md);
  }

  .line-count {
    margin-right: var(--space-3);
    font-size: var(--text-secondary);
    font-weight: 700;
  }

  button.tool.danger {
    color: var(--danger);
  }

  .find {
    display: flex;
    align-items: flex-end;
    gap: var(--space-3);
    flex-wrap: wrap;
    padding: var(--space-3);
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
  }

  .find label {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    flex: 1 1 160px;
    font-size: var(--text-secondary);
    color: var(--text-muted);
  }

  .find input {
    height: var(--control-sm);
    padding: 0 var(--space-3);
    background: var(--bg);
    color: var(--text);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
  }

  .find-count {
    min-width: 5em;
    padding-bottom: var(--space-2);
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  .suggest {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    flex-wrap: wrap;
    padding: var(--space-3) var(--space-4);
    background: var(--raised);
    border-left: 4px solid var(--accent);
    border-radius: var(--radius-sm);
    font-size: var(--text-secondary);
  }

  .warnings {
    margin: 0;
    padding: var(--space-3) var(--space-4) var(--space-3) var(--space-8);
    background: var(--raised);
    border-left: 4px solid var(--accent);
    border-radius: var(--radius-sm);
    font-size: var(--text-secondary);
  }

  .warnings a {
    color: var(--accent);
    font-weight: 700;
  }

  @media (max-width: 900px) {
    .columns {
      grid-template-columns: 1fr;
    }

    .right {
      position: static;
      max-height: none;
    }
  }
</style>
