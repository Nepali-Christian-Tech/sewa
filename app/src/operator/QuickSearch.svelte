<script lang="ts">
  // Quick search: type to find songs, then Add to list or Show now.
  // A Bible reference ("John 3:16") shows a passage row above the songs.
  // Keyboard: / focuses (handled by the page), ↑/↓ pick a row,
  // Enter adds, Shift+Enter shows now, Esc closes.
  // With an empty query it lists favourite and recent songs.
  import type { PassageHit } from '../lib/bible/reference';
  import { localDigits, t } from '../lib/i18n/i18n.svelte';
  import { search, type PreparedRow } from '../lib/songs/search';
  import type { SearchRow } from '../lib/songs/types';

  interface Props {
    index: PreparedRow[];
    recent: string[];
    favorites: string[];
    onadd: (row: SearchRow) => void;
    onshownow: (row: SearchRow) => void;
    ontogglefavorite: (id: string) => void;
    /** The passage a query names, or null. Pure: called on every keystroke. */
    findPassage: (query: string) => PassageHit | null;
    onaddpassage: (hit: PassageHit) => void;
    onshowpassage: (hit: PassageHit) => void;
    /** A passage row appeared: the page starts loading its book. */
    onpassagehint: (hit: PassageHit) => void;
    /** "Report missing song" with the search text (task 1b-09). */
    onreportmissing: (query: string) => Promise<'sent' | 'tooMany' | 'failed'>;
  }

  let {
    index,
    recent,
    favorites,
    onadd,
    onshownow,
    ontogglefavorite,
    findPassage,
    onaddpassage,
    onshowpassage,
    onpassagehint,
    onreportmissing,
  }: Props = $props();

  /** The search text a missing-song report was sent for, and how it went. */
  let missingSent = $state<{ query: string; result: 'sent' | 'tooMany' | 'failed' | 'sending' } | null>(null);

  async function reportMissing() {
    const text = query.trim();
    if (!text) return;
    missingSent = { query: text, result: 'sending' };
    missingSent = { query: text, result: await onreportmissing(text) };
  }

  let query = $state('');
  let open = $state(false);
  let highlighted = $state(0);
  let input: HTMLInputElement;
  let box: HTMLDivElement;

  const byId = $derived(new Map(index.map((p) => [p.row.id, p.row])));
  const pick = (ids: string[]) => ids.map((id) => byId.get(id)).filter((r): r is SearchRow => r !== undefined);

  /** Groups to show: search results, or favourites and recent when empty. */
  const groups = $derived.by(() => {
    if (query.trim() !== '') return [{ title: null, rows: search(index, query) }];
    const favs = pick(favorites);
    const recents = pick(recent).filter((r) => !favorites.includes(r.id));
    return [
      { title: t('search.favorites'), rows: favs },
      { title: t('search.recent'), rows: recents },
    ].filter((g) => g.rows.length > 0);
  });
  const rows = $derived(groups.flatMap((g) => g.rows));
  const searching = $derived(query.trim() !== '');
  const passage = $derived(searching ? findPassage(query) : null);
  /** The passage row, when shown, is row 0; songs follow it. */
  const offset = $derived(passage ? 1 : 0);
  const total = $derived(rows.length + offset);

  $effect(() => {
    if (passage) onpassagehint(passage);
  });

  // A new query starts at the top result.
  $effect(() => {
    void query;
    highlighted = 0;
  });

  /** Called by the page for the / shortcut. */
  export function focus() {
    input.focus();
    input.select();
  }

  function close() {
    open = false;
    query = '';
    input.blur();
  }

  function add(row: SearchRow) {
    onadd(row);
    // Stay in the box so several songs can be added in a row.
    query = '';
    input.focus();
  }

  function addPassage(hit: PassageHit) {
    onaddpassage(hit);
    query = '';
    input.focus();
  }

  function showPassage(hit: PassageHit) {
    onshowpassage(hit);
    close();
  }

  function showNow(row: SearchRow) {
    onshownow(row);
    // Leave the box so Space and the arrows control the slides again.
    close();
  }

  function onKeydown(event: KeyboardEvent) {
    const onPassage = passage !== null && highlighted === 0;
    const row = rows[highlighted - offset];
    switch (event.key) {
      case 'ArrowDown':
        event.preventDefault();
        highlighted = Math.min(highlighted + 1, total - 1);
        break;
      case 'ArrowUp':
        event.preventDefault();
        highlighted = Math.max(highlighted - 1, 0);
        break;
      case 'Enter':
        event.preventDefault();
        if (onPassage && passage) {
          if (event.shiftKey) showPassage(passage);
          else addPassage(passage);
          return;
        }
        if (!row) return;
        if (event.shiftKey) showNow(row);
        else add(row);
        break;
      case 'Escape':
        event.preventDefault();
        close();
        break;
    }
  }

  /** Close when focus leaves the whole search box, not when it moves to a button inside it. */
  function onFocusOut(event: FocusEvent) {
    if (!box.contains(event.relatedTarget as Node | null)) open = false;
  }
</script>

<div class="search" bind:this={box} onfocusout={onFocusOut}>
  <label class="visually-hidden" for="song-search">{t('search.label')}</label>
  <input
    id="song-search"
    bind:this={input}
    bind:value={query}
    type="search"
    autocomplete="off"
    spellcheck="false"
    placeholder={t('search.placeholder')}
    aria-describedby="song-search-hint"
    onfocus={() => (open = true)}
    oninput={() => (open = true)}
    onkeydown={onKeydown}
  />
  <kbd class="slash" aria-hidden="true">/</kbd>

  {#if open}
    <div class="dropdown">
      <p id="song-search-hint" class="hint">{t('search.hint')}</p>
      <p class="visually-hidden" aria-live="polite">
        {#if searching}{total === 0 ? t('search.noResults') : t('search.resultCount', { n: total })}{/if}
      </p>

      {#if passage}
        <p class="group">{t('search.bible')}</p>
        <ul>
          <li class:highlighted={highlighted === 0}>
            <span class="text"><span class="title">{passage.title}</span></span>
            <button type="button" class="add" onclick={() => addPassage(passage)}>{t('search.add')}</button>
            <button type="button" class="show" onclick={() => showPassage(passage)}>{t('search.showNow')}</button>
          </li>
        </ul>
      {/if}

      {#if searching && total === 0}
        <p class="empty">{t('search.noResults')}</p>
        {#if !passage}
          <div class="missing">
            {#if missingSent?.query === query.trim() && missingSent.result === 'sent'}
              <p role="status">{t('missing.sent', { query: missingSent.query })}</p>
            {:else}
              <button
                type="button"
                class="add"
                disabled={missingSent?.query === query.trim() && missingSent.result === 'sending'}
                onclick={reportMissing}>{t('missing.button')}</button
              >
              {#if missingSent?.query === query.trim() && missingSent.result === 'failed'}
                <p class="problem" role="alert">{t('report.failed')}</p>
              {/if}
              {#if missingSent?.query === query.trim() && missingSent.result === 'tooMany'}
                <p class="problem" role="alert">{t('report.tooMany')}</p>
              {/if}
            {/if}
          </div>
        {/if}
      {/if}

      {#each groups as group (group.title)}
        {#if group.title}<p class="group">{group.title}</p>{/if}
        <ul>
          {#each group.rows as row (row.id)}
            {@const position = rows.indexOf(row) + offset}
            {@const isFavorite = favorites.includes(row.id)}
            <li class:highlighted={position === highlighted}>
              <span class="text">
                <span class="title">
                  {#if row.n[0]}<span class="number">{localDigits(row.n[0])}</span>{/if}
                  {row.t}
                </span>
                <span class="roman"
                  >{#if row.device}<span class="device">{t('search.thisDevice')}</span>{/if}{row.tr}</span
                >
              </span>
              <button
                type="button"
                class="star"
                aria-pressed={isFavorite}
                aria-label={isFavorite ? t('search.unfavorite') : t('search.favorite')}
                title={isFavorite ? t('search.unfavorite') : t('search.favorite')}
                onclick={() => ontogglefavorite(row.id)}>{isFavorite ? '★' : '☆'}</button
              >
              <button type="button" class="add" onclick={() => add(row)}>{t('search.add')}</button>
              <button type="button" class="show" onclick={() => showNow(row)}>{t('search.showNow')}</button>
            </li>
          {/each}
        </ul>
      {/each}
    </div>
  {/if}
</div>

<style>
  .search {
    position: relative;
    width: min(520px, 100%);
  }

  input {
    width: 100%;
    height: var(--control-md);
    padding: 0 36px 0 var(--space-4);
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
  }

  input:focus {
    border-color: var(--accent);
  }

  .slash {
    position: absolute;
    right: var(--space-3);
    top: 50%;
    transform: translateY(-50%);
    padding: 0 var(--space-2);
    border: 1px solid var(--line-strong);
    border-radius: 4px;
    font-family: inherit;
    font-size: var(--text-label);
    color: var(--text-muted);
  }

  .dropdown {
    position: absolute;
    top: calc(100% + var(--space-2));
    left: 0;
    right: 0;
    z-index: 20;
    max-height: min(70vh, 520px);
    overflow-y: auto;
    padding: var(--space-3);
    background: var(--panel);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-lg);
    box-shadow: 0 12px 32px rgb(0 0 0 / 0.5);
  }

  .hint,
  .group,
  .empty {
    margin: var(--space-2) var(--space-3);
    font-size: var(--text-small);
    color: var(--text-muted);
  }

  .group {
    font-size: var(--text-label);
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
  }

  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3);
    border-radius: var(--radius-md);
    border: 1px solid transparent;
  }

  li.highlighted {
    background: var(--raised);
    border-color: var(--line-strong);
  }

  .text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .title {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .missing {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-2);
    padding: 0 var(--space-4) var(--space-3);
  }

  .missing p {
    margin: 0;
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  .missing .problem {
    color: var(--danger);
  }

  .number {
    margin-right: var(--space-3);
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  .device {
    margin-right: var(--space-3);
    padding: 0 var(--space-2);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    color: var(--text-muted);
  }

  .roman {
    color: var(--text-muted);
    font-size: var(--text-small);
  }

  li button {
    flex: none;
    height: var(--control-sm);
    padding: 0 var(--space-3);
    background: var(--raised);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    font-size: var(--text-small);
    cursor: pointer;
  }

  li button:hover {
    border-color: var(--line-strong);
  }

  .star {
    width: var(--control-sm);
    padding: 0;
    color: var(--text-muted);
  }

  .star[aria-pressed='true'] {
    color: var(--accent);
  }

  .show {
    background: var(--accent);
    color: var(--on-accent);
    border-color: var(--accent);
  }
</style>
