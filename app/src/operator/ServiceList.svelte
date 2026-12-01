<script lang="ts">
  // Left panel: the service list. Pick, create, rename, copy, or delete a
  // list; open, reorder (drag or menu), or remove items. Every change is
  // saved at once by the ListsController.
  import { localDigits, t } from '../lib/i18n/i18n.svelte';
  import type { ListItem } from '../lib/lists/types';
  import { displayDate } from '../lib/dates/displayDate';
  import type { ListsController } from './lists.svelte';

  interface Props {
    lists: ListsController;
    /** Display title of an item: song title or Bible reference. */
    titleOf: (item: ListItem) => string;
    selectedItemId: string | null;
    liveItemId: string | null;
    doneItemIds: Set<string>;
    onopen: (itemId: string) => void;
    onfocussearch: () => void;
    /** "Share list…" (task 1c-01). */
    onshare: () => void;
    /** Lyric sheets (task 2b-03): these items, or the whole list for null. */
    onprint: (itemIds: string[] | null) => void;
  }

  let { lists, titleOf, selectedItemId, liveItemId, doneItemIds, onopen, onfocussearch, onshare, onprint }: Props = $props();

  const list = $derived(lists.current);

  // --- List menu (new, rename, copy, delete) ---
  let listMenuOpen = $state(false);
  let renaming = $state(false);
  let renameValue = $state('');
  let renameInput = $state<HTMLInputElement>();
  let confirmDialog: HTMLDialogElement;

  function startRename() {
    listMenuOpen = false;
    renameValue = list?.title ?? '';
    renaming = true;
    // Focus after Svelte has put the input on the page.
    queueMicrotask(() => renameInput?.select());
  }

  function finishRename(save: boolean) {
    // Enter removes the input, which also fires blur: handle only once.
    if (!renaming) return;
    if (save) lists.rename(renameValue);
    renaming = false;
  }

  function askDelete() {
    listMenuOpen = false;
    // Esc closes a dialog without changing returnValue, so clear the answer
    // left from last time; otherwise Esc after an earlier "delete" deletes.
    confirmDialog.returnValue = '';
    confirmDialog.showModal();
  }

  function onConfirmClose() {
    if (confirmDialog.returnValue === 'delete' && list) void lists.remove(list.id, t('list.defaultTitle'));
  }

  // --- Item menu and drag to reorder ---
  let openMenuFor = $state<string | null>(null);
  let dragFrom = $state<number | null>(null);
  let dropAt = $state<number | null>(null);

  function remove(itemId: string, title: string) {
    openMenuFor = null;
    lists.removeItem(itemId, t('list.removed', { title }));
  }

  function move(from: number, to: number) {
    openMenuFor = null;
    lists.move(from, to);
  }

  function onDrop(to: number) {
    if (dragFrom !== null) lists.move(dragFrom, to);
    dragFrom = null;
    dropAt = null;
  }

  /** Esc closes whichever menu is open. */
  function onKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape' && (openMenuFor || listMenuOpen)) {
      openMenuFor = null;
      listMenuOpen = false;
      event.stopPropagation();
    }
  }

</script>

<svelte:window onkeydown={onKeydown} />

<nav class="panel" aria-labelledby="list-heading">
  <h2 id="list-heading" class="visually-hidden">{t('list.heading')}</h2>

  <div class="switcher">
    {#if renaming}
      <label class="visually-hidden" for="list-rename">{t('list.rename')}</label>
      <input
        id="list-rename"
        bind:this={renameInput}
        bind:value={renameValue}
        onkeydown={(e) => {
          if (e.key === 'Enter') finishRename(true);
          if (e.key === 'Escape') {
            e.stopPropagation();
            finishRename(false);
          }
        }}
        onblur={() => finishRename(true)}
      />
    {:else}
      <label class="visually-hidden" for="list-select">{t('list.choose')}</label>
      <select id="list-select" value={lists.currentId} onchange={(e) => lists.select(e.currentTarget.value)}>
        {#each lists.sorted as l (l.id)}
          <option value={l.id}>{l.title} · {displayDate(l.date)}</option>
        {/each}
      </select>
    {/if}

    <div class="menu-wrap">
      <button
        type="button"
        class="icon-btn"
        aria-haspopup="true"
        aria-expanded={listMenuOpen}
        aria-label={t('list.actions')}
        title={t('list.actions')}
        onclick={() => (listMenuOpen = !listMenuOpen)}>⋯</button
      >
      {#if listMenuOpen}
        <div class="menu">
          <button type="button" onclick={() => { listMenuOpen = false; lists.create(t('list.defaultTitle')); }}>
            {t('list.new')}
          </button>
          <button type="button" onclick={startRename}>{t('list.rename')}</button>
          <button
            type="button"
            onclick={() => {
              listMenuOpen = false;
              onshare();
            }}>{t('share.menu')}</button
          >
          <button type="button" onclick={() => { listMenuOpen = false; lists.copyCurrent((title) => t('list.copyTitle', { title })); }}>{t('list.copy')}</button>
          <button
            type="button"
            onclick={() => {
              listMenuOpen = false;
              onprint(null);
            }}>{t('print.list')}</button
          >
          <button type="button" class="danger" onclick={askDelete}>{t('list.delete')}</button>
        </div>
      {/if}
    </div>
  </div>

  {#if list && list.items.length === 0}
    <p class="empty">{t('list.empty')}</p>
  {:else if list}
    <ol class="items">
      {#each list.items as item, index (item.id)}
        {@const title = titleOf(item)}
        {@const isDone = doneItemIds.has(item.id) && item.id !== liveItemId}
        <li
          class:drop-before={dropAt === index && dragFrom !== null && dragFrom > index}
          class:drop-after={dropAt === index && dragFrom !== null && dragFrom < index}
          draggable="true"
          ondragstart={(e) => {
            dragFrom = index;
            e.dataTransfer?.setData('text/plain', item.id);
          }}
          ondragover={(e) => {
            e.preventDefault();
            dropAt = index;
          }}
          ondragleave={() => (dropAt = dropAt === index ? null : dropAt)}
          ondrop={(e) => {
            e.preventDefault();
            onDrop(index);
          }}
          ondragend={() => {
            dragFrom = null;
            dropAt = null;
          }}
        >
          <button
            type="button"
            class="item"
            class:current={item.id === selectedItemId}
            class:done={isDone}
            aria-current={item.id === selectedItemId ? 'true' : undefined}
            onclick={() => onopen(item.id)}
          >
            <span class="icon" aria-hidden="true">{isDone ? '✓' : item.type === 'bible' ? '✝' : '♪'}</span>
            <span class="title">{title}</span>
            {#if isDone}<span class="visually-hidden">{t('list.done')}</span>{/if}
            {#if item.id === liveItemId}<span class="live-dot" title={t('live.tagLive')}></span>{/if}
          </button>

          <div class="menu-wrap item-menu" class:open={openMenuFor === item.id}>
            <button
              type="button"
              class="icon-btn"
              aria-haspopup="true"
              aria-expanded={openMenuFor === item.id}
              aria-label={t('list.itemActions', { title })}
              title={t('list.itemActions', { title })}
              onclick={() => (openMenuFor = openMenuFor === item.id ? null : item.id)}>⋯</button
            >
            {#if openMenuFor === item.id}
              <div class="menu">
                <button type="button" disabled={index === 0} onclick={() => move(index, index - 1)}>
                  {t('list.moveUp')}
                </button>
                <button type="button" disabled={index === list.items.length - 1} onclick={() => move(index, index + 1)}>
                  {t('list.moveDown')}
                </button>
                <button
                  type="button"
                  onclick={() => {
                    openMenuFor = null;
                    onprint([item.id]);
                  }}>{t('print.item')}</button
                >
                <button type="button" class="danger" onclick={() => remove(item.id, title)}>{t('list.remove')}</button>
              </div>
            {/if}
          </div>
        </li>
      {/each}
    </ol>
  {/if}

  <button type="button" class="add" onclick={onfocussearch}>+ {t('list.addSong')}</button>
</nav>

<dialog bind:this={confirmDialog} onclose={onConfirmClose} aria-labelledby="delete-title">
  <form method="dialog">
    <h2 id="delete-title">{t('list.deleteTitle', { title: list?.title ?? '' })}</h2>
    <p>{t('list.deleteBody')}</p>
    <div class="dialog-buttons">
      <!-- Cancel first and focused, so Enter on an accidental open does not delete.
           autofocus is how MDN recommends choosing the first focus in a <dialog>. -->
      <!-- svelte-ignore a11y_autofocus -->
      <button type="submit" value="cancel" autofocus>{t('common.cancel')}</button>
      <button type="submit" value="delete" class="danger-solid">{t('list.delete')}</button>
    </div>
  </form>
</dialog>

<style>
  .panel {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    padding: var(--space-6) var(--space-4);
    background: var(--side);
    border-right: 1px solid var(--line);
    overflow-y: auto;
  }

  .switcher {
    display: flex;
    gap: var(--space-2);
  }

  select,
  #list-rename {
    flex: 1;
    min-width: 0;
    height: var(--control-md);
    padding: 0 var(--space-3);
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
  }

  .menu-wrap {
    position: relative;
  }

  .icon-btn {
    width: var(--control-md);
    height: var(--control-md);
    background: var(--raised);
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
    cursor: pointer;
    font-size: 16px;
    line-height: 1;
  }

  .menu {
    position: absolute;
    right: 0;
    top: calc(100% + var(--space-1));
    z-index: 10;
    min-width: 170px;
    display: flex;
    flex-direction: column;
    padding: var(--space-2);
    background: var(--panel);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-md);
    box-shadow: 0 8px 24px rgb(0 0 0 / 0.5);
  }

  .menu button {
    padding: var(--space-3);
    background: transparent;
    border: 0;
    border-radius: var(--radius-sm);
    text-align: left;
    cursor: pointer;
  }

  .menu button:hover:not(:disabled) {
    background: var(--raised);
  }

  .menu button:disabled {
    opacity: 0.4;
    cursor: default;
  }

  .danger {
    color: var(--danger);
  }

  .empty {
    margin: 0 var(--space-3);
    font-size: var(--text-secondary);
    color: var(--text-muted);
  }

  .items {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: var(--space-1);
  }

  li {
    position: relative;
    display: flex;
    align-items: center;
    border-top: 2px solid transparent;
    border-bottom: 2px solid transparent;
  }

  li.drop-before {
    border-top-color: var(--accent);
  }

  li.drop-after {
    border-bottom-color: var(--accent);
  }

  .item {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    padding: var(--space-3);
    padding-right: calc(var(--control-sm) + var(--space-3));
    background: transparent;
    border: 1px solid transparent;
    border-left: 3px solid transparent;
    border-radius: var(--radius-md);
    text-align: left;
    cursor: pointer;
  }

  .item:hover {
    background: var(--panel);
  }

  /* Current item: raised background and an accent border (DESIGN.md). */
  .item.current {
    background: var(--raised);
    border-left-color: var(--accent);
  }

  /* Finished items: dimmed, with a check mark. */
  .item.done {
    color: var(--text-dim);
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

  /* Item menu button: shown on hover or keyboard focus, always on touch. */
  .item-menu {
    position: absolute;
    right: var(--space-1);
    opacity: 0;
  }

  .item-menu .icon-btn {
    width: var(--control-sm);
    height: var(--control-sm);
  }

  li:hover .item-menu,
  li:focus-within .item-menu,
  .item-menu.open {
    opacity: 1;
  }

  @media (hover: none) {
    .item-menu {
      opacity: 1;
    }
  }

  .add {
    align-self: flex-start;
    padding: var(--space-2) var(--space-3);
    background: transparent;
    border: 1px dashed var(--line-strong);
    border-radius: var(--radius-md);
    color: var(--text-muted);
    cursor: pointer;
  }

  .add:hover {
    color: var(--text);
  }

  dialog {
    max-width: 380px;
    padding: var(--space-8);
    background: var(--panel);
    color: var(--text);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-lg);
  }

  dialog::backdrop {
    background: rgb(0 0 0 / 0.6);
  }

  dialog h2 {
    margin: 0 0 var(--space-4);
    font-size: 17px;
  }

  dialog p {
    margin: 0 0 var(--space-7);
    color: var(--text-muted);
  }

  .dialog-buttons {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-4);
  }

  .dialog-buttons button {
    height: var(--control-md);
    padding: 0 var(--space-6);
    background: var(--raised);
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
    cursor: pointer;
  }

  .danger-solid {
    background: var(--danger-strong) !important;
    border-color: var(--danger-strong) !important;
    color: #fff;
  }
</style>
