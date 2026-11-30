<script lang="ts">
  // "Up next" strip at the bottom of the middle panel.
  import { t } from '../lib/i18n/i18n.svelte';

  interface Props {
    /** Title of the next item, or null at the end of the list. */
    nextTitle: string | null;
    ongonext: () => void;
  }

  let { nextTitle, ongonext }: Props = $props();
</script>

<div class="up-next">
  <span class="label">{t('upNext.label')}</span>
  {#if nextTitle}
    <span class="title">{nextTitle}</span>
    <button type="button" onclick={ongonext}>{t('upNext.go')} →</button>
  {:else}
    <span class="title end">{t('upNext.end')}</span>
  {/if}
</div>

<style>
  .up-next {
    position: sticky;
    bottom: 0;
    display: flex;
    align-items: center;
    gap: var(--space-4);
    margin-top: auto;
    padding: var(--space-3) var(--space-4);
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
  }

  .label {
    font-size: var(--text-label);
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
    color: var(--text-muted);
  }

  .title {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .title.end {
    color: var(--text-muted);
  }

  button {
    height: var(--control-sm);
    padding: 0 var(--space-4);
    background: var(--raised);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    cursor: pointer;
    white-space: nowrap;
  }
</style>
