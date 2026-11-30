<script lang="ts">
  // The missing-song log (task 1b-09), for admins: searches people reported
  // with no result, most asked for first. "Add this song" starts a new song
  // with the search as its title; "Dismiss" hides it until asked again.
  import { onMount } from 'svelte';
  import { localDigits, t } from '../lib/i18n/i18n.svelte';
  import type { ApiClient, MissingSearch } from '../lib/api/client';
  import { errorText, shortDate } from './errors';

  interface Props {
    api: ApiClient;
  }

  let { api }: Props = $props();

  let rows = $state.raw<MissingSearch[] | null>(null);
  let problem = $state<string | null>(null);

  onMount(() => void load());

  async function load() {
    const result = await api.listMissing();
    if (result.ok) rows = result.data;
    else problem = errorText(result);
  }

  async function dismiss(row: MissingSearch) {
    const result = await api.dismissMissing(row.query);
    if (!result.ok) {
      problem = errorText(result);
      return;
    }
    rows = (rows ?? []).filter((r) => r.query !== row.query);
  }
</script>

<section class="card" aria-labelledby="missing-heading">
  <h1 id="missing-heading">{t('admin.tabMissing')}</h1>
  <p class="note">{t('admin.missingIntro')}</p>
  {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
  {#if rows === null}
    <p class="note">{t('editor.checking')}</p>
  {:else if rows.length === 0}
    <p class="note">{t('admin.missingNone')}</p>
  {:else}
    <ul>
      {#each rows as row (row.query)}
        <li>
          <span class="query">{row.query}</span>
          <span class="meta">
            {t('admin.missingCount', { n: localDigits(row.count), date: shortDate(row.lastSeenAt) })}
          </span>
          <span class="spacer"></span>
          <a href={`#song/new?title=${encodeURIComponent(row.query)}`}>{t('admin.missingNew')}</a>
          <button type="button" class="secondary" onclick={() => dismiss(row)}>{t('admin.missingDismiss')}</button>
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }

  li {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    flex-wrap: wrap;
    padding: var(--space-3) 0;
    border-bottom: 1px solid var(--line);
  }

  .query {
    font-weight: 700;
  }

  .meta {
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  .spacer {
    flex: 1;
  }

  a {
    color: var(--accent);
    font-weight: 700;
  }

  .secondary {
    background: var(--raised);
    color: var(--text);
    border: 1px solid var(--line-strong);
  }
</style>
