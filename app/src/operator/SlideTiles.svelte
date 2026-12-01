<script lang="ts">
  // Text-first slide tiles. One click on a tile shows it immediately.
  // Used for songs (labelled by section) and Bible passages (by reference).
  import type { LiveController, LiveSlide } from './live.svelte';
  import { localDigits, t } from '../lib/i18n/i18n.svelte';

  interface Props {
    live: LiveController;
    /** The item open in the middle panel, and its slides. */
    itemKey: string;
    slides: LiveSlide[];
    /** The label on top of each tile, one per slide. */
    labels: string[];
  }

  let { live, itemKey, slides, labels }: Props = $props();

  /** Index of the live slide within these slides, or -1 if another item is live. */
  const liveIndex = $derived(live.itemKey === itemKey ? live.index : -1);

  let list: HTMLOListElement;

  // Keep the live tile visible when moving with the keyboard.
  $effect(() => {
    if (liveIndex < 0) return;
    const tile = list?.children[liveIndex] as HTMLElement | undefined;
    tile?.scrollIntoView({ block: 'nearest' });
  });
</script>

<ol class="tiles" bind:this={list}>
  {#each slides as slide, i (i)}
    {@const isLive = i === liveIndex}
    {@const isNext = liveIndex >= 0 && i === liveIndex + 1}
    <li>
      <button
        type="button"
        class="tile"
        class:live={isLive}
        class:next={isNext}
        aria-current={isLive ? 'true' : undefined}
        onclick={() => live.show(itemKey, slides, i)}
      >
        <span class="head">
          <span class="label">
            <span class="num">{localDigits(i + 1)}</span>
            <span class="section">{labels[i] ?? ''}</span>
          </span>
          {#if isLive}
            <span class="tag tag-live">{t('live.tagLive')}</span>
          {:else if isNext}
            <span class="tag tag-next">{t('live.tagNext')}</span>
          {/if}
        </span>
        {#each slide.lines as line, j (j)}
          <span class="line">{line}</span>
        {/each}
      </button>
    </li>
  {/each}
</ol>

<style>
  .tiles {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
    gap: var(--space-4);
  }

  .tile {
    width: 100%;
    height: 100%;
    min-height: 96px;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: var(--space-1);
    padding: var(--space-4);
    text-align: left;
    background: var(--panel);
    border: 2px solid var(--line);
    border-radius: var(--radius-lg);
    font-size: var(--text-tile);
    line-height: var(--leading-lyrics);
    cursor: pointer;
  }

  .tile:hover {
    border-color: var(--line-strong);
  }

  /* Live and next differ by label and border weight, not colour alone. */
  .tile.live {
    background: var(--raised);
    border-color: var(--accent);
    border-width: 3px;
    padding: calc(var(--space-4) - 1px);
  }

  .tile.next {
    border-color: var(--line-next);
    border-style: dashed;
  }

  .head {
    width: 100%;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-3);
  }

  .section,
  .tag {
    font-size: var(--text-label);
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
    line-height: var(--leading-line);
  }

  .section {
    color: var(--text-muted);
  }

  .label {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-width: 0;
  }

  /* The slide's number, so an operator can say "go to 4". */
  .num {
    flex: none;
    min-width: 20px;
    padding: 0 var(--space-1);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    color: var(--text-muted);
    font-size: var(--text-small);
    font-weight: 700;
    line-height: var(--leading-line);
    text-align: center;
  }

  .tag {
    padding: 0 var(--space-2);
    border-radius: var(--radius-sm);
    font-weight: 700;
  }

  .tag-live {
    background: var(--accent);
    color: var(--on-accent);
  }

  .tag-next {
    border: 1px solid var(--line-next);
    color: var(--text-muted);
  }
</style>
