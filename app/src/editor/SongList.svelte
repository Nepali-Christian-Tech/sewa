<script lang="ts">
  // The shared library: every song on the server, drafts included.
  // Task 1d-06 added bulk publish (choose songs, see what will happen to
  // each, then publish or send them one by one). Task 1d-07 redesigned the
  // list: status tabs with counts, sort, a table with the romanized title,
  // version and who changed it last, Export on the selection, and a
  // two-line list on phones where checkboxes appear after "Select".
  // Task 1d-08 added "Set copyright…" (RightsDialog) and the Missing
  // copyright tab.
  import { onMount } from 'svelte';
  import { localDigits, t, type MessageKey } from '../lib/i18n/i18n.svelte';
  import type { ApiClient, Editor, SongRecord, SongSummary } from '../lib/api/client';
  import { exportSongs, type ExportFormat } from '../lib/formats/exportSongs';
  import { printSongs } from '../lib/print/printSongs';
  import Icon from '../lib/icons/Icon.svelte';
  import { errorText, shortDate } from './errors';
  import { planPublish, type PlanItem, type SkipReason } from './bulkPublish';
  import RightsDialog from './RightsDialog.svelte';
  import { TABS, tabCounts, visibleSongs, type Sort, type Tab } from './songListView';

  interface Props {
    api: ApiClient;
    me: Editor;
  }

  let { api, me }: Props = $props();

  let songs = $state.raw<SongSummary[] | null>(null);
  let problem = $state<string | null>(null);
  let filter = $state('');
  let tab = $state<Tab>('all');
  let sort = $state<Sort>('changed');
  let searchBox = $state<HTMLInputElement>();

  const TAB_KEYS: Record<Tab, MessageKey> = {
    all: 'songs.tabAll',
    draft: 'songs.tabDraft',
    changed: 'songs.tabChanged',
    pending: 'songs.tabPending',
    published: 'songs.tabPublished',
    rights: 'songs.tabRights',
  };

  onMount(() => {
    void load();
    // "/" finds a song, as on the operator screen (not while typing).
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== '/' || event.ctrlKey || event.metaKey || event.altKey) return;
      const target = event.target as HTMLElement | null;
      if (target?.closest('input, textarea, select, [contenteditable="true"], dialog[open]')) return;
      event.preventDefault();
      searchBox?.focus();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  });

  async function load() {
    const result = await api.listSongs();
    if (result.ok) songs = result.data;
    else problem = errorText(result);
  }

  const counts = $derived(tabCounts(songs ?? []));
  const matching = $derived(visibleSongs(songs ?? [], tab, filter, sort));
  /**
   * Rows drawn at once. A library of a thousand songs drawn in full is slow
   * on an old laptop (CLAUDE.md rule 8), so draw a page and offer more.
   */
  const PAGE = 200;
  let limit = $state(PAGE);
  const shown = $derived(matching.slice(0, limit));
  // A new tab, search, or order starts again from the first page.
  $effect(() => {
    void tab;
    void filter;
    void sort;
    limit = PAGE;
  });

  /** Who saved last: "You", the part of the email before @, or "Imported". */
  function who(song: SongSummary): string {
    if (!song.updatedBy) return t('songs.imported');
    if (song.updatedBy.toLowerCase() === me.email.toLowerCase()) return t('songs.byYou');
    return song.updatedBy.split('@')[0] ?? song.updatedBy;
  }

  // --- Choosing songs (task 1d-06) ---
  const trusted = $derived(me.trusted);
  let picked = $state(new Set<string>());
  /** Phones show checkboxes only after "Select"; wider screens always do. */
  let selectMode = $state(false);
  const allShownPicked = $derived(shown.length > 0 && shown.every((s) => picked.has(s.id)));
  const someShownPicked = $derived(!allShownPicked && shown.some((s) => picked.has(s.id)));
  let exportOpen = $state(false);
  let busy = $state(false);
  let notice = $state<string | null>(null);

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

  function clearPicked() {
    picked = new Set();
    selectMode = false;
    exportOpen = false;
  }

  /**
   * Reads each chosen song in full (the list holds only a summary), a few
   * at a time: kind to the server, quick enough for a page of songs.
   */
  async function readChosen(): Promise<SongRecord[] | string> {
    const ids = [...picked];
    const records: SongRecord[] = [];
    for (let i = 0; i < ids.length; i += 4) {
      const batch = await Promise.all(ids.slice(i, i + 4).map((id) => api.getSong(id)));
      for (const read of batch) {
        if (!read.ok) return errorText(read);
        records.push(read.data);
      }
    }
    return records;
  }

  /** Downloads the chosen songs as they are saved now (drafts included). */
  async function exportChosen(format: ExportFormat) {
    exportOpen = false;
    busy = true;
    notice = null;
    try {
      const records = await readChosen();
      if (typeof records === 'string') {
        notice = records;
        return;
      }
      const name = await exportSongs(
        records.map((r) => r.song),
        format,
      );
      notice = t('bulk.exported', { name });
    } finally {
      busy = false;
    }
  }

  /** Lyric sheets for the chosen songs as saved (drafts too), in a new tab (task 2b-03). */
  async function printChosen() {
    exportOpen = false;
    notice = null;
    const opened = await printSongs(t('print.title'), async () => {
      const records = await readChosen();
      return typeof records === 'string' ? [] : records.map((r) => r.song);
    });
    if (!opened) notice = t('print.blocked');
  }

  // --- Set copyright (task 1d-08) ---
  // The dialog component; `open()` is a function it exports.
  let rights = $state<ReturnType<typeof RightsDialog>>();

  async function rightsSaved() {
    exportOpen = false;
    await load();
  }

  /** "Publish them now…" after setting copyright: the publish dialog for those songs. */
  function publishChanged(ids: string[]) {
    picked = new Set(ids);
    void openPlan();
  }

  // --- Bulk publish (task 1d-06) ---
  let dialog = $state<HTMLDialogElement>();
  /** null while the chosen songs are being read. */
  let plan = $state.raw<PlanItem[] | null>(null);
  let planProblem = $state<string | null>(null);
  let running = $state(false);
  let doneCount = $state(0);
  let failures = $state.raw<{ title: string; error: string }[]>([]);
  let result = $state<string | null>(null);

  const going = $derived((plan ?? []).filter((p) => p.action === 'go'));
  const staying = $derived((plan ?? []).filter((p) => p.action === 'skip'));

  const REASONS: Record<SkipReason, MessageKey> = {
    published: 'publish.reasonPublished',
    lyrics: 'publish.reasonLyrics',
    copyright: 'publish.reasonCopyright',
    license: 'publish.reasonLicense',
    waiting: 'publish.reasonWaiting',
  };

  /** Reads each chosen song (its license is not in the list), then shows the plan. */
  async function openPlan() {
    exportOpen = false;
    plan = null;
    planProblem = null;
    failures = [];
    doneCount = 0;
    result = null;
    dialog?.showModal();
    const records = await readChosen();
    if (typeof records === 'string') planProblem = records;
    else plan = planPublish(records, trusted);
  }

  /** Publishes (or sends) one by one, so one refusal does not stop the rest. */
  async function runPlan() {
    running = true;
    const failed: { title: string; error: string }[] = [];
    for (const item of going) {
      const done = trusted ? await api.publishSong(item.id, item.version) : await api.submitSong(item.id, item.version);
      if (done.ok) doneCount += 1;
      else failed.push({ title: item.title, error: errorText(done) });
    }
    failures = failed;
    running = false;
    result = trusted
      ? t('publish.done', { n: localDigits(doneCount) })
      : t('publish.doneSubmit', { n: localDigits(doneCount) });
    notice = result;
    clearPicked();
    await load();
  }
</script>

<section class="library" class:selecting={selectMode || picked.size > 0} aria-labelledby="songs-title">
  <div class="head">
    <h1 id="songs-title">{t('songs.library')}</h1>
    {#if songs}
      <span class="count"
        >{songs.length === 1 ? t('songs.countOne') : t('songs.count', { n: localDigits(songs.length) })}</span
      >
    {/if}
    <span class="spacer"></span>
    <button type="button" class="ghost select-toggle" aria-pressed={selectMode} onclick={() => (selectMode ? clearPicked() : (selectMode = true))}>
      {selectMode ? t('songs.selectDone') : t('songs.select')}
    </button>
    <a class="ghost import" href="#import"><Icon name="share" size={16} /> {t('editorNav.import')}</a>
    <a class="primary" href="#song/new"><Icon name="plus" size={16} /> {t('songs.new')}</a>
  </div>

  <!-- Tab buttons that filter the list below. Plain toggle buttons (not an
       ARIA tablist): the list is one region that changes, not tab panels. -->
  <div class="tabs" role="group" aria-label={t('songs.tabsLabel')}>
    {#each TABS as key (key)}
      <button type="button" aria-pressed={tab === key} onclick={() => (tab = key)}>
        {t(TAB_KEYS[key])}
        <span class="tab-count">{localDigits(counts[key])}</span>
      </button>
    {/each}
  </div>

  <div class="tools">
    <label class="search">
      <span class="visually-hidden">{t('songs.filter')}</span>
      <Icon name="search" size={16} />
      <input
        bind:this={searchBox}
        type="search"
        placeholder={t('songs.filter')}
        bind:value={filter}
        autocomplete="off"
      />
      <kbd aria-hidden="true">/</kbd>
    </label>
    <label class="sort">
      {t('songs.sort')}
      <select bind:value={sort}>
        <option value="changed">{t('songs.sortChanged')}</option>
        <option value="number">{t('songs.sortNumber')}</option>
        <option value="title">{t('songs.sortTitle')}</option>
      </select>
    </label>
  </div>

  {#if notice}
    <p class="notice" role="status">{notice}</p>
  {/if}

  {#if problem}
    <p class="problem" role="alert">{problem}</p>
  {:else if songs === null}
    <p class="note" role="status">{t('editor.checking')}</p>
  {:else if songs.length === 0}
    <p class="empty">{t('songs.none')}</p>
  {:else}
    <div class="table">
      {#if picked.size > 0}
        <!-- The selection bar takes the place of the column names. -->
        <div class="bulk-bar" role="toolbar" aria-label={t('bulk.label')}>
          <input
            type="checkbox"
            class="pick"
            aria-label={t('bulk.selectAll')}
            checked={allShownPicked}
            indeterminate={someShownPicked}
            onchange={(e) => toggleAllShown(e.currentTarget.checked)}
          />
          <span class="bulk-count">{t('bulk.selected', { n: localDigits(picked.size) })}</span>
          <span class="spacer"></span>
          <button type="button" class="primary" disabled={busy} onclick={openPlan}
            >{trusted ? t('bulk.publish') : t('bulk.submit')}</button
          >
          <button type="button" class="ghost" disabled={busy} onclick={() => rights?.open()}>{t('rights.button')}</button>
          <button type="button" class="ghost" disabled={busy} onclick={printChosen}>{t('print.button')}</button>
          <div class="menu-wrap">
            <button
              type="button"
              class="ghost"
              aria-haspopup="true"
              aria-expanded={exportOpen}
              disabled={busy}
              onclick={() => (exportOpen = !exportOpen)}>{t('bulk.export')}</button
            >
            {#if exportOpen}
              <div class="menu" role="menu">
                <button type="button" role="menuitem" onclick={() => exportChosen('text')}>{t('bulk.exportText')}</button>
                <button type="button" role="menuitem" onclick={() => exportChosen('openlyrics')}
                  >{t('bulk.exportOpenLyrics')}</button
                >
                <button type="button" role="menuitem" onclick={() => exportChosen('freeshow')}
                  >{t('bulk.exportFreeShow')}</button
                >
                <button type="button" role="menuitem" onclick={() => exportChosen('chordpro')}
                  >{t('bulk.exportChordPro')}</button
                >
              </div>
            {/if}
          </div>
          <button type="button" class="plain" onclick={clearPicked}>{t('bulk.clear')}</button>
        </div>
      {:else}
        <div class="row heading">
          <span class="cell-pick">
            <input
              type="checkbox"
              class="pick"
              aria-label={t('bulk.selectAll')}
              checked={false}
              disabled={shown.length === 0}
              onchange={(e) => toggleAllShown(e.currentTarget.checked)}
            />
          </span>
          <span>{t('songs.colNumber')}</span>
          <span>{t('songs.colTitle')}</span>
          <span>{t('songs.colStatus')}</span>
          <span>{t('songs.colVersion')}</span>
          <span>{t('songs.colChanged')}</span>
          <span></span>
        </div>
      {/if}

      {#if shown.length === 0}
        <p class="empty">
          {t('songs.noMatchTab')}
          {#if filter}<button type="button" class="plain" onclick={() => (filter = '')}>{t('songs.clearSearch')}</button>{/if}
        </p>
      {:else}
        <ul>
          {#each shown as song (song.id)}
            <li class="row" class:picked={picked.has(song.id)}>
              <span class="cell-pick">
                <input
                  type="checkbox"
                  class="pick"
                  aria-label={t('bulk.selectSong', { title: song.title })}
                  checked={picked.has(song.id)}
                  onchange={(e) => toggle(song.id, e.currentTarget.checked)}
                />
              </span>
              <span class="number">{song.number ? localDigits(song.number) : '–'}</span>
              <a class="title" href={`#song/${song.id}`}>
                <span class="name">{song.title}</span>
                {#if song.titleRoman && song.titleRoman !== song.title}<span class="roman">{song.titleRoman}</span>{/if}
              </a>
              <span class="status">
                {#if song.status === 'published'}
                  <span class="state published"><Icon name="check" size={14} />{t('songs.statusPublished')}</span>
                {:else if song.status === 'changed'}
                  <span class="state changed"><span class="dot" aria-hidden="true"></span>{t('songs.statusChanged')}</span>
                {:else}
                  <span class="state draft"><span class="dashed" aria-hidden="true"></span>{t('songs.statusDraft')}</span>
                {/if}
                {#if song.pending}
                  <span class="state waiting"><Icon name="clock" size={14} />{t('songs.statusPending')}</span>
                {/if}
              </span>
              <span class="version">{t('songs.versionShort', { n: localDigits(song.version) })}</span>
              <span class="changed-at">
                <span>{shortDate(song.updatedAt)}</span>
                <span class="who">{who(song)}</span>
              </span>
              <span class="chevron" aria-hidden="true"><Icon name="next" size={16} /></span>
            </li>
          {/each}
        </ul>
        {#if matching.length > shown.length}
          <div class="more">
            <button type="button" class="ghost" onclick={() => (limit += PAGE)}>
              {t('songs.showMore', { n: localDigits(Math.min(PAGE, matching.length - shown.length)) })}
            </button>
            <span>{t('songs.showing', { shown: localDigits(shown.length), n: localDigits(matching.length) })}</span>
          </div>
        {/if}
      {/if}
    </div>
  {/if}
</section>

<RightsDialog bind:this={rights} {api} ids={[...picked]} {trusted} onsaved={rightsSaved} onpublish={publishChanged} />

<dialog bind:this={dialog} aria-labelledby="publish-title" class="publish-dialog">
  <h2 id="publish-title">
    {trusted
      ? t('publish.title', { n: localDigits(picked.size || going.length) })
      : t('publish.titleSubmit', { n: localDigits(picked.size || going.length) })}
  </h2>
  {#if planProblem}
    <p class="problem" role="alert">{planProblem}</p>
  {:else if plan === null}
    <p class="note" role="status">{t('publish.checking')}</p>
  {:else if result}
    <p role="status">{result}</p>
    {#if failures.length > 0}
      <ul class="plan">
        {#each failures as failure (failure.title)}
          <li class="failed">{t('publish.failed', { title: failure.title, error: failure.error })}</li>
        {/each}
      </ul>
    {/if}
  {:else}
    {#if going.length > 0}
      <h3>{trusted ? t('publish.will') : t('publish.willSubmit')}</h3>
      <ul class="plan">
        {#each going as item (item.id)}
          <li>
            <a href={`#song/${item.id}`} target="_blank" rel="noopener" title={t('publish.look')}>{item.title}</a>
            <span class="meta">{t('history.version', { n: localDigits(item.version) })}</span>
          </li>
        {/each}
      </ul>
    {:else}
      <p>{trusted ? t('publish.nothing') : t('publish.nothingSubmit')}</p>
    {/if}
    {#if staying.length > 0}
      <h3>{t('publish.skipped')}</h3>
      <ul class="plan">
        {#each staying as item (item.id)}
          <li>
            <a href={`#song/${item.id}`} target="_blank" rel="noopener">{item.title}</a>
            <span class="meta">{item.reason ? t(REASONS[item.reason]) : ''}</span>
          </li>
        {/each}
      </ul>
    {/if}
    {#if running}
      <p class="note" role="status">{t('publish.progress', { done: localDigits(doneCount), n: localDigits(going.length) })}</p>
    {/if}
  {/if}
  <div class="dialog-buttons">
    <button type="button" class="plain-btn" disabled={running} onclick={() => dialog?.close()}>
      {result ? t('common.close') : t('common.cancel')}
    </button>
    {#if plan && !result && going.length > 0}
      <button type="button" disabled={running} onclick={runPlan}>
        {trusted
          ? t('publish.go', { n: localDigits(going.length) })
          : t('publish.goSubmit', { n: localDigits(going.length) })}
      </button>
    {/if}
  </div>
</dialog>

<style>
  .library {
    display: flex;
    flex-direction: column;
  }

  /* --- Title row --- */
  .head {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    flex-wrap: wrap;
  }

  .head h1 {
    margin: 0;
    font-size: 22px;
  }

  .count {
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  .spacer {
    flex: 1;
  }

  .primary,
  .ghost {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    height: var(--control-md);
    padding: 0 var(--space-6);
    border-radius: var(--radius-md);
    font: inherit;
    font-weight: 700;
    text-decoration: none;
    cursor: pointer;
  }

  .primary {
    background: var(--accent);
    color: var(--on-accent);
    border: 0;
  }

  .ghost {
    padding: 0 var(--space-5);
    background: transparent;
    color: var(--text);
    border: 1px solid var(--line-strong);
    font-weight: 500;
  }

  .ghost:hover {
    background: var(--raised);
  }

  .primary:disabled,
  .ghost:disabled {
    opacity: 0.5;
    cursor: default;
  }

  /* Only phones need a Select button: wider screens always show checkboxes. */
  .select-toggle {
    display: none;
  }

  /* --- Status tabs --- */
  .tabs {
    display: flex;
    gap: var(--space-1);
    margin-top: var(--space-7);
    border-bottom: 1px solid var(--line);
    overflow-x: auto;
  }

  .tabs button {
    flex: none;
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    height: 40px;
    padding: 0 var(--space-5);
    background: transparent;
    color: var(--text-muted);
    border: 0;
    font: inherit;
    white-space: nowrap;
    cursor: pointer;
  }

  .tabs button:hover {
    color: var(--text);
  }

  .tabs button[aria-pressed='true'] {
    color: var(--text);
    font-weight: 600;
    box-shadow: inset 0 -2px 0 var(--accent);
  }

  .tab-count {
    min-width: 22px;
    height: 20px;
    padding: 0 6px;
    box-sizing: border-box;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border-radius: 10px;
    background: var(--raised);
    color: var(--text-muted);
    font-size: var(--text-small);
    font-weight: 600;
  }

  .tabs button[aria-pressed='true'] .tab-count {
    background: var(--accent);
    color: var(--on-accent);
  }

  /* --- Search and sort --- */
  .tools {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    margin-top: var(--space-6);
  }

  .search {
    flex: 1;
    position: relative;
    display: flex;
    align-items: center;
    color: var(--text-muted);
  }

  .search :global(.icon) {
    position: absolute;
    left: 12px;
  }

  .search input {
    width: 100%;
    height: 38px;
    box-sizing: border-box;
    padding: 0 44px 0 38px;
    background: var(--panel);
    color: var(--text);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-md);
    font: inherit;
  }

  kbd {
    position: absolute;
    right: 10px;
    min-width: 20px;
    height: 20px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border: 1px solid var(--line-strong);
    border-radius: 4px;
    font: inherit;
    font-size: var(--text-small);
  }

  .search input:focus + kbd {
    display: none;
  }

  .sort {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  .sort select {
    height: 38px;
    padding: 0 var(--space-3);
    background: var(--panel);
    color: var(--text);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-md);
    font: inherit;
  }

  .notice {
    margin: var(--space-4) 0 0;
    color: var(--text-muted);
    font-weight: 600;
  }

  .empty {
    margin: 0;
    padding: var(--space-8) var(--space-6);
    color: var(--text-muted);
    text-align: center;
  }

  /* --- Table --- */
  .table {
    margin-top: var(--space-6);
    background: var(--side);
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
  }

  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }

  .row {
    display: grid;
    grid-template-columns: 44px 64px minmax(0, 1fr) 220px 80px 120px 32px;
    align-items: center;
    min-height: 56px;
    padding: 0 var(--space-2);
    border-bottom: 1px solid var(--line);
  }

  li.row:last-child {
    border-bottom: 0;
  }

  li.row:hover {
    background: var(--raised);
  }

  li.row.picked {
    background: color-mix(in srgb, var(--accent) 10%, transparent);
  }

  .heading {
    min-height: 40px;
    background: var(--panel);
    border-radius: var(--radius-lg) var(--radius-lg) 0 0;
    color: var(--text-muted);
    font-size: var(--text-label);
    font-weight: 600;
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
  }

  .cell-pick {
    display: flex;
    justify-content: center;
  }

  .pick {
    width: 18px;
    height: 18px;
    margin: 0;
    accent-color: var(--accent);
    cursor: pointer;
  }

  .number,
  .version {
    color: var(--text-muted);
    font-size: var(--text-secondary);
    font-variant-numeric: tabular-nums;
  }

  /* The title is the link; it stretches over the whole row so a click
     anywhere opens the song, while the checkbox stays above it. */
  .title {
    display: flex;
    flex-direction: column;
    min-width: 0;
    padding: var(--space-2) 0;
    color: var(--text);
    text-decoration: none;
  }

  .row {
    position: relative;
  }

  .title::after {
    content: '';
    position: absolute;
    inset: 0;
  }

  .cell-pick {
    position: relative;
    z-index: 1;
  }

  .title:focus-visible {
    outline: none;
  }

  .title:focus-visible::after {
    outline: 2px solid var(--accent);
    outline-offset: -2px;
    border-radius: var(--radius-sm);
  }

  .name {
    font-weight: var(--weight-body);
    font-size: 15px;
    line-height: var(--leading-line);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .roman {
    color: var(--text-muted);
    font-size: var(--text-small);
    line-height: 1.3;
  }

  .status {
    display: flex;
    flex-direction: column;
    gap: 3px;
    font-size: var(--text-secondary);
  }

  .state {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    white-space: nowrap;
  }

  .published {
    color: var(--text-muted);
  }

  .changed {
    color: var(--accent);
    font-weight: 600;
  }

  .waiting {
    color: var(--info);
    font-size: var(--text-small);
  }

  .dot {
    width: 10px;
    height: 10px;
    margin: 0 2px;
    border-radius: 50%;
    background: currentColor;
  }

  .dashed {
    width: 12px;
    height: 12px;
    margin: 0 1px;
    box-sizing: border-box;
    border: 2px dashed currentColor;
    border-radius: 50%;
  }

  .changed-at {
    display: flex;
    flex-direction: column;
    font-size: var(--text-secondary);
    line-height: 1.35;
  }

  .who {
    color: var(--text-dim);
    font-size: var(--text-small);
  }

  .chevron {
    display: flex;
    color: var(--text-dim);
  }

  .more {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    padding: var(--space-4) var(--space-6);
    border-top: 1px solid var(--line);
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  /* --- Selection bar --- */
  .bulk-bar {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    flex-wrap: wrap;
    min-height: 52px;
    padding: var(--space-2) var(--space-6) var(--space-2) 21px;
    background: var(--raised);
    border-bottom: 1px solid var(--accent);
    border-radius: var(--radius-lg) var(--radius-lg) 0 0;
  }

  .bulk-count {
    font-weight: 700;
  }

  .bulk-bar .primary,
  .bulk-bar .ghost {
    height: var(--control-sm);
    padding: 0 var(--space-5);
  }

  .plain {
    height: var(--control-sm);
    padding: 0 var(--space-3);
    background: transparent;
    color: var(--text-muted);
    border: 0;
    font: inherit;
    cursor: pointer;
  }

  .plain:hover {
    color: var(--text);
  }

  .menu-wrap {
    position: relative;
  }

  .menu {
    position: absolute;
    top: calc(100% + var(--space-1));
    right: 0;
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

  /* --- Narrow windows: drop Version, then become a two-line list --- */
  @media (max-width: 900px) {
    .row {
      grid-template-columns: 44px 52px minmax(0, 1fr) 200px 100px 24px;
    }

    .version,
    .heading span:nth-child(5) {
      display: none;
    }
  }

  @media (max-width: 700px) {
    .select-toggle {
      display: inline-flex;
    }

    .import {
      display: none;
    }

    .tools {
      flex-direction: column;
      align-items: stretch;
    }

    .search input {
      height: 44px;
      font-size: 16px; /* 16px stops phones from zooming into the box */
    }

    kbd {
      display: none;
    }

    .tabs button {
      height: 44px;
    }

    .heading {
      display: none;
    }

    .row {
      grid-template-columns: minmax(0, 1fr) 24px;
      grid-template-areas:
        'title chevron'
        'meta chevron';
      column-gap: var(--space-3);
      padding: var(--space-3) var(--space-4);
      min-height: 72px;
    }

    .selecting .row {
      grid-template-columns: 32px minmax(0, 1fr) 24px;
      grid-template-areas:
        'pick title chevron'
        'pick meta chevron';
    }

    .cell-pick {
      display: none;
      grid-area: pick;
    }

    .selecting .cell-pick {
      display: flex;
    }

    .title {
      grid-area: title;
      padding: 0;
    }

    .name {
      font-size: 16px;
    }

    .roman {
      display: none;
    }

    /* Number, status and date share the second line. */
    .number {
      display: none;
    }

    .status {
      grid-area: meta;
      flex-direction: row;
      flex-wrap: wrap;
      gap: var(--space-1) var(--space-4);
      font-size: var(--text-small);
    }

    .changed-at {
      display: none;
    }

    .chevron {
      grid-area: chevron;
    }

    .table {
      margin-left: calc(-1 * var(--space-6));
      margin-right: calc(-1 * var(--space-6));
      border-radius: 0;
      border-left: 0;
      border-right: 0;
    }

    .bulk-bar {
      border-radius: 0;
      padding-left: var(--space-4);
    }
  }

  /* --- Publish dialog (task 1d-06) --- */
  .publish-dialog {
    width: min(520px, calc(100vw - 32px));
    max-height: calc(100vh - 48px);
    padding: var(--space-8);
    background: var(--panel);
    color: var(--text);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-lg);
  }

  .publish-dialog::backdrop {
    background: rgb(0 0 0 / 0.6);
  }

  .publish-dialog h2 {
    margin: 0 0 var(--space-4);
    font-size: var(--text-title);
  }

  .publish-dialog h3 {
    margin: var(--space-4) 0 var(--space-2);
    color: var(--text-muted);
    font-size: var(--text-secondary);
    font-weight: 600;
  }

  .plan li {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: var(--space-4);
    padding: var(--space-2) 0;
    border-bottom: 1px solid var(--line);
  }

  .plan a {
    flex: 1 1 auto;
    min-width: 0;
    color: var(--text);
    font-weight: 600;
  }

  .plan .meta {
    flex: none;
    color: var(--text-muted);
    font-size: var(--text-secondary);
    white-space: nowrap;
  }

  .plan .failed {
    color: var(--danger);
  }

  .dialog-buttons {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-3);
    margin-top: var(--space-6);
  }

  .publish-dialog .plain-btn {
    background: var(--raised);
    color: var(--text);
    border: 1px solid var(--line-strong);
  }
</style>
