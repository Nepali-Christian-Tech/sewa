<script lang="ts">
  // Every song on the server, drafts included, newest change first.
  import { onMount } from 'svelte';
  import { localDigits, t, type MessageKey } from '../lib/i18n/i18n.svelte';
  import type { ApiClient, SongStatus, SongSummary } from '../lib/api/client';
  import { looseDevanagari, looseRoman } from '../lib/songs/normalize';
  import { errorText, shortDate } from './errors';

  interface Props {
    api: ApiClient;
  }

  let { api }: Props = $props();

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
</script>

<section class="card" aria-labelledby="songs-title">
  <div class="head">
    <h1 id="songs-title">{t('songs.title')}</h1>
    <a class="new" href="#song/new">+ {t('songs.new')}</a>
  </div>
  <label class="visually-hidden" for="song-filter">{t('songs.filter')}</label>
  <input id="song-filter" type="search" placeholder={t('songs.filter')} bind:value={filter} autocomplete="off" />

  {#if problem}
    <p class="problem" role="alert">{problem}</p>
  {:else if songs === null}
    <p class="note">{t('editor.checking')}</p>
  {:else if shown.length === 0}
    <p class="note">{songs.length === 0 ? t('songs.none') : t('songs.noMatch')}</p>
  {:else}
    <ul>
      {#each shown as song (song.id)}
        <li>
          <a href={`#song/${song.id}`}>
            {#if song.number}<span class="number">{localDigits(song.number)}</span>{/if}
            <span class="title">{song.title}</span>
            <span class="status status-{song.status}">{t(STATUS_KEYS[song.status])}</span>
            {#if song.pending}<span class="status pending">{t('songs.statusPending')}</span>{/if}
            <span class="date">{shortDate(song.updatedAt)}</span>
          </a>
        </li>
      {/each}
    </ul>
  {/if}
</section>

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

  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }

  li a {
    display: grid;
    grid-template-columns: 3em 1fr auto 7em;
    align-items: center;
    gap: var(--space-4);
    padding: var(--space-3) var(--space-2);
    border-bottom: 1px solid var(--line);
    color: var(--text);
    text-decoration: none;
  }

  li a:hover,
  li a:focus-visible {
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

  .status {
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
</style>
