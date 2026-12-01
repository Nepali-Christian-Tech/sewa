<script lang="ts">
  // Tags popover (task 2b-01), beside an open song's title. The song's own
  // tags come from the library and are set by editors, so they are only
  // shown here. The church's own tags can be added and removed; they stay
  // on this device (hard rule 4) and go in the full backup. Every tag is a
  // collection in the search box.
  import { localDigits, t } from '../lib/i18n/i18n.svelte';
  import { parseTags, tagKey } from '../lib/songs/tags';

  interface Props {
    /** The song's own tags (read only). */
    own: string[];
    /** The church's tags on this song. */
    church: string[];
    /** Tags already in use, for suggestions. */
    suggestions: string[];
    onchange: (church: string[]) => void;
  }

  let { own, church, suggestions, onchange }: Props = $props();

  let open = $state(false);
  let wrap: HTMLDivElement;
  let draft = $state('');
  /**
   * The church's tags the song does not have of its own. One it has since
   * gained from the library (an editor added it later) is not shown twice;
   * the next change here drops it from the stored list.
   */
  const mine = $derived.by(() => {
    const ownKeys = new Set(own.map(tagKey));
    return church.filter((c) => !ownKeys.has(tagKey(c)));
  });
  const count = $derived(own.length + mine.length);
  /** Suggestions the song does not have yet. */
  const offered = $derived.by(() => {
    const have = new Set([...own, ...mine].map(tagKey));
    return suggestions.filter((s) => !have.has(tagKey(s)));
  });

  /**
   * Back to the text box. A clicked button that then disables (Add, with
   * the box empty) or disappears (Undo, ×) would take focus out of the
   * popover, and that closes it.
   */
  function focusInput() {
    wrap.querySelector<HTMLInputElement>('#tag-input')?.focus();
  }

  function add(event?: SubmitEvent) {
    event?.preventDefault();
    const added = parseTags(draft);
    if (added.length > 0) onchange([...mine, ...added]);
    draft = '';
    focusInput();
  }

  /** Opening starts with an empty box: text left from last time is not added by mistake. */
  function toggle() {
    open = !open;
    if (open) {
      draft = '';
      removed = null;
    }
  }

  /** The tag just removed, for Undo (hard rule 6), and the tags before. */
  let removed = $state<{ tag: string; before: string[] } | null>(null);

  function remove(tag: string) {
    removed = { tag, before: [...mine] };
    onchange(mine.filter((c) => c !== tag));
    focusInput();
  }

  function undo() {
    if (!removed) return;
    focusInput();
    onchange(removed.before);
    removed = null;
  }

  function onFocusOut(event: FocusEvent) {
    if (!wrap.contains(event.relatedTarget as Node | null)) open = false;
  }

  function onKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape' && open) {
      event.preventDefault();
      event.stopPropagation();
      open = false;
      wrap.querySelector<HTMLButtonElement>('.tags-btn')?.focus();
    }
  }
</script>

<div class="wrap" bind:this={wrap} onfocusout={onFocusOut} onkeydown={onKeydown} role="presentation">
  <button type="button" class="tags-btn" aria-haspopup="true" aria-expanded={open} onclick={toggle}>
    {t('tags.button')}{#if count > 0}<span class="count">{localDigits(count)}</span>{/if}
  </button>
  {#if open}
    <div class="popover" role="group" aria-label={t('tags.button')}>
      {#if own.length > 0}
        <p class="label">{t('tags.fromLibrary')}</p>
        <ul class="chips">
          {#each own as tag (tag)}<li class="chip">{tag}</li>{/each}
        </ul>
      {/if}
      <p class="label">{t('tags.church')}</p>
      {#if mine.length > 0}
        <ul class="chips">
          {#each mine as tag (tag)}
            <li class="chip mine">
              {tag}
              <button
                type="button"
                class="remove"
                aria-label={t('tags.remove', { tag })}
                title={t('tags.remove', { tag })}
                onclick={() => remove(tag)}>×</button
              >
            </li>
          {/each}
        </ul>
      {:else}
        <p class="none">{t('tags.none')}</p>
      {/if}
      {#if removed}
        <p class="undo" role="status">
          {t('tags.removed', { tag: removed.tag })}
          <button type="button" class="link" onclick={undo}>{t('common.undo')}</button>
        </p>
      {/if}
      <form class="add" onsubmit={add}>
        <label class="visually-hidden" for="tag-input">{t('tags.add')}</label>
        <input id="tag-input" list="tag-suggestions" bind:value={draft} placeholder={t('tags.placeholder')} autocomplete="off" />
        <datalist id="tag-suggestions">
          {#each offered as s (s)}<option value={s}></option>{/each}
        </datalist>
        <button type="submit" disabled={draft.trim() === ''}>{t('tags.add')}</button>
      </form>
      <p class="hint">{t('tags.hint')}</p>
    </div>
  {/if}
</div>

<style>
  .wrap {
    position: relative;
  }

  button {
    height: var(--control-sm);
    padding: 0 var(--space-3);
    background: var(--raised);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    cursor: pointer;
    white-space: nowrap;
  }

  button:hover:not(:disabled) {
    border-color: var(--line-strong);
  }

  button:disabled {
    opacity: 0.45;
    cursor: default;
  }

  .tags-btn {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }

  .tags-btn[aria-expanded='true'] {
    border-color: var(--accent);
    color: var(--accent);
  }

  .count {
    min-width: 18px;
    padding: 0 5px;
    border-radius: 9px;
    background: var(--side);
    color: var(--text-muted);
    font-size: var(--text-small);
  }

  .popover {
    position: absolute;
    top: calc(100% + var(--space-2));
    right: 0;
    z-index: 15;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    width: 300px;
    padding: var(--space-6);
    background: var(--panel);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-lg);
    box-shadow: 0 12px 32px rgb(0 0 0 / 0.5);
  }

  .label {
    margin: 0;
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-2);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .chip {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    padding: var(--space-1) var(--space-3);
    border: 1px solid var(--line-strong);
    border-radius: 999px;
    font-size: var(--text-secondary);
  }

  .chip.mine {
    padding-right: var(--space-1);
    border-color: var(--accent);
  }

  .remove {
    height: 22px;
    min-width: 22px;
    padding: 0;
    border: 0;
    border-radius: 50%;
    background: transparent;
    color: var(--text-muted);
  }

  .remove:hover {
    color: var(--text);
    background: var(--raised);
  }

  .none,
  .hint {
    margin: 0;
    color: var(--text-muted);
    font-size: var(--text-small);
  }

  .undo {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0;
    color: var(--text-muted);
    font-size: var(--text-small);
  }

  .link {
    height: auto;
    padding: 0;
    background: none;
    border: 0;
    color: var(--accent);
    font-weight: 600;
    text-decoration: underline;
  }

  .add {
    display: flex;
    gap: var(--space-2);
  }

  .add input {
    flex: 1;
    min-width: 0;
    height: var(--control-sm);
    padding: 0 var(--space-3);
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
  }
</style>
