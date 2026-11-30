<script lang="ts">
  // Left panel: the songs added for this service. Minimal for now (in
  // memory, no reorder or remove); task 1a-06 adds saving, reordering,
  // remove with undo, and multiple lists.
  import { t } from '../lib/i18n/i18n.svelte';
  import type { ListItem } from './listItem';

  interface Props {
    items: ListItem[];
    selectedKey: string | null;
    liveKey: string | null;
    onselect: (item: ListItem) => void;
  }

  let { items, selectedKey, liveKey, onselect }: Props = $props();
</script>

<nav class="list" aria-labelledby="list-heading">
  <h2 id="list-heading">{t('list.heading')}</h2>
  {#if items.length === 0}
    <p class="empty">{t('list.empty')}</p>
  {:else}
    <ol>
      {#each items as item (item.key)}
        <li>
          <button
            type="button"
            class:selected={item.key === selectedKey}
            aria-current={item.key === selectedKey ? 'true' : undefined}
            onclick={() => onselect(item)}
          >
            <span class="icon" aria-hidden="true">♪</span>
            <span class="title">{item.title}</span>
            {#if item.key === liveKey}<span class="live-dot" title={t('live.tagLive')}></span>{/if}
          </button>
        </li>
      {/each}
    </ol>
  {/if}
</nav>

<style>
  .list {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    padding: var(--space-6) var(--space-4);
    background: var(--side);
    border-right: 1px solid var(--line);
    overflow-y: auto;
  }

  h2 {
    margin: 0 var(--space-3);
    font-size: var(--text-label);
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
    color: var(--text-muted);
    font-weight: 600;
  }

  .empty {
    margin: 0 var(--space-3);
    font-size: var(--text-secondary);
    color: var(--text-muted);
  }

  ol {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: var(--space-1);
  }

  button {
    width: 100%;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3);
    background: transparent;
    border: 1px solid transparent;
    border-left: 3px solid transparent;
    border-radius: var(--radius-md);
    text-align: left;
    cursor: pointer;
  }

  button:hover {
    background: var(--panel);
  }

  button.selected {
    background: var(--raised);
    border-left-color: var(--accent);
  }

  .icon {
    color: var(--text-muted);
  }

  .title {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .live-dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--accent);
  }
</style>
