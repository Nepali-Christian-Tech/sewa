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
  import LookControls from '../lib/settings/LookControls.svelte';
  import { isTuneUrl } from '../lib/songs/tune';
  import { COMMON_KEYS, isSongKey } from '../lib/songs/key';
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
    /** The back link in the top bar: where it goes, and what it does. */
    backLabel: string;
    onback: (event: MouseEvent) => void;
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
    backLabel,
    onback,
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
  /** Chords are not shown on slides (task 2c-01): warnings and duplicates look past them. */
  const stripChords = (text: string) => (engine ? engine.stripChords(text) : text);
  const tooLong = $derived(longLines(form.lyrics, labels, undefined, stripChords));
  const duplicates = $derived(
    likelyDuplicates(
      {
        id: record?.song.id ?? null,
        title: form.title,
        titleRoman: form.titleRoman,
        firstLine: firstLyricLine(form.lyrics, labels, stripChords),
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
  /** A new song: "Type them instead" hides the paste prompt. */
  let typing = $state(false);
  const showPrompt = $derived(form.lyrics === '' && !typing && engine !== null);
  const sectionCount = $derived(parsed?.sections.length ?? 0);
  const lineCount = $derived(form.lyrics === '' ? 0 : form.lyrics.split('\n').length);
  /** The box's footer: where the long lines are. */
  const warnText = $derived(
    tooLong.length === 0
      ? ''
      : tooLong.length === 1
        ? t('songEditor.warnOne', { line: localDigits(tooLong[0]!.line) })
        : t('songEditor.warnMany', {
            n: localDigits(tooLong.length),
            lines: tooLong.map((l) => localDigits(l.line)).join(', '),
          }),
  );

  async function typeInstead() {
    typing = true;
    await tick();
    document.getElementById('song-lyrics')?.focus();
  }
  /** Details (songbook, license, authors, copyright, tags) sit folded under the lyrics. */
  let detailsOpen = $state(false);
  const DETAIL_INPUTS = new Set([
    'song-songbook',
    'song-number',
    'song-license',
    'song-authors',
    'song-copyright',
    'song-tags',
    'song-tune',
    'song-key',
  ]);
  /** The tune link as typed, when it is one that can be opened (task 2b-02). */
  const tuneLink = $derived(isTuneUrl(form.tuneUrl) ? form.tuneUrl.trim() : null);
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
      form.tags.trim(),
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
    tags: 'song-tags',
    tuneUrl: 'song-tune',
    key: 'song-key',
    lyrics: 'song-lyrics',
  };

  /**
   * A tune link the server would refuse, caught before sending, with a
   * message that says what is wrong (the server's says only which field).
   */
  async function badTuneLink(): Promise<boolean> {
    if (form.key.trim() !== '' && !isSongKey(form.key)) {
      problem = t('device.badKey');
      problemField = 'key';
      await focusField('song-key');
      return true;
    }
    if (form.tuneUrl.trim() === '' || isTuneUrl(form.tuneUrl)) return false;
    problem = t('device.badTuneUrl');
    problemField = 'tuneUrl';
    await focusField('song-tune');
    return true;
  }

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
    if (await badTuneLink()) return;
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
  <p class="note loading" role="status">{t('editor.checking')}</p>
{:else}
  <div class="editor">
    <!-- Top bar (design: "Song editor" board): back, title and state, language, actions, Save. -->
    <header class="top">
      <a class="back" href={device ? '#device' : 'editor.html'} onclick={onback}>
        <svg aria-hidden="true" width="16" height="16" viewBox="0 0 16 16"><path d="M10 3 5 8l5 5" /></svg>
        {backLabel}
      </a>
      <span class="divider" aria-hidden="true"></span>
      <h1>{form.title || t('songEditor.untitled')}</h1>
      {#if device}
        <span class="pill">{t('device.status')}</span>
      {:else if record}
        <span class="pill status-{record.status}">{t(STATUS[record.status])}</span>
      {:else}
        <span class="pill">{t('songEditor.new')}</span>
      {/if}
      {#if changed}
        <span class="dirty" role="status"><span class="dot" aria-hidden="true"></span>{t('songEditor.unsaved')}</span>
      {/if}
      <div class="top-actions">
        <LookControls />
        <span class="divider" aria-hidden="true"></span>
        {#if device && record}
          <button type="button" class="secondary danger" disabled={busy} onclick={deleteOnDevice}>{t('device.delete')}</button>
        {:else if record && me && !me.trusted}
          <!-- New editors ask an admin to publish (task 1b-10). -->
          <button
            type="button"
            class="secondary"
            disabled={busy || changed || record.status === 'published' || waiting}
            title={changed ? t('songEditor.saveFirst') : undefined}
            onclick={submitForApproval}
          >
            {t('songEditor.submit', { n: localDigits(record.version) })}
          </button>
        {:else if record}
          <button
            type="button"
            class="secondary"
            disabled={busy || changed || record.status === 'published'}
            title={changed ? t('songEditor.saveFirst') : undefined}
            onclick={publish}
          >
            {t('songEditor.publish', { n: localDigits(record.version) })}
          </button>
        {/if}
        <button type="button" class="primary save" disabled={busy || !changed} onclick={() => save()}>
          {device ? t('device.save') : t('songEditor.save')}
        </button>
      </div>
    </header>

    <div class="body">
      <main class="main">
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
              <button type="button" class="secondary" onclick={keepTheirs}>{t('songEditor.loadTheirs')}</button>
              <button type="button" class="primary" onclick={() => conflict && save(conflict.version)}>
                {t('songEditor.saveMine')}
              </button>
            </div>
          </div>
        {/if}

        <div class="title-row">
          <label class="grow">
            {t('songEditor.title')}
            <input
              id="song-title"
              bind:value={form.title}
              placeholder={t('songEditor.titlePlaceholder')}
              aria-invalid={invalid('title')}
              required
            />
          </label>
          <label class="grow">
            {t('songEditor.titleRoman')}
            <input
              id="song-title-roman"
              bind:value={form.titleRoman}
              placeholder={t('songEditor.titleRomanAuto')}
              aria-invalid={invalid('titleRoman')}
            />
          </label>
          <label class="lang">
            {t('songEditor.lang')}
            <select id="song-lang" bind:value={form.lang}>
              <option value="ne">नेपाली</option>
              <option value="en">English</option>
            </select>
          </label>
        </div>

        <div class="lyrics-head">
          <label class="lyrics-label" for="song-lyrics">{t('songEditor.lyrics')}</label>
          <span id="lyrics-hint" class="hint">{romanTyping ? t('tools.romanHint') : t('songEditor.lyricsHintShort')}</span>
          {#if engine}
            <div class="tools" role="group" aria-label={t('tools.label')}>
              {#if !showPrompt}
                <button type="button" class="tool" onclick={() => pasteDialog?.open()}>{t('tools.paste')}</button>
                <button type="button" class="tool" aria-pressed={findOpen} onclick={toggleFind}>{t('find.open')}</button>
              {/if}
              <button type="button" class="tool" onclick={convertPreeti}>{t('tools.convertPreeti')}</button>
              <button
                type="button"
                class="tool"
                aria-pressed={romanTyping}
                title={t('tools.romanHint')}
                onclick={() => (romanTyping = !romanTyping)}>{t('tools.romanTyping')}</button
              >
              {#if undo}
                <button type="button" class="tool undo" onclick={undoTool}>{t('common.undo')}</button>
              {/if}
            </div>
          {/if}
        </div>
        {#if preetiPaste}
          <div class="suggest" role="status">
            <span>{t('tools.preetiPasted')}</span>
            <button type="button" class="tool" onclick={convertPasted}>{t('tools.convertIt')}</button>
            <button type="button" class="tool" onclick={() => (preetiPaste = null)}>{t('tools.keepAsIs')}</button>
          </div>
        {/if}

        {#if showPrompt}
          <!-- A new song (design: "New song, before any lyrics" board). -->
          <div class="prompt">
            <svg aria-hidden="true" width="40" height="40" viewBox="0 0 24 24">
              <rect x="5" y="4" width="14" height="17" rx="2" /><path d="M9 4V3h6v1M9 10h6M9 14h6M9 18h3" />
            </svg>
            <div class="prompt-text">
              <h2>{t('songEditor.emptyTitle')}</h2>
              <p>{t('songEditor.emptyIntro')}</p>
            </div>
            <div class="prompt-buttons">
              <button type="button" class="primary big" onclick={() => pasteDialog?.open()}>{t('tools.paste')}</button>
              <button type="button" class="secondary big" onclick={typeInstead}>{t('songEditor.typeInstead')}</button>
            </div>
            <p class="prompt-hint">{t('songEditor.emptyHint')}</p>
          </div>
        {:else}
          <div class="lyrics-box" class:invalid={invalid('lyrics')}>
            {#if findOpen}
              <!-- Find and replace (task 1d-06): exact text, all at once, undoable. -->
              <form class="find" onsubmit={replaceEverywhere}>
                <label>
                  {t('find.find')}
                  <input id="find-text" bind:value={findText} autocomplete="off" />
                </label>
                <label>
                  {t('find.replace')}
                  <input bind:value={replaceText} autocomplete="off" />
                </label>
                <span class="find-count" role="status">{findText ? t('find.count', { n: localDigits(findCount) }) : ''}</span>
                <button type="submit" class="tool" disabled={findCount === 0}>{t('find.replaceAll')}</button>
                <button type="button" class="tool" onclick={() => (findOpen = false)}>{t('common.close')}</button>
              </form>
            {/if}
            {#if lineRange && engine}
              <!-- Actions on the selected lines (task 1d-06; design: "lines selected" board). -->
              <div class="line-bar" role="toolbar" aria-label={t('lines.label')}>
                <span class="line-count">{t('lines.selected', { n: localDigits(lineRange.last - lineRange.first + 1) })}</span>
                <button type="button" class="tool strong" onclick={sectionFromSelection}>{t('lines.makeSection')}</button>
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
                <span class="bar-divider" aria-hidden="true"></span>
                <button
                  type="button"
                  class="tool icon"
                  aria-label={t('lines.moveUp')}
                  title={t('lines.moveUp')}
                  onclick={() => applyLines(moveLines(form.lyrics, lineRange!, -1))}
                  ><svg aria-hidden="true" width="14" height="14" viewBox="0 0 16 16"><path d="M8 13V3M3.5 7.5 8 3l4.5 4.5" /></svg
                  ></button
                >
                <button
                  type="button"
                  class="tool icon"
                  aria-label={t('lines.moveDown')}
                  title={t('lines.moveDown')}
                  onclick={() => applyLines(moveLines(form.lyrics, lineRange!, 1))}
                  ><svg aria-hidden="true" width="14" height="14" viewBox="0 0 16 16"><path d="M8 3v10M3.5 8.5 8 13l4.5-4.5" /></svg
                  ></button
                >
                <button type="button" class="tool push-right" onclick={deleteSelected}>{t('lines.delete')}</button>
              </div>
            {/if}
            <div class="field-wrap">
              <LyricsField
                bind:this={lyricsField}
                onselection={(start, end) => (selection = { start, end })}
                id="song-lyrics"
                bind:value={form.lyrics}
                {labels}
                {warnLines}
                invalid={invalid('lyrics')}
                describedBy="lyrics-hint lyrics-status"
                romanTyping={romanTyping && engine ? engine.romanToDevanagari : null}
                isPreeti={engine?.looksLikePreeti}
                onpreetipaste={(start, end) => (preetiPaste = { start, end })}
              />
            </div>
            <div class="box-foot" id="lyrics-status">
              <span>{lineCount === 1 ? t('songEditor.lineOne') : t('songEditor.lineCount', { n: localDigits(lineCount) })}</span>
              <span
                >{sectionCount === 1
                  ? t('songEditor.sectionOne')
                  : t('songEditor.sectionCount', { n: localDigits(sectionCount) })}</span
              >
              {#if warnText}<span class="warn">{warnText}</span>{/if}
              <span class="foot-end">
                {#if device}
                  {t('device.onlyHere')}
                {:else if record}
                  {t('history.version', { n: localDigits(record.version) })}
                  · {record.updatedBy ?? t('history.imported')} · {shortDate(record.updatedAt)}
                {/if}
              </span>
            </div>
          </div>
        {/if}

        {#if duplicates.length > 0}
          <ul class="warnings" aria-label={t('tools.warnings')}>
            {#each duplicates as dup (dup.id)}
              <li>
                <svg aria-hidden="true" width="16" height="16" viewBox="0 0 16 16"
                  ><path d="M8 2 1.5 13.5h13L8 2z" /><path d="M8 6.5v3.2M8 11.6v.1" /></svg
                >
                <span>
                  {dup.by === 'title' ? t('tools.duplicateTitle') : t('tools.duplicateFirstLine')}
                  {#if device && !dup.id.startsWith('d_')}
                    <strong>{dup.number ? `${localDigits(dup.number)} · ` : ''}{dup.title}</strong>
                  {:else}
                    <a href={device ? `#device/${dup.id}` : `#song/${dup.id}`}
                      >{dup.number ? `${localDigits(dup.number)} · ` : ''}{dup.title}</a
                    >
                  {/if}
                </span>
              </li>
            {/each}
          </ul>
        {/if}

        <details class="details" bind:open={detailsOpen}>
          <summary>
            <svg class="chevron" aria-hidden="true" width="14" height="14" viewBox="0 0 16 16"><path d="m6 3 5 5-5 5" /></svg>
            <span class="details-name">{t('songEditor.details')}</span>
            <span class="details-what">{t('songEditor.detailsWhat')}</span>
            {#if !detailsOpen}<span class="details-summary">{detailsSummary}</span>{/if}
          </summary>
          <div class="fields">
            <label>
              {t('songEditor.songbook')}
              <input id="song-songbook" bind:value={form.songbook} aria-invalid={invalid('songbooks')} />
            </label>
            <label>
              {t('songEditor.number')}
              <input id="song-number" bind:value={form.number} inputmode="numeric" />
            </label>
            <label>
              {t('songEditor.license')}
              <select id="song-license" bind:value={form.license} aria-invalid={invalid('license')}>
                <option value="permission">{t('songEditor.licensePermission')}</option>
                <option value="public-domain">{t('songEditor.licensePublicDomain')}</option>
                <option value="unknown">{t('songEditor.licenseUnknown')}</option>
              </select>
            </label>
            <label class="wide">
              {t('songEditor.authors')}
              <input id="song-authors" bind:value={form.authors} aria-invalid={invalid('authors')} />
            </label>
            <label class="wide">
              {t('songEditor.copyright')}
              <input id="song-copyright" bind:value={form.copyright} aria-invalid={invalid('copyright')} />
            </label>
            <label>
              {t('songEditor.key')}
              <input
                id="song-key"
                list="song-keys"
                bind:value={form.key}
                aria-invalid={invalid('key')}
                placeholder="G"
                autocomplete="off"
              />
              <datalist id="song-keys">
                {#each COMMON_KEYS as key (key)}<option value={key}></option>{/each}
              </datalist>
            </label>
            <label class="wide">
              {t('songEditor.tune')}
              <span class="tune-row">
                <input
                  id="song-tune"
                  type="url"
                  inputmode="url"
                  bind:value={form.tuneUrl}
                  aria-invalid={invalid('tuneUrl')}
                  placeholder="https://"
                  autocomplete="off"
                />
                {#if tuneLink}
                  <a class="tune-open" href={tuneLink} target="_blank" rel="noopener noreferrer">{t('songEditor.tuneOpen')} ↗</a>
                {/if}
              </span>
            </label>
            <label class="wide">
              {t('songEditor.tags')}
              <input id="song-tags" bind:value={form.tags} aria-invalid={invalid('tags')} placeholder={t('tags.placeholder')} />
            </label>
          </div>
        </details>
      </main>

      <aside class="side" aria-label={t('songEditor.sideLabel')}>
        <SlidePreview slides={deck?.slides ?? []} bind:linesPerSlide />
        <section class="side-section">
          <OrderChips bind:order={form.order} {sections} />
          {#if invalid('order')}<p class="problem">{problem}</p>{/if}
        </section>
        {#if record && api}
          <section class="side-section">
            <VersionHistory {api} songId={record.song.id} currentVersion={record.version} dirty={changed} onrestored={show} />
          </section>
        {/if}
      </aside>
    </div>
  </div>
{/if}

{#if engine}
  <PasteDialog bind:this={pasteDialog} {engine} lang={form.lang} replacing={form.lyrics.trim() !== ''} onuse={usePasted} />
{/if}

<style>
  /* Layout from the design canvas ("Song editor" boards, task 1d-05): a top
     bar, then the lyrics on the left and the slides on the right, filling
     the window. On narrow windows the two stack and the page scrolls. */
  .editor {
    height: 100vh;
    display: flex;
    flex-direction: column;
  }

  .loading {
    padding: var(--space-7);
  }

  svg {
    fill: none;
    stroke: currentColor;
    stroke-width: 1.6;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  /* --- Top bar --- */
  .top {
    flex: none;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-4) var(--space-6);
    min-height: 52px;
    padding: var(--space-3) var(--space-7);
    background: var(--panel);
    border-bottom: 1px solid var(--line);
  }

  .back {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--accent);
    font-size: var(--text-secondary);
    font-weight: 500;
    text-decoration: none;
  }

  .back:hover {
    text-decoration: underline;
  }

  .divider {
    width: 1px;
    height: 20px;
    background: var(--line-strong);
  }

  h1 {
    margin: 0;
    font-size: 17px;
    font-weight: 600;
    line-height: var(--leading-line);
  }

  .pill {
    padding: 1px var(--space-3);
    border: 1px solid var(--line-strong);
    border-radius: 999px;
    color: var(--text-muted);
    font-size: var(--text-small);
  }

  .pill.status-published {
    background: var(--accent);
    color: var(--on-accent);
    border-color: var(--accent);
  }

  .pill.status-changed {
    color: var(--accent);
    border-color: var(--accent);
  }

  .dirty {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--accent);
  }

  .top-actions {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }

  /* --- Buttons --- */
  button {
    font: inherit;
    cursor: pointer;
  }

  button:disabled {
    opacity: 0.45;
    cursor: default;
  }

  .primary,
  .secondary {
    height: var(--control-md);
    padding: 0 var(--space-4);
    border-radius: var(--radius-md);
    font-size: var(--text-secondary);
  }

  .primary {
    background: var(--accent);
    color: var(--on-accent);
    border: 0;
    font-weight: 700;
  }

  .primary.save {
    padding: 0 var(--space-7);
    font-size: var(--text-body);
  }

  .secondary {
    background: var(--raised);
    color: var(--text);
    border: 1px solid var(--line);
  }

  .secondary.danger {
    color: var(--danger);
  }

  .big {
    height: 44px;
    padding: 0 var(--space-8);
    border-radius: var(--radius-lg);
    font-size: 15px;
  }

  .tool {
    height: var(--control-sm);
    padding: 0 10px;
    background: var(--raised);
    color: var(--text);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    font-size: var(--text-secondary);
  }

  .tool[aria-pressed='true'],
  .tool.undo {
    border-color: var(--accent);
    color: var(--accent);
  }

  /* --- Body: lyrics and the side panel --- */
  .body {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-wrap: wrap;
  }

  .main {
    flex: 999 1 560px;
    min-width: 0;
    min-height: 100%;
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    padding: var(--space-6) var(--space-7) var(--space-7);
    overflow-y: auto;
  }

  .side {
    flex: 1 1 420px;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-7);
    padding: var(--space-6) var(--space-7) var(--space-7);
    background: var(--side);
    border-left: 1px solid var(--line);
    overflow-y: auto;
  }

  .side-section {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding-top: var(--space-6);
    border-top: 1px solid var(--line);
  }

  /* Messages above the fields. */
  .problem,
  .notice {
    margin: 0;
  }

  .notice {
    color: var(--text-muted);
    font-weight: 600;
  }

  .review {
    margin: 0;
    padding: var(--space-3) var(--space-4);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-md);
  }

  .review.rejected {
    border-color: var(--danger);
  }

  .review p {
    margin: 0;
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

  .buttons {
    display: flex;
    gap: var(--space-3);
    flex-wrap: wrap;
  }

  /* --- Fields --- */
  .title-row {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-4);
  }

  .title-row label,
  .fields label,
  .find label {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
    color: var(--text-muted);
    font-size: var(--text-small);
  }

  .title-row .grow {
    flex: 2 1 220px;
  }

  .title-row .lang {
    flex: 1 1 130px;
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

  #song-title {
    font-weight: 500;
  }

  input:focus,
  select:focus {
    border-color: var(--accent);
    outline: none;
  }

  [aria-invalid='true'] {
    border-color: var(--danger) !important;
  }

  /* --- Lyrics --- */
  .lyrics-head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
  }

  .lyrics-label {
    color: var(--text-muted);
    font-size: var(--text-small);
  }

  .hint {
    color: var(--text-dim);
    font-size: var(--text-small);
  }

  .tools {
    margin-left: auto;
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .suggest {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    flex-wrap: wrap;
    padding: var(--space-3) var(--space-4);
    background: var(--raised);
    border: 1px solid var(--accent);
    border-radius: var(--radius-md);
    font-size: var(--text-secondary);
  }

  /* The box: bars on top, the text, and a status line at the foot. */
  .lyrics-box {
    flex: 1;
    min-height: 320px;
    display: flex;
    flex-direction: column;
    background: var(--bg);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-lg);
    overflow: hidden;
  }

  .lyrics-box:focus-within {
    border-color: var(--accent);
  }

  .lyrics-box.invalid {
    border-color: var(--danger);
  }

  .field-wrap {
    position: relative;
    flex: 1;
    min-height: 0;
  }

  .field-wrap :global(.field) {
    position: absolute;
    inset: 0;
    min-height: 0;
  }

  .box-foot {
    flex: none;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1) var(--space-6);
    padding: var(--space-2) var(--space-4);
    background: var(--panel);
    border-top: 1px solid var(--line);
    color: var(--text-muted);
    font-size: var(--text-small);
  }

  .box-foot .warn {
    color: var(--accent);
    font-weight: 500;
  }

  .foot-end {
    margin-left: auto;
  }

  /* Selected lines: a bar inside the top of the box. */
  .line-bar,
  .find {
    flex: none;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-4);
    background: var(--raised);
    border-bottom: 1px solid var(--line-strong);
  }

  .line-bar .tool,
  .find .tool {
    background: var(--panel);
  }

  .line-bar .tool.strong {
    background: var(--accent);
    color: var(--on-accent);
    border-color: var(--accent);
    font-weight: 700;
  }

  .tool.icon {
    display: inline-grid;
    place-items: center;
    width: var(--control-sm);
    padding: 0;
  }

  .line-count {
    margin-right: var(--space-2);
    font-size: var(--text-secondary);
    font-weight: 600;
  }

  .bar-divider {
    width: 1px;
    height: 20px;
    margin: 0 2px;
    background: var(--line-strong);
  }

  .push-right {
    margin-left: auto;
  }

  .find {
    align-items: flex-end;
    gap: var(--space-3);
  }

  .find label {
    flex: 1 1 160px;
  }

  .find input {
    height: var(--control-sm);
  }

  .find-count {
    min-width: 5em;
    padding-bottom: var(--space-2);
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  /* A new song: the dashed prompt in place of the box. */
  .prompt {
    flex: 1;
    min-height: 320px;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-6);
    padding: var(--space-8);
    background: var(--bg);
    border: 1px dashed var(--line-strong);
    border-radius: var(--radius-lg);
    text-align: center;
  }

  .prompt svg {
    color: var(--text-muted);
    stroke-width: 1.4;
  }

  .prompt-text {
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  .prompt h2 {
    margin: 0;
    font-size: var(--text-title);
    font-weight: 600;
  }

  .prompt p {
    margin: 0;
    max-width: 460px;
    color: var(--text-muted);
  }

  .prompt-buttons {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 10px;
  }

  .prompt .prompt-hint {
    font-size: var(--text-small);
  }

  /* Likely duplicates: advice, never blocking. */
  .warnings {
    margin: 0;
    padding: 0;
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .warnings li {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    padding: 10px var(--space-5);
    background: var(--panel);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-lg);
    font-size: var(--text-secondary);
  }

  .warnings svg {
    flex: none;
    color: var(--accent);
  }

  .warnings a {
    color: var(--accent);
    font-weight: 700;
  }

  /* --- Details, folded to one row --- */
  .details {
    flex: none;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
  }

  .details summary {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 40px;
    padding: 0 var(--space-4);
    cursor: pointer;
    list-style: none;
  }

  .details summary::-webkit-details-marker {
    display: none;
  }

  .chevron {
    flex: none;
    transition: transform 120ms;
  }

  .details[open] .chevron {
    transform: rotate(90deg);
  }

  .details-name {
    font-weight: 600;
  }

  .details-what {
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  .details-summary {
    margin-left: auto;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    color: var(--text-muted);
    font-size: var(--text-small);
  }

  .fields {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: var(--space-3) var(--space-4);
    padding: var(--space-2) var(--space-4) var(--space-4);
  }

  .fields .wide {
    grid-column: span 3;
  }

  /* The tune link and, once it is a valid address, a way to check it (task 2b-02). */
  .tune-row {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }

  .tune-row input {
    flex: 1;
    min-width: 0;
  }

  .tune-open {
    flex: none;
    color: var(--accent);
    font-weight: 600;
    font-size: var(--text-secondary);
    white-space: nowrap;
  }

  /* Narrow windows: lyrics, then slides, and the page scrolls. */
  @media (max-width: 1000px) {
    .editor {
      height: auto;
      min-height: 100vh;
    }

    .main,
    .side {
      overflow: visible;
    }

    .main {
      min-height: 0;
    }

    .lyrics-box {
      height: 70vh;
      flex: none;
    }

    .side {
      border-left: 0;
      border-top: 1px solid var(--line);
    }
  }
</style>
