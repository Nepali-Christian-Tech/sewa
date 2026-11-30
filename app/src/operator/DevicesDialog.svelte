<script lang="ts">
  // "Other screens and phones" (task 1c-02): start or stop the relay room,
  // see its codes, the connection, and how many devices are joined.
  // Task 1c-03 adds links and QR codes; 1c-04 the phone remote page.
  import { tick } from 'svelte';
  import { localDigits, t, type MessageKey } from '../lib/i18n/i18n.svelte';
  import type { DevicesController, DevicesStatus } from './devices.svelte';
  import type { LiveController } from './live.svelte';

  interface Props {
    devices: DevicesController;
    live: LiveController;
  }

  let { devices, live }: Props = $props();

  let dialog: HTMLDialogElement;

  const STATUS: Partial<Record<DevicesStatus, MessageKey>> = {
    open: 'devices.statusOpen',
    connecting: 'devices.statusConnecting',
    reconnecting: 'devices.statusReconnecting',
    ended: 'devices.statusEnded',
    replaced: 'devices.statusReplaced',
    failed: 'devices.failed',
    tooMany: 'devices.tooMany',
  };
  const statusKey = $derived(STATUS[devices.status]);
  const problem = $derived(['failed', 'tooMany', 'reconnecting', 'ended', 'replaced'].includes(devices.status));

  export async function open() {
    dialog.showModal();
    await tick();
    dialog.querySelector<HTMLButtonElement>('button.primary, button')?.focus();
  }

  function stop() {
    if (window.confirm(t('devices.stopConfirm'))) void devices.stop();
  }

  /** "ABC123" → "ABC 123": easier to read out and type. */
  const spaced = (code: string) => `${code.slice(0, 3)} ${code.slice(3)}`;
</script>

<dialog bind:this={dialog} aria-labelledby="devices-title">
  <h2 id="devices-title">{t('devices.title')}</h2>
  <p class="note">{t('devices.intro')}</p>

  {#if statusKey}
    <p class="status" class:problem role="status">{t(statusKey)}</p>
  {/if}

  {#if devices.keys}
    <div class="codes">
      <div>
        <p class="label">{t('devices.displayCode')}</p>
        <p class="code" data-code="display">{spaced(devices.keys.displayCode)}</p>
      </div>
      <div>
        <p class="label">{t('devices.remoteCode')}</p>
        <p class="code" data-code="remote">{spaced(devices.keys.remoteCode)}</p>
        <p class="note">{t('devices.remoteWarning')}</p>
      </div>
    </div>
    <p class="counts">
      {t('devices.counts', {
        displays: localDigits(live.deviceCounts.display),
        remotes: localDigits(live.deviceCounts.remote),
      })}
    </p>
  {/if}

  <div class="actions">
    <button type="button" onclick={() => dialog.close()}>{t('common.close')}</button>
    {#if devices.keys}
      <button type="button" class="danger" onclick={stop}>{t('devices.stop')}</button>
    {:else}
      <button
        type="button"
        class="primary"
        disabled={devices.status === 'starting'}
        onclick={() => void devices.start()}
        >{devices.status === 'starting' ? t('devices.starting') : t('devices.start')}</button
      >
    {/if}
  </div>
</dialog>

<style>
  dialog {
    width: min(560px, calc(100vw - 32px));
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
    margin: 0 0 var(--space-3);
    font-size: var(--text-title);
  }

  .note {
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  .status {
    font-weight: 600;
  }

  .status.problem {
    color: var(--danger);
  }

  .codes {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-6);
    margin: var(--space-4) 0;
  }

  @media (max-width: 520px) {
    .codes {
      grid-template-columns: 1fr;
    }
  }

  .label {
    margin: 0 0 var(--space-2);
    font-size: var(--text-secondary);
    font-weight: 600;
  }

  .code {
    margin: 0;
    font-size: 28px;
    font-weight: 700;
    letter-spacing: 0.08em;
    font-variant-numeric: tabular-nums;
    color: var(--accent);
  }

  .counts {
    font-weight: 600;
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

  .danger {
    color: var(--danger);
  }

  button:disabled {
    opacity: 0.45;
  }
</style>
