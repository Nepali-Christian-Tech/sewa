<script lang="ts">
  // A short message the operator types: the notice over the slide, and the
  // message to the stage screens only (task 2c-02). Shows what is out now,
  // with Change and Remove, or a field to write one.
  import { t } from '../lib/i18n/i18n.svelte';

  interface Props {
    /** The input's id; also used for the label. */
    id: string;
    /** The message out now, or null. */
    current: string | null;
    /** Button that opens the field, the placeholder, and the send button. */
    addLabel: string;
    placeholder: string;
    sendLabel: string;
    /** Read before the message by screen readers: where it is showing. */
    nowLabel: string;
    /** Send the message, or null to remove it. */
    onset: (text: string | null) => void;
  }

  let { id, current, addLabel, placeholder, sendLabel, nowLabel, onset }: Props = $props();

  let open = $state(false);
  let draft = $state('');
  let input = $state<HTMLInputElement>();

  function openField() {
    open = true;
    draft = current ?? '';
    // Wait for the input to appear, then focus it.
    queueMicrotask(() => input?.focus());
  }

  function send(event: SubmitEvent) {
    event.preventDefault();
    onset(draft);
    open = false;
  }

  function remove() {
    onset(null);
    draft = '';
    open = false;
  }

  function onkeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      event.preventDefault();
      open = false;
    }
  }
</script>

{#if current && !open}
  <p class="now"><span class="visually-hidden">{nowLabel}</span>{current}</p>
  <div class="actions">
    <button type="button" class="small" onclick={openField}>{t('message.edit')}</button>
    <button type="button" class="small" onclick={remove}>{t('message.remove')}</button>
  </div>
{:else if open}
  <form class="form" onsubmit={send}>
    <label class="visually-hidden" for={id}>{t('message.label')}</label>
    <input {id} bind:this={input} bind:value={draft} maxlength="120" autocomplete="off" {placeholder} {onkeydown} />
    <div class="actions">
      <button type="submit" class="small primary" disabled={draft.trim() === ''}>{sendLabel}</button>
      <button type="button" class="small" onclick={() => (open = false)}>{t('common.cancel')}</button>
    </div>
  </form>
{:else}
  <button type="button" class="small" onclick={openField}>{addLabel}</button>
{/if}

<style>
  .now {
    margin: 0;
    padding: var(--space-3);
    background: var(--raised);
    border-left: 3px solid var(--accent);
    border-radius: var(--radius-sm);
    font-size: var(--text-secondary);
    overflow-wrap: anywhere;
  }

  .form {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .form input {
    height: var(--control-md);
    padding: 0 var(--space-3);
    background: var(--bg);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
  }

  .actions {
    display: flex;
    gap: var(--space-3);
  }

  .small {
    align-self: flex-start;
    height: var(--control-sm);
    padding: 0 var(--space-4);
    background: var(--raised);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    font-size: var(--text-secondary);
    cursor: pointer;
  }

  .small.primary {
    background: var(--accent);
    color: var(--on-accent);
    border-color: var(--accent);
    font-weight: 700;
  }
</style>
