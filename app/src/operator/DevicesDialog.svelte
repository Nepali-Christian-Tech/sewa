<script lang="ts">
  // "Other screens and phones" (task 1c-02): start or stop the relay room,
  // see its codes, the connection, and how many devices are joined.
  // Screens join by link or QR code (task 1c-03); 1c-04 adds the phone remote.
  import { tick } from 'svelte';
  import { localDigits, t, type MessageKey } from '../lib/i18n/i18n.svelte';
  import type { DevicesController, DevicesStatus } from './devices.svelte';
  import type { LiveController } from './live.svelte';
  import { displayLink, followLink, joinLink, remoteLink, spacedCode, stageLink } from '../lib/live/codes';
  import { openStage } from './status';
  import QrCode from '../lib/qr/QrCode.svelte';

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

  const spaced = spacedCode;
  const screenLink = $derived(devices.keys ? displayLink(location.href, devices.keys.displayCode) : '');
  const stageScreenLink = $derived(devices.keys ? stageLink(location.href, devices.keys.displayCode) : '');
  let stageBlocked = $state(false);
  // Follow along on phones (task 2d-03).
  const followCode = $derived(devices.keys?.followCode ?? null);
  const congregationLink = $derived(followCode ? followLink(location.href, followCode) : '');
  const qrShown = $derived(live.followQr !== null);
  function toggleQr() {
    live.setFollowQr(qrShown || !followCode ? null : { link: congregationLink, code: spaced(followCode) });
  }
  const phoneLink = $derived(devices.keys ? remoteLink(location.href, devices.keys.remoteCode) : '');
  let copied = $state(false);

  async function copyLink() {
    try {
      await navigator.clipboard.writeText(screenLink);
      copied = true;
    } catch {
      dialog.querySelector<HTMLInputElement>('#display-link')?.select();
    }
  }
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
        <div class="qr"><QrCode text={screenLink} label={t('devices.qrLabel')} /></div>
      </div>
      <div>
        <p class="label">{t('devices.remoteCode')}</p>
        <p class="code" data-code="remote">{spaced(devices.keys.remoteCode)}</p>
        <div class="qr"><QrCode text={phoneLink} label={t('devices.remoteQrLabel')} /></div>
        <p class="note">{t('devices.remoteWarning')}</p>
      </div>
    </div>
    <label class="label" for="display-link">{t('devices.displayLink')}</label>
    <div class="row">
      <input id="display-link" readonly value={screenLink} onfocus={(e) => e.currentTarget.select()} />
      <button type="button" onclick={copyLink}>{copied ? t('devices.copied') : t('devices.copy')}</button>
    </div>
    <p class="note">{t('devices.joinHint', { link: joinLink(location.href) })}</p>
    <label class="label" for="remote-link">{t('devices.remoteLink')}</label>
    <div class="row">
      <input id="remote-link" readonly value={phoneLink} onfocus={(e) => e.currentTarget.select()} />
    </div>
    {#if followCode}
      <!-- The congregation's phones (task 2d-03): view only, words only. -->
      <div class="follow">
        <div class="qr"><QrCode text={congregationLink} label={t('devices.followQrLabel')} size={120} /></div>
        <div>
          <p class="label">{t('devices.followCode')}</p>
          <p class="code" data-code="follow">{spaced(followCode)}</p>
          <p class="note">{t('devices.followHint')}</p>
          <p class="counts">{t('devices.followers', { n: localDigits(live.followers) })}</p>
          <button type="button" aria-pressed={qrShown} onclick={toggleQr}
            >{qrShown ? t('devices.hideFollowQr') : t('devices.showFollowQr')}</button
          >
        </div>
      </div>
    {/if}
    <label class="label" for="stage-link">{t('devices.stageLink')}</label>
    <div class="row">
      <input id="stage-link" readonly value={stageScreenLink} onfocus={(e) => e.currentTarget.select()} />
    </div>
    <p class="counts">
      {t('devices.counts', {
        displays: localDigits(live.deviceCounts.display),
        stages: localDigits(live.deviceCounts.stage),
        remotes: localDigits(live.deviceCounts.remote),
      })}
      {#if live.directCount > 0}· {t('devices.direct', { n: localDigits(live.directCount) })}{/if}
    </p>
  {/if}

  <!-- A stage screen on this laptop needs no codes or network (task 2c-02). -->
  <p class="note">
    {t('devices.stageHint')}
    <button type="button" onclick={() => (stageBlocked = !openStage())}>{t('devices.openStage')}</button>
  </p>
  {#if stageBlocked}<p class="status problem" role="alert">{t('devices.stageBlocked')}</p>{/if}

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
    max-height: calc(100vh - 32px);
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

  .follow {
    display: flex;
    gap: var(--space-6);
    align-items: flex-start;
    margin: 0 0 var(--space-4);
    padding-top: var(--space-4);
    border-top: 1px solid var(--line);
  }

  .follow .counts {
    margin: var(--space-2) 0;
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

  .qr {
    margin-top: var(--space-3);
  }

  .row {
    display: flex;
    gap: var(--space-3);
  }

  .row input {
    flex: 1;
    min-width: 0;
    height: var(--control-md);
    padding: 0 var(--space-3);
    background: var(--bg);
    color: var(--text);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    font: inherit;
  }

  label.label {
    display: block;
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
