<script lang="ts">
  // Quick search: type to find songs, then Add to list or Show now.
  // A Bible reference ("John 3:16") shows a passage row above the songs.
  // Keyboard: / focuses (handled by the page), ↑/↓ pick a row,
  // Enter adds, Shift+Enter shows now, Esc closes.
  // With an empty query it lists favourite and recent songs.
  // Task 2a-02: text that is not a reference also finds Bible verses by
  // their words, listed under the songs with the words marked.
  // Task 2b-01: with an empty box, every tag in use is a collection chip;
  // choosing one lists its songs, and typing then searches within it.
  import type { PassageHit } from '../lib/bible/reference';
  import type { VerseHit, VerseResults } from '../lib/bible/words';
  import { localDigits, t } from '../lib/i18n/i18n.svelte';
  import { search, type PreparedRow } from '../lib/songs/search';
  import { collections, inCollection, type ChurchTags, type Collection } from '../lib/songs/tags';
  import type { SearchRow } from '../lib/songs/types';

  interface Props {
    index: PreparedRow[];
    /** The church's own tags (task 2b-01); the songs' own tags are in the index. */
    churchTags: ChurchTags;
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
    /** Verses with the query's words (task 2a-02). May load the word index. */
    findVerses: (query: string) => Promise<VerseResults>;
    /** Typing started that may become a word search: the page starts loading the word index. */
    onverseshint: () => void;
    onaddverse: (hit: VerseHit) => void;
    onshowverse: (hit: VerseHit) => void;
    /** "Report missing song" with the search text (task 1b-09). */
    onreportmissing: (query: string) => Promise<'sent' | 'tooMany' | 'failed'>;
  }

  let {
    index,
    churchTags,
    recent,
    favorites,
    onadd,
    onshownow,
    ontogglefavorite,
    findPassage,
    onaddpassage,
    onshowpassage,
    onpassagehint,
    findVerses,
    onverseshint,
    onaddverse,
    onshowverse,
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

  // --- Collections (task 2b-01) ---
  const allCollections = $derived(collections(index.map((p) => p.row), churchTags));
  /** The collection chosen, or null. Searching then stays within it. */
  let collection = $state<Collection | null>(null);
  const scoped = $derived(collection ? index.filter((p) => inCollection(p.row, churchTags, collection!.key)) : index);

  function chooseCollection(chosen: Collection) {
    collection = chosen;
    highlighted = 0;
    input.focus();
  }

  function leaveCollection() {
    collection = null;
    input.focus();
  }

  /** Groups to show: search results, a collection's songs, or favourites and recent when empty. */
  const groups = $derived.by(() => {
    if (query.trim() !== '') return [{ title: collection?.name ?? null, rows: search(scoped, query) }];
    if (collection) return [{ title: collection.name, rows: scoped.map((p) => p.row) }];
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
  /** The passage row, when shown, is row 0; songs follow it, then verses. */
  const offset = $derived(passage ? 1 : 0);

  // --- Verses found by their words (task 2a-02) ---
  /** Word searches start at this many letters, so one or two keys do not search the whole Bible. */
  const VERSE_MIN = 3;
  /** Results for `verseQuery`; kept apart so a slow answer for older text is never shown. */
  let verses = $state.raw<VerseResults>({ hits: [], more: false });
  let verseQuery = $state('');
  const verseHits = $derived(verseQuery === query.trim() ? verses.hits : []);
  const total = $derived(rows.length + offset + verseHits.length);

  $effect(() => {
    if (passage) onpassagehint(passage);
  });

  // Search verses a moment after typing stops. A reference is not a word search.
  $effect(() => {
    const text = query.trim();
    // Loading the word index takes a moment the first time; start it while the operator types.
    if (text !== '' && !passage) onverseshint();
    if (passage || [...text].length < VERSE_MIN) {
      verses = { hits: [], more: false };
      verseQuery = '';
      return;
    }
    const timer = setTimeout(async () => {
      const found = await findVerses(text);
      // Only if the box still holds the same text.
      if (query.trim() === text) {
        verses = found;
        verseQuery = text;
      }
    }, 150);
    return () => clearTimeout(timer);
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
    collection = null;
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

  function addVerse(hit: VerseHit) {
    onaddverse(hit);
    query = '';
    input.focus();
  }

  function showVerse(hit: VerseHit) {
    onshowverse(hit);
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
        if (!row) {
          // Past the songs: a verse found by its words.
          const hit = verseHits[highlighted - offset - rows.length];
          if (!hit) return;
          if (event.shiftKey) showVerse(hit);
          else addVerse(hit);
          return;
        }
        if (event.shiftKey) showNow(row);
        else add(row);
        break;
      case 'Escape':
        event.preventDefault();
        close();
        break;
      case 'Backspace':
        // In an empty box, Backspace leaves the collection.
        if (query === '' && collection) {
          event.preventDefault();
          leaveCollection();
        }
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

      {#if collection}
        <!-- The collection being searched; × (or Backspace in an empty box) leaves it. -->
        <div class="in-collection">
          <span>{t('search.inCollection')}</span>
          <span class="collection-chip on"
            >{collection.name}
            <button
              type="button"
              class="leave"
              aria-label={t('search.leaveCollection', { name: collection.name })}
              title={t('search.leaveCollection', { name: collection.name })}
              onclick={leaveCollection}>×</button
            ></span
          >
        </div>
      {:else if !searching && allCollections.length > 0}
        <p class="group">{t('search.collections')}</p>
        <div class="collections">
          {#each allCollections as c (c.key)}
            <button type="button" class="collection-chip" onclick={() => chooseCollection(c)}
              >{c.name} <span class="n">{localDigits(c.count)}</span></button
            >
          {/each}
        </div>
      {/if}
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

      {#if searching && rows.length === 0 && !passage}
        <p class="empty">{t('search.noResults')}</p>
        <!-- A search that found verses was a Bible search, not a missing song. -->
        {#if !passage && verseHits.length === 0}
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

      {#if verseHits.length > 0}
        <p class="group">{t('search.verses')}</p>
        <ul>
          {#each verseHits as hit, i (hit.key)}
            {@const position = offset + rows.length + i}
            <li class:highlighted={position === highlighted} class="verse">
              <span class="text">
                <span class="title">{hit.title}</span>
                <span class="verse-text"
                  >{#each hit.pieces as piece, p (p)}{#if piece.mark}<mark>{piece.text}</mark>{:else}{piece.text}{/if}{/each}</span
                >
              </span>
              <button type="button" class="add" onclick={() => addVerse(hit)}>{t('search.add')}</button>
              <button type="button" class="show" onclick={() => showVerse(hit)}>{t('search.showNow')}</button>
            </li>
          {/each}
        </ul>
        {#if verses.more}<p class="empty">{t('search.versesMore', { n: localDigits(verseHits.length) })}</p>{/if}
      {/if}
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

  /* Collections (task 2b-01): one chip per tag in use. */
  .collections,
  .in-collection {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
    padding: 0 var(--space-3) var(--space-3);
  }

  .in-collection {
    color: var(--text-muted);
    font-size: var(--text-small);
  }

  .collection-chip {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    height: var(--control-sm);
    padding: 0 var(--space-3);
    background: var(--raised);
    color: var(--text);
    border: 1px solid var(--line);
    border-radius: 999px;
    font-size: var(--text-secondary);
    cursor: pointer;
  }

  .collection-chip:hover {
    border-color: var(--line-strong);
  }

  .collection-chip.on {
    padding-right: var(--space-1);
    border-color: var(--accent);
    color: var(--accent);
    cursor: default;
  }

  .collection-chip .n {
    color: var(--text-muted);
    font-size: var(--text-small);
  }

  .leave {
    height: 22px;
    min-width: 22px;
    padding: 0;
    background: transparent;
    color: inherit;
    border: 0;
    border-radius: 50%;
    cursor: pointer;
  }

  .leave:hover {
    background: var(--bg);
  }

  /* A verse found by words: the reference, then up to three lines of the verse. */
  li.verse {
    align-items: flex-start;
  }

  .verse-text {
    display: -webkit-box;
    -webkit-line-clamp: 3;
    line-clamp: 3;
    -webkit-box-orient: vertical;
    overflow: hidden;
    color: var(--text-muted);
    font-size: var(--text-secondary);
    line-height: var(--leading-line);
  }

  mark {
    background: none;
    color: var(--accent);
    font-weight: 700;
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
