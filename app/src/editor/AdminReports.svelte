<script lang="ts">
  // Reports of mistakes (task 1b-09), for admins: open ones first, with a
  // link to the song and "Mark resolved".
  import { onMount } from 'svelte';
  import { localDigits, t } from '../lib/i18n/i18n.svelte';
  import type { ApiClient, Report } from '../lib/api/client';
  import { errorText, shortDate } from './errors';

  interface Props {
    api: ApiClient;
  }

  let { api }: Props = $props();

  let reports = $state.raw<Report[] | null>(null);
  let problem = $state<string | null>(null);
  let busy = $state<number | null>(null);

  onMount(() => void load());

  async function load() {
    const result = await api.listReports();
    if (result.ok) reports = result.data;
    else problem = errorText(result);
  }

  async function resolve(report: Report) {
    busy = report.id;
    const result = await api.resolveReport(report.id);
    busy = null;
    if (!result.ok) {
      problem = errorText(result);
      return;
    }
    await load();
  }
</script>

<section class="card" aria-labelledby="reports-heading">
  <h1 id="reports-heading">{t('admin.tabReports')}</h1>
  {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
  {#if reports === null}
    <p class="note">{t('editor.checking')}</p>
  {:else if reports.length === 0}
    <p class="note">{t('admin.reportsNone')}</p>
  {:else}
    <ul>
      {#each reports as report (report.id)}
        <li class:resolved={report.resolvedAt !== null}>
          <div class="head">
            {#if report.songTitle}
              <a href={`#song/${report.songId}`}>{report.songTitle}</a>
            {:else}
              <span>{t('admin.reportSongGone', { id: report.songId })}</span>
            {/if}
            {#if report.songVersion}<span class="meta">{t('admin.reportVersion', { n: localDigits(report.songVersion) })}</span>{/if}
            <span class="meta">{shortDate(report.createdAt)}</span>
            <span class="spacer"></span>
            {#if report.resolvedAt}
              <span class="meta">{t('admin.reportResolved', { date: shortDate(report.resolvedAt) })}</span>
            {:else}
              <span class="open">{t('admin.reportOpen')}</span>
              <button type="button" disabled={busy === report.id} onclick={() => resolve(report)}
                >{t('admin.reportResolve')}</button
              >
            {/if}
          </div>
          <p class="text">{report.note}</p>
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
    padding: var(--space-4) 0;
    border-bottom: 1px solid var(--line);
  }

  li.resolved {
    opacity: 0.7;
  }

  .head {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    flex-wrap: wrap;
  }

  .head a {
    color: var(--accent);
    font-weight: 700;
  }

  .meta {
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  .open {
    color: var(--accent);
    font-weight: 700;
    font-size: var(--text-secondary);
  }

  .spacer {
    flex: 1;
  }

  .text {
    margin: var(--space-2) 0 0;
    white-space: pre-wrap;
  }
</style>
