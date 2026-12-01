<script lang="ts">
  // The main keys, shown in the footer while it has nothing else to say
  // (task 1d-02). The footer belongs to status and the undo toast
  // (docs/DESIGN.md section 2), so App hides this strip whenever one shows.
  import { t, type MessageKey } from '../lib/i18n/i18n.svelte';

  interface Props {
    /** Opens the full list of shortcuts (the ? dialog). */
    onhelp: () => void;
  }

  let { onhelp }: Props = $props();

  // Key names are printed on the keys themselves, so they are not translated.
  // The same keys as keys.ts; the ? dialog lists the rest.
  const KEYS: { keys: string[]; action: MessageKey }[] = [
    { keys: ['Space', '→'], action: 'operator.next' },
    { keys: ['←'], action: 'operator.back' },
    { keys: ['T'], action: 'live.clear' },
    { keys: ['B'], action: 'live.black' },
    { keys: ['/'], action: 'shortcuts.search' },
  ];
</script>

<div class="strip" role="note" aria-label={t('shortcuts.title')}>
  {#each KEYS as row (row.action)}
    <span class="pair">
      {#each row.keys as key (key)}<kbd>{key}</kbd>{/each}
      <span>{t(row.action)}</span>
    </span>
  {/each}
  <button type="button" class="all" onclick={onhelp}>
    <kbd>?</kbd>
    <span>{t('strip.all')}</span>
  </button>
</div>

<style>
  .strip {
    display: flex;
    align-items: center;
    gap: var(--space-7);
    min-width: 0;
    margin-right: auto;
    overflow: hidden;
    color: var(--text-muted);
    font-size: var(--text-small);
    white-space: nowrap;
  }

  .pair,
  .all {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }

  .all {
    height: 26px;
    padding: 0 var(--space-3);
    background: transparent;
    color: var(--text-muted);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    font: inherit;
    cursor: pointer;
  }

  .all:hover {
    color: var(--text);
    border-color: var(--line-strong);
  }

  kbd {
    min-width: 18px;
    padding: 0 var(--space-1);
    border: 1px solid var(--line-strong);
    border-radius: 4px;
    font-family: inherit;
    font-size: var(--text-small);
    line-height: 1.5;
    text-align: center;
    color: var(--text);
  }
</style>
