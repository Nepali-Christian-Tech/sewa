<script lang="ts">
  // Lyric sheets (task 2b-03). On screen: a toolbar with two choices and
  // Print, above the sheets as they will print. On paper (or PDF, from the
  // browser's own Print): the sheets only, black on white, A4. Each song
  // stays on one page where it fits; "each song on a new page" forces it.
  import { onMount } from 'svelte';
  import { localDigits, t } from '../lib/i18n/i18n.svelte';
  import { loadPrintJob } from '../lib/print/job';
  import { chordPieces } from '../lib/lyrics/chordPieces';
  import type { PrintJob } from '../lib/print/sheet';

  let job = $state.raw<PrintJob | null>(null);
  let missing = $state(false);
  /** Write a section sung again out in full, not just its label. */
  let repeatsInFull = $state(false);
  /** Start every sheet on a new page. */
  let newPages = $state(false);
  /** Chords above the words (task 2c-01), offered when a song has them. */
  let showChords = $state(true);
  const hasChords = $derived(
    job?.sheets.some((s) => s.kind === 'song' && s.blocks.some((b) => b.chords.some((c) => c !== null))) ?? false,
  );

  onMount(async () => {
    const id = /#job=([a-z0-9]+)/.exec(location.hash)?.[1];
    job = id ? await loadPrintJob(id) : null;
    missing = job === null;
    if (job) document.title = job.title;
  });
</script>

<div class="toolbar">
  <span class="name">{job?.title ?? t('print.title')}</span>
  {#if job}
    <span class="count">{t('print.count', { n: localDigits(job.sheets.length) })}</span>
    <label><input type="checkbox" bind:checked={repeatsInFull} /> {t('print.repeatsInFull')}</label>
    <label><input type="checkbox" bind:checked={newPages} /> {t('print.newPages')}</label>
    {#if hasChords}<label><input type="checkbox" bind:checked={showChords} /> {t('print.chords')}</label>{/if}
    <button type="button" onclick={() => window.print()}>{t('print.print')}</button>
  {/if}
</div>

{#if missing}
  <p class="note" role="alert">{t('print.missing')}</p>
{:else if !job}
  <p class="note" role="status">{t('print.loading')}</p>
{:else}
  <main class:new-pages={newPages}>
    {#each job.sheets as sheet, i (i)}
      <article class="sheet">
        {#if sheet.kind === 'song'}
          <h1>
            {#if sheet.number}<span class="number">{sheet.number}</span>{/if}
            {sheet.title}
            {#if showChords && sheet.key}<span class="key">{sheet.key}</span>{/if}
          </h1>
          {#each sheet.blocks as block, b (b)}
            <section class="block">
              {#if block.again && !repeatsInFull}
                <p class="label again">{block.label} <span>({t('print.again')})</span></p>
              {:else}
                <p class="label">{block.label}</p>
                {#each block.stanzas as stanza, s (s)}
                  {@const chords = showChords ? block.chords[s] : null}
                  <p class="stanza" class:with-chords={chords !== null}>
                    {#each stanza as line, l (l)}
                      {#if chords}
                        <!-- Each chord above the letters it starts on (task 2c-01). -->
                        <span class="line"
                          >{#each chordPieces(line, chords[l]) as piece, p (p)}<span class="piece"
                              ><span class="chord">{piece.chord ?? ''}</span><span class="words">{piece.text}</span></span
                            >{/each}</span
                        >
                      {:else}
                        <span class="line">{line}</span>
                      {/if}
                    {/each}
                  </p>
                {/each}
              {/if}
            </section>
          {/each}
          {#if sheet.authors.length > 0 || sheet.copyright}
            <footer>
              {[sheet.authors.join(', '), sheet.copyright].filter(Boolean).join(' · ')}
            </footer>
          {/if}
        {:else}
          <h1>{sheet.title}</h1>
          <p class="verses">
            {#each sheet.verses as verse (verse.number)}<span class="verse"><sup>{verse.number}</sup> {verse.text}</span>
            {/each}
          </p>
        {/if}
      </article>
    {/each}
  </main>
{/if}

<style>
  /* The sheets look like paper on screen too, whatever the app's theme. */
  :global(body) {
    background: #e9ebef;
    color: #111;
  }

  .toolbar {
    position: sticky;
    top: 0;
    z-index: 1;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-4) var(--space-6);
    padding: var(--space-4) var(--space-6);
    background: #fff;
    border-bottom: 1px solid #d3d9e0;
    font-size: var(--text-secondary);
  }

  .name {
    font-weight: 700;
  }

  .count {
    color: #4c5562;
  }

  label {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    cursor: pointer;
  }

  button {
    margin-left: auto;
    height: var(--control-md);
    padding: 0 var(--space-6);
    background: #965300;
    color: #fff;
    border: 0;
    border-radius: var(--radius-sm);
    font-weight: 700;
    cursor: pointer;
  }

  .note {
    padding: var(--space-8);
    color: #4c5562;
  }

  main {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: var(--space-6);
    padding: var(--space-6);
  }

  /* About an A4 page on screen. */
  .sheet {
    width: min(210mm, 100%);
    box-sizing: border-box;
    padding: 16mm 18mm;
    background: #fff;
    box-shadow: 0 1px 4px rgb(0 0 0 / 0.15);
  }

  h1 {
    margin: 0 0 6mm;
    font-size: 18pt;
    line-height: 1.4;
  }

  .number {
    margin-right: 3mm;
    color: #4c5562;
    font-weight: 600;
  }

  .block {
    margin-bottom: 4mm;
    /* A section is not split across pages. */
    break-inside: avoid;
  }

  .label {
    margin: 0 0 1mm;
    color: #4c5562;
    font-size: 10pt;
    font-weight: 700;
  }

  .label.again span {
    font-weight: 400;
  }

  .stanza {
    margin: 0 0 3mm;
    font-size: 13pt;
    /* Devanagari needs the room, so matras are not clipped (docs/DESIGN.md). */
    line-height: 1.8;
  }

  .line {
    display: block;
  }

  .key {
    margin-left: 3mm;
    padding: 0 2mm;
    border: 1px solid #aab3bf;
    border-radius: 2mm;
    color: #4c5562;
    font-size: 11pt;
    font-weight: 600;
    vertical-align: middle;
  }

  /* Chords above their letters: each piece is a chord over its words. */
  .with-chords .line {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
  }

  .piece {
    display: inline-flex;
    flex-direction: column;
    white-space: pre;
  }

  .chord {
    min-height: 1.2em;
    padding-right: 1.5mm;
    color: #965300;
    font-size: 10pt;
    font-weight: 700;
    line-height: 1.2;
  }

  .verses {
    margin: 0;
    font-size: 13pt;
    line-height: 1.8;
  }

  sup {
    color: #4c5562;
    font-size: 8pt;
  }

  /* A space between one verse's end and the next verse's number. */
  .verse + .verse {
    margin-left: 0.4em;
  }

  footer {
    margin-top: 6mm;
    padding-top: 2mm;
    border-top: 1px solid #d3d9e0;
    color: #4c5562;
    font-size: 9pt;
  }

  @page {
    size: A4;
    margin: 14mm 16mm;
  }

  @media print {
    :global(body) {
      background: #fff;
    }

    .toolbar {
      display: none;
    }

    main {
      display: block;
      padding: 0;
    }

    /* The page margins come from @page. */
    .sheet {
      width: auto;
      padding: 0;
      box-shadow: none;
      /* One song on one page where it fits. */
      break-inside: avoid;
      margin-bottom: 10mm;
    }

    .new-pages .sheet + .sheet {
      break-before: page;
    }
  }
</style>
