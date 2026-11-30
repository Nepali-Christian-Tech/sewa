<script lang="ts">
  // "Paste and clean up" (task 1b-05): paste lyrics from anywhere; they are
  // tidied, converted from Preeti if needed, and a written-out chorus is
  // turned into labels and a song order.
  import { tick } from 'svelte';
  import { localDigits, t } from '../lib/i18n/i18n.svelte';
  import type { Cleaned, LyricsEngine } from '../lib/lyrics';

  interface Props {
    engine: LyricsEngine;
    lang: string;
    /** The lyrics box already has text, which this will replace. */
    replacing: boolean;
    onuse: (cleaned: Cleaned) => void;
  }

  let { engine, lang, replacing, onuse }: Props = $props();

  let dialog: HTMLDialogElement;
  let text = $state('');
  let preeti = $state(false);
  /** The user changed the Preeti box by hand: stop guessing for them. */
  let preetiChosen = $state(false);

  // Tick "Convert from Preeti" by itself when the pasted text looks like it.
  $effect(() => {
    const looks = engine.looksLikePreeti(text);
    if (!preetiChosen) preeti = looks;
  });

  const result = $derived.by(() => {
    if (text.trim() === '') return null;
    const unicode = preeti ? engine.preetiToUnicode(text) : text;
    return engine.cleanup(unicode, lang);
  });

  export async function open() {
    text = '';
    preeti = false;
    preetiChosen = false;
    dialog.showModal();
    await tick();
    dialog.querySelector('textarea')?.focus();
  }

  function use() {
    if (!result) return;
    onuse(result);
    dialog.close();
  }
</script>

<dialog bind:this={dialog} aria-labelledby="paste-title">
  <h2 id="paste-title">{t('tools.pasteTitle')}</h2>
  <p class="note">{t('tools.pasteIntro')}</p>
  <label class="visually-hidden" for="paste-text">{t('tools.pasteTitle')}</label>
  <textarea id="paste-text" bind:value={text} spellcheck="false"></textarea>
  <label class="check">
    <input type="checkbox" bind:checked={preeti} onchange={() => (preetiChosen = true)} />
    {t('tools.fromPreeti')}
  </label>
  {#if result}
    <p class="note" role="status">
      {result.chorusFound ? t('tools.chorusFound', { n: localDigits(result.order.length) }) : t('tools.noChorus')}
    </p>
    <pre class="result">{result.text}</pre>
  {/if}
  {#if replacing}<p class="note">{t('tools.replaces')}</p>{/if}
  <div class="actions">
    <button type="button" onclick={() => dialog.close()}>{t('common.cancel')}</button>
    <button type="button" class="primary" disabled={!result} onclick={use}>{t('tools.use')}</button>
  </div>
</dialog>

<style>
  dialog {
    width: min(720px, calc(100vw - 32px));
    max-height: calc(100vh - 48px);
    padding: var(--space-8);
    background: var(--panel);
    color: var(--text);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-lg);
  }

  dialog::backdrop {
    background: rgb(0 0 0 / 0.6);
  }

  h2 {
    margin: 0 0 var(--space-2);
    font-size: var(--text-title);
  }

  textarea,
  .result {
    width: 100%;
    height: 180px;
    padding: var(--space-3);
    background: var(--bg);
    color: var(--text);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    font: inherit;
    line-height: var(--leading-line);
  }

  .result {
    overflow: auto;
    white-space: pre-wrap;
    margin: 0;
  }

  .check {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    margin: var(--space-3) 0;
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-3);
    margin-top: var(--space-4);
  }

  button {
    height: var(--control-md);
    padding: 0 var(--space-6);
    background: var(--raised);
    color: var(--text);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    font-weight: 700;
    cursor: pointer;
  }

  .primary {
    background: var(--accent);
    color: var(--on-accent);
    border-color: var(--accent);
  }

  button:disabled {
    opacity: 0.45;
  }
</style>
