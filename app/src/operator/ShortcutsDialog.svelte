<script lang="ts">
  // Keyboard shortcut help (docs/DESIGN.md section 6), opened with ? or
  // from the Settings menu. A real <dialog>: Esc closes it and focus
  // returns to where it was.
  import { t, type MessageKey } from '../lib/i18n/i18n.svelte';

  let dialog: HTMLDialogElement;

  // Key names are printed on the keys themselves, so they are not translated.
  const ROWS: { keys: string[]; action: MessageKey }[] = [
    { keys: ['Space', '→', '↓', 'PgDn'], action: 'shortcuts.next' },
    { keys: ['←', '↑', 'PgUp'], action: 'shortcuts.back' },
    { keys: ['1 … 9'], action: 'shortcuts.jumpVerse' },
    { keys: ['C'], action: 'shortcuts.chorus' },
    { keys: ['R'], action: 'shortcuts.bridge' },
    { keys: ['T'], action: 'shortcuts.clear' },
    { keys: ['B'], action: 'shortcuts.black' },
    { keys: ['/'], action: 'shortcuts.search' },
    { keys: ['Enter'], action: 'shortcuts.add' },
    { keys: ['Shift', 'Enter'], action: 'shortcuts.showNow' },
    { keys: ['Ctrl', 'Z'], action: 'shortcuts.undo' },
    { keys: ['F'], action: 'shortcuts.fullscreen' },
    { keys: ['?'], action: 'shortcuts.help' },
    { keys: ['Esc'], action: 'shortcuts.close' },
  ];

  export function open() {
    if (!dialog.open) dialog.showModal();
  }
</script>

<dialog bind:this={dialog} aria-labelledby="shortcuts-title">
  <h2 id="shortcuts-title">{t('shortcuts.title')}</h2>
  <table>
    <tbody>
      {#each ROWS as row (row.action)}
        <tr>
          <td class="keys">
            {#each row.keys as key, i (i)}<kbd>{key}</kbd>{/each}
          </td>
          <td>{t(row.action)}</td>
        </tr>
      {/each}
    </tbody>
  </table>
  <p class="note">{t('shortcuts.note')}</p>
  <form method="dialog">
    <button type="submit">{t('common.close')}</button>
  </form>
</dialog>

<style>
  dialog {
    width: min(520px, calc(100vw - 32px));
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
    margin: 0 0 var(--space-6);
    font-size: var(--text-title);
  }

  table {
    width: 100%;
    border-collapse: collapse;
  }

  td {
    padding: var(--space-2) 0;
    border-bottom: 1px solid var(--line);
    vertical-align: top;
  }

  .keys {
    width: 45%;
    padding-right: var(--space-4);
  }

  kbd {
    display: inline-block;
    margin: 0 var(--space-1) var(--space-1) 0;
    padding: 0 var(--space-2);
    border: 1px solid var(--line-strong);
    border-radius: 4px;
    font-family: inherit;
    font-size: var(--text-small);
  }

  .note {
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  form {
    display: flex;
    justify-content: flex-end;
  }

  button {
    height: var(--control-md);
    padding: 0 var(--space-6);
    background: var(--accent);
    color: var(--on-accent);
    border: 0;
    border-radius: var(--radius-sm);
    font-weight: 700;
    cursor: pointer;
  }
</style>
