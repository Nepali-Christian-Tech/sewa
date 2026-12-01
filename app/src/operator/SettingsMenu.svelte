<script lang="ts">
  // Settings menu in the top bar (docs/DESIGN.md section 2), in four groups
  // with icons (task 1d-03): appearance, this service, songs, help. The
  // toggles show their state with aria-checked so screen readers announce
  // on or off, and look like switches.
  import { t } from '../lib/i18n/i18n.svelte';
  import Icon from '../lib/icons/Icon.svelte';

  interface Props {
    light: boolean;
    focus: boolean;
    ontheme: () => void;
    onfocus: () => void;
    onlanguage: () => void;
    onshortcuts: () => void;
    onpreflight: () => void;
    /** Other screens and phones (task 1c-02). */
    ondevices: () => void;
    /** The browser offers to install the app (Chrome, Edge). */
    canInstall: boolean;
    oninstall: () => void;
    /** Show only the icon on the button (narrow windows, task 1d-04). */
    compact?: boolean;
  }

  let {
    light,
    focus,
    ontheme,
    onfocus,
    onlanguage,
    onshortcuts,
    onpreflight,
    ondevices,
    canInstall,
    oninstall,
    compact = false,
  }: Props = $props();

  let open = $state(false);
  let wrap: HTMLDivElement;

  function choose(action: () => void) {
    action();
    open = false;
  }

  function onFocusOut(event: FocusEvent) {
    if (!wrap.contains(event.relatedTarget as Node | null)) open = false;
  }

  function onKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape' && open) {
      event.preventDefault();
      event.stopPropagation();
      open = false;
      wrap.querySelector<HTMLButtonElement>('.menu-btn')?.focus();
    }
  }
</script>

<div class="wrap" bind:this={wrap} onfocusout={onFocusOut} onkeydown={onKeydown} role="presentation">
  <button
    type="button"
    class="menu-btn"
    class:compact
    aria-haspopup="true"
    aria-expanded={open}
    aria-label={compact ? t('settings.button') : undefined}
    title={compact ? t('settings.button') : undefined}
    onclick={() => (open = !open)}
  >
    <Icon name="settings" size={16} />
    {#if !compact}<span>{t('settings.button')}</span>{/if}
  </button>
  {#if open}
    <div class="menu" role="menu">
      <div role="group" aria-labelledby="settings-look">
        <p class="group-label" id="settings-look">{t('settings.groupLook')}</p>
        <button type="button" role="menuitemcheckbox" aria-checked={light} onclick={() => choose(ontheme)}>
          <Icon name="sun" /><span class="text">{t('settings.lightTheme')}</span>
          <span class="switch" class:on={light} aria-hidden="true"></span>
        </button>
        <button type="button" role="menuitemcheckbox" aria-checked={focus} onclick={() => choose(onfocus)}>
          <Icon name="focus" /><span class="text">{t('settings.focusMode')}</span>
          <span class="switch" class:on={focus} aria-hidden="true"></span>
        </button>
        <button type="button" role="menuitem" onclick={() => choose(onlanguage)}>
          <Icon name="globe" /><span class="text" lang={t('settings.otherLanguageCode')}
            >{t('settings.switchLanguage')}</span
          >
        </button>
      </div>

      <div role="group" aria-labelledby="settings-service">
        <p class="group-label" id="settings-service">{t('settings.groupService')}</p>
        <button type="button" role="menuitem" onclick={() => choose(ondevices)}>
          <Icon name="phone" /><span class="text">{t('devices.menu')}</span>
        </button>
        <button type="button" role="menuitem" onclick={() => choose(onpreflight)}>
          <Icon name="checklist" /><span class="text">{t('settings.preflight')}</span>
        </button>
      </div>

      <!-- Links open a new tab, so the service on this screen keeps running;
           songs saved there appear in search here at once (BroadcastChannel). -->
      <div role="group" aria-labelledby="settings-songs">
        <p class="group-label" id="settings-songs">{t('settings.groupSongs')}</p>
        <a role="menuitem" href="editor.html#device" target="_blank" rel="noopener" onclick={() => (open = false)}>
          <Icon name="music" /><span class="text">{t('settings.deviceSongs')}</span>
        </a>
        <a role="menuitem" href="editor.html#export" target="_blank" rel="noopener" onclick={() => (open = false)}>
          <Icon name="download" /><span class="text">{t('export.link')}</span>
        </a>
        <a role="menuitem" href="editor.html" target="_blank" rel="noopener" onclick={() => (open = false)}>
          <Icon name="user" /><span class="text">{t('settings.editorLogin')}</span>
        </a>
      </div>

      <div role="group" aria-labelledby="settings-help">
        <p class="group-label" id="settings-help">{t('settings.groupHelp')}</p>
        <a role="menuitem" href="info.html#help" target="_blank" rel="noopener" onclick={() => (open = false)}>
          <Icon name="help" /><span class="text">{t('settings.help')}</span>
        </a>
        <button type="button" role="menuitem" onclick={() => choose(onshortcuts)}>
          <Icon name="keyboard" /><span class="text">{t('settings.shortcuts')}</span>
          <kbd>?</kbd>
        </button>
        {#if canInstall}
          <button type="button" role="menuitem" onclick={() => choose(oninstall)}>
            <Icon name="install" /><span class="text">{t('settings.install')}</span>
          </button>
        {/if}
      </div>
    </div>
  {/if}
</div>

<style>
  .wrap {
    position: relative;
  }

  .menu-btn {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    height: var(--control-sm);
    padding: 0 var(--space-3);
    background: var(--raised);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    cursor: pointer;
    white-space: nowrap;
  }

  .menu-btn.compact {
    width: var(--control-sm);
    padding: 0;
    justify-content: center;
  }

  .menu-btn[aria-expanded='true'] {
    border-color: var(--accent);
  }

  .menu {
    position: absolute;
    top: calc(100% + var(--space-2));
    right: 0;
    z-index: 30;
    display: flex;
    flex-direction: column;
    width: max-content;
    min-width: 260px;
    max-width: min(340px, calc(100vw - 24px));
    max-height: calc(100vh - var(--topbar-height) - 16px);
    overflow-y: auto;
    padding: var(--space-2);
    background: var(--panel);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-lg);
    box-shadow: 0 12px 32px rgb(0 0 0 / 0.35);
  }

  [role='group'] {
    display: flex;
    flex-direction: column;
  }

  [role='group'] + [role='group'] {
    margin-top: var(--space-2);
    padding-top: var(--space-2);
    border-top: 1px solid var(--line);
  }

  .group-label {
    margin: 0;
    padding: var(--space-1) var(--space-4) 2px;
    font-size: var(--text-small);
    color: var(--text-muted);
  }

  .menu a {
    color: inherit;
    text-decoration: none;
  }

  .menu a,
  .menu button {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    min-height: var(--control-md);
    padding: 0 var(--space-4);
    background: none;
    border: 0;
    border-radius: var(--radius-sm);
    text-align: left;
    cursor: pointer;
  }

  .menu a :global(.icon),
  .menu button :global(.icon) {
    color: var(--text-muted);
  }

  .menu a:hover,
  .menu a:focus-visible,
  .menu button:hover,
  .menu button:focus-visible {
    background: var(--raised);
  }

  .text {
    flex: 1;
  }

  /* An on/off switch: the knob moves right and the track turns amber. */
  .switch {
    flex: none;
    position: relative;
    width: 32px;
    height: 18px;
    background: var(--line-strong);
    border-radius: 999px;
  }

  .switch::after {
    content: '';
    position: absolute;
    top: 2px;
    left: 2px;
    width: 14px;
    height: 14px;
    background: var(--text);
    border-radius: 50%;
  }

  .switch.on {
    background: var(--accent);
  }

  .switch.on::after {
    left: 16px;
    background: var(--on-accent);
  }

  kbd {
    padding: 0 var(--space-1);
    border: 1px solid var(--line-strong);
    border-radius: 4px;
    font-family: inherit;
    font-size: var(--text-small);
    color: var(--text-muted);
  }
</style>
