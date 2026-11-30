<script lang="ts">
  // Quick search: type to find songs, then Add to list or Show now.
  // Keyboard: / focuses (handled by the page), ↑/↓ pick a row,
  // Enter adds, Shift+Enter shows now, Esc closes.
  // With an empty query it lists favourite and recent songs.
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
  }

  let { index, recent, favorites, onadd, onshownow, ontogglefavorite }: Props = $props();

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

  function showNow(row: SearchRow) {
    onshownow(row);
    // Leave the box so Space and the arrows control the slides again.
    close();
  }

  function onKeydown(event: KeyboardEvent) {
    const row = rows[highlighted];
    switch (event.key) {
      case 'ArrowDown':
        event.preventDefault();
        highlighted = Math.min(highlighted + 1, rows.length - 1);
        break;
      case 'ArrowUp':
        event.preventDefault();
        highlighted = Math.max(highlighted - 1, 0);
        break;
      case 'Enter':
        event.preventDefault();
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
        {#if searching}{rows.length === 0 ? t('search.noResults') : t('search.resultCount', { n: rows.length })}{/if}
      </p>

      {#if searching && rows.length === 0}
        <p class="empty">{t('search.noResults')}</p>
      {/if}

      {#each groups as group (group.title)}
        {#if group.title}<p class="group">{group.title}</p>{/if}
        <ul>
          {#each group.rows as row (row.id)}
            {@const position = rows.indexOf(row)}
            {@const isFavorite = favorites.includes(row.id)}
            <li class:highlighted={position === highlighted}>
              <span class="text">
                <span class="title">
                  {#if row.n[0]}<span class="number">{localDigits(row.n[0])}</span>{/if}
                  {row.t}
                </span>
                <span class="roman">{row.tr}</span>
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

  .number {
    margin-right: var(--space-3);
    color: var(--text-muted);
    font-size: var(--text-secondary);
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
