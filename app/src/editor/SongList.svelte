<script lang="ts">
  // Every song on the server, drafts included, newest change first.
  // Task 1d-06 adds bulk publish: choose songs, see what will happen to
  // each, then publish them (or send them for approval) one by one.
  import { onMount } from 'svelte';
  import { localDigits, t, type MessageKey } from '../lib/i18n/i18n.svelte';
  import type { ApiClient, Editor, SongRecord, SongStatus, SongSummary } from '../lib/api/client';
  import { looseDevanagari, looseRoman } from '../lib/songs/normalize';
  import { errorText, shortDate } from './errors';
  import { planPublish, type PlanItem, type SkipReason } from './bulkPublish';

  interface Props {
    api: ApiClient;
    me: Editor;
  }

  let { api, me }: Props = $props();

  let songs = $state.raw<SongSummary[] | null>(null);
  let problem = $state<string | null>(null);
  let filter = $state('');

  const STATUS_KEYS: Record<SongStatus, MessageKey> = {
    draft: 'songs.statusDraft',
    published: 'songs.statusPublished',
    changed: 'songs.statusChanged',
  };

  onMount(() => void load());

  async function load() {
    const result = await api.listSongs();
    if (result.ok) songs = result.data;
    else problem = errorText(result);
  }

  // Loose matching, the same way as the operator's search.
  const shown = $derived.by(() => {
    const list = songs ?? [];
    const query = filter.trim();
    if (!query) return list;
    const devanagari = looseDevanagari(query);
    const roman = looseRoman(query);
    return list.filter(
      (s) =>
        (s.number ?? '') === query ||
        looseDevanagari(s.title).includes(devanagari) ||
        (roman !== '' && looseRoman(s.title).includes(roman)) ||
        s.id.includes(roman.replace(/\s+/g, '-')),
    );
  });

  // --- Bulk publish (task 1d-06) ---
  const trusted = $derived(me.trusted);
  let picked = $state(new Set<string>());
  const allShownPicked = $derived(shown.length > 0 && shown.every((s) => picked.has(s.id)));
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

  /** Reads each chosen song (its license is not in the list), then shows the plan. */
  async function openPlan() {
    plan = null;
    planProblem = null;
    failures = [];
    doneCount = 0;
    result = null;
    dialog?.showModal();
    const ids = [...picked];
    const records: SongRecord[] = [];
    // A few at a time: kind to the server, quick enough for a page of songs.
    for (let i = 0; i < ids.length; i += 4) {
      const batch = await Promise.all(ids.slice(i, i + 4).map((id) => api.getSong(id)));
      for (const read of batch) {
        if (!read.ok) {
          planProblem = errorText(read);
          return;
        }
        records.push(read.data);
      }
    }
    plan = planPublish(records, trusted);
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
    picked = new Set();
    await load();
  }
</script>

<section class="card" aria-labelledby="songs-title">
  <div class="head">
    <h1 id="songs-title">{t('songs.title')}</h1>
    <a class="new" href="#song/new">+ {t('songs.new')}</a>
  </div>
  <label class="visually-hidden" for="song-filter">{t('songs.filter')}</label>
  <input id="song-filter" type="search" placeholder={t('songs.filter')} bind:value={filter} autocomplete="off" />

  {#if result}
    <p class="result" role="status">{result}</p>
  {/if}
  {#if picked.size > 0}
    <div class="bulk-bar" role="toolbar" aria-label={t('bulk.label')}>
      <span class="bulk-count">{t('bulk.selected', { n: localDigits(picked.size) })}</span>
      <button type="button" class="primary" onclick={openPlan}>{trusted ? t('bulk.publish') : t('bulk.submit')}</button>
      <button type="button" class="plain" onclick={() => (picked = new Set())}>{t('bulk.clear')}</button>
    </div>
  {/if}

  {#if problem}
    <p class="problem" role="alert">{problem}</p>
  {:else if songs === null}
    <p class="note">{t('editor.checking')}</p>
  {:else if shown.length === 0}
    <p class="note">{songs.length === 0 ? t('songs.none') : t('songs.noMatch')}</p>
  {:else}
    <div class="pick-all">
      <label>
        <input type="checkbox" checked={allShownPicked} onchange={(e) => toggleAllShown(e.currentTarget.checked)} />
        {t('bulk.selectAll')}
      </label>
    </div>
    <ul class="songs">
      {#each shown as song (song.id)}
        <li class:picked={picked.has(song.id)}>
          <input
            type="checkbox"
            aria-label={t('bulk.selectSong', { title: song.title })}
            checked={picked.has(song.id)}
            onchange={(e) => toggle(song.id, e.currentTarget.checked)}
          />
          <a href={`#song/${song.id}`}>
            {#if song.number}<span class="number">{localDigits(song.number)}</span>{/if}
            <span class="title">{song.title}</span>
            <!-- One grid cell for both badges, so a waiting song keeps its row. -->
            <span class="badges">
              <span class="status status-{song.status}">{t(STATUS_KEYS[song.status])}</span>
              {#if song.pending}<span class="status pending">{t('songs.statusPending')}</span>{/if}
            </span>
            <span class="date">{shortDate(song.updatedAt)}</span>
          </a>
        </li>
      {/each}
    </ul>
  {/if}
</section>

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
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
  }

  .head h1 {
    margin: 0;
  }

  .new {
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

  #song-filter {
    width: 100%;
    margin: var(--space-4) 0;
  }

  .result {
    margin: 0 0 var(--space-3);
    color: var(--text-muted);
    font-weight: 600;
  }

  .bulk-bar {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    flex-wrap: wrap;
    margin-bottom: var(--space-3);
    padding: var(--space-3) var(--space-4);
    background: var(--raised);
    border: 1px solid var(--accent);
    border-radius: var(--radius-md);
  }

  .bulk-count {
    margin-right: var(--space-3);
    font-weight: 700;
  }

  .bulk-bar button {
    height: var(--control-sm);
    padding: 0 var(--space-4);
    font-size: var(--text-secondary);
  }

  .bulk-bar .plain {
    background: transparent;
    color: var(--text-muted);
    border: 0;
  }

  .pick-all {
    padding: 0 var(--space-2) var(--space-2);
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  .pick-all label {
    display: inline-flex;
    align-items: center;
    gap: var(--space-3);
    cursor: pointer;
  }

  input[type='checkbox'] {
    width: 18px;
    height: 18px;
    margin: 0;
    accent-color: var(--accent);
  }

  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }

  .songs li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding-left: var(--space-2);
    border-bottom: 1px solid var(--line);
  }

  .songs li.picked {
    background: color-mix(in srgb, var(--accent) 10%, transparent);
  }

  .songs li a {
    flex: 1;
    min-width: 0;
    display: grid;
    grid-template-columns: 3em 1fr auto 7em;
    align-items: center;
    gap: var(--space-4);
    padding: var(--space-3) var(--space-2);
    color: var(--text);
    text-decoration: none;
  }

  .songs li a:hover,
  .songs li a:focus-visible {
    background: var(--raised);
  }

  .number,
  .date {
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  .number {
    grid-column: 1;
  }

  .title {
    grid-column: 2;
  }

  .badges {
    display: flex;
    gap: var(--space-2);
    flex-wrap: wrap;
    justify-content: flex-end;
  }

  .status {
    white-space: nowrap;
    padding: 0 var(--space-3);
    border-radius: 999px;
    font-size: var(--text-small);
    border: 1px solid var(--line-strong);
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

  .pending {
    border-style: dashed;
    color: var(--text-muted);
  }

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
