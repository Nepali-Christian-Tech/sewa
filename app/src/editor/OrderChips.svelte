<script lang="ts">
  // Song order (docs/DESIGN.md section 4): the sections in the order they
  // are sung. Add a section with its button; move or remove each chip.
  // Empty means "as written". All by keyboard as well as mouse.
  import { t } from '../lib/i18n/i18n.svelte';
  import { sectionTitle } from '../operator/sectionTitle';
  import { addToOrder, moveInOrder, removeFromOrder } from './songForm';

  interface Props {
    order: string[];
    /** The song's sections, as the parser found them. */
    sections: { name: string; label: string | null }[];
  }

  let { order = $bindable(), sections }: Props = $props();

  const titleOf = (name: string) => {
    const section = sections.find((s) => s.name === name);
    return section ? sectionTitle(section.name, section.label) : name;
  };
</script>

<div class="order" role="group" aria-labelledby="order-label">
  <span id="order-label" class="label">{t('songEditor.order')}</span>

  {#if order.length === 0}
    <p class="note">{t('songEditor.orderAsWritten')}</p>
  {:else}
    <ol class="chips">
      {#each order as name, i (`${i}-${name}`)}
        <li class="chip" class:missing={!sections.some((s) => s.name === name)}>
          <span>{titleOf(name)}</span>
          <button type="button" aria-label={t('songEditor.moveLeft', { name: titleOf(name) })} disabled={i === 0} onclick={() => (order = moveInOrder(order, i, -1))}>‹</button>
          <button
            type="button"
            aria-label={t('songEditor.moveRight', { name: titleOf(name) })}
            disabled={i === order.length - 1}
            onclick={() => (order = moveInOrder(order, i, 1))}>›</button
          >
          <button type="button" aria-label={t('songEditor.removeChip', { name: titleOf(name) })} onclick={() => (order = removeFromOrder(order, i))}>×</button>
        </li>
      {/each}
    </ol>
  {/if}

  {#if sections.length > 0}
  <div class="add">
    <span class="note small">{t('songEditor.addSection')}</span>
    {#each sections as section (section.name)}
      <button type="button" class="add-btn" onclick={() => (order = addToOrder(order, section.name))}>
        + {sectionTitle(section.name, section.label)}
      </button>
    {/each}
    {#if order.length > 0}
      <button type="button" class="add-btn" onclick={() => (order = [])}>{t('songEditor.orderClear')}</button>
    {/if}
  </div>
  {/if}
</div>

<style>
  .order {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .label {
    font-size: var(--text-label);
    font-weight: 600;
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
    color: var(--text-muted);
  }

  .chips {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
  }

  .chip {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    padding: 0 0 0 var(--space-3);
    background: var(--raised);
    border: 1px solid var(--line-strong);
    border-radius: 999px;
    font-size: var(--text-secondary);
  }

  .chip.missing {
    border-color: var(--danger);
  }

  .chip button {
    width: 26px;
    height: 26px;
    background: none;
    border: 0;
    border-radius: 50%;
    color: var(--text-muted);
    cursor: pointer;
  }

  .chip button:hover:not(:disabled) {
    background: var(--line);
    color: var(--text);
  }

  .chip button:disabled {
    opacity: 0.3;
    cursor: default;
  }

  .add {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }

  .add-btn {
    height: var(--control-sm);
    padding: 0 var(--space-3);
    background: none;
    border: 1px dashed var(--line-strong);
    border-radius: 999px;
    color: var(--text);
    font-size: var(--text-secondary);
    cursor: pointer;
  }

  .note {
    margin: 0;
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  .note.small {
    font-size: var(--text-small);
  }
</style>
