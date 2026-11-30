<script lang="ts">
  // "Jump to" chips: one per section, each showing its shortcut key.
  import type { Slide } from '../lib/lyrics';
  import type { LiveController } from './live.svelte';
  import { jumpTarget, matchName, sectionChips } from './jump';
  import { sectionTitle } from './sectionTitle';
  import { t } from '../lib/i18n/i18n.svelte';

  interface Props {
    live: LiveController;
    itemKey: string;
    slides: Slide[];
  }

  let { live, itemKey, slides }: Props = $props();

  const liveIndex = $derived(live.itemKey === itemKey ? live.index : -1);
  const chips = $derived(sectionChips(slides));
  const currentSection = $derived(slides[liveIndex]?.sectionName);

  function jump(name: string) {
    const target = jumpTarget(slides, liveIndex, matchName(name));
    if (target !== null) live.show(itemKey, slides, target);
  }
</script>

{#if chips.length > 0}
  <nav class="chips" aria-label={t('operator.jumpTo')}>
    <span class="label">{t('operator.jumpTo')}</span>
    {#each chips as chip (chip.name)}
      <button
        type="button"
        class="chip"
        class:current={chip.name === currentSection}
        onclick={() => jump(chip.name)}
      >
        {sectionTitle(chip.name, chip.label)}
        {#if chip.key}<kbd>{chip.key}</kbd>{/if}
      </button>
    {/each}
  </nav>
{/if}

<style>
  .chips {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
  }

  .label {
    font-size: var(--text-label);
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
    color: var(--text-muted);
  }

  .chip {
    display: inline-flex;
    align-items: center;
    gap: var(--space-3);
    height: var(--control-sm);
    padding: 0 var(--space-3);
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    font-size: var(--text-secondary);
    cursor: pointer;
  }

  .chip:hover {
    border-color: var(--line-strong);
  }

  .chip.current {
    border-color: var(--accent);
  }

  kbd {
    min-width: 18px;
    padding: 0 var(--space-1);
    border: 1px solid var(--line-strong);
    border-radius: 4px;
    font-family: inherit;
    font-size: var(--text-label);
    color: var(--text-muted);
    text-align: center;
  }
</style>
