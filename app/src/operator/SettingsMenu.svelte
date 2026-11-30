<script lang="ts">
  // Settings menu in the top bar (docs/DESIGN.md section 2): light theme,
  // Focus mode, language, keyboard shortcuts. The toggles show their state
  // with aria-checked so screen readers announce on or off.
  import { t } from '../lib/i18n/i18n.svelte';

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
  }

  let { light, focus, ontheme, onfocus, onlanguage, onshortcuts, onpreflight, ondevices, canInstall, oninstall }: Props =
    $props();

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
  <button type="button" class="menu-btn" aria-haspopup="true" aria-expanded={open} onclick={() => (open = !open)}>
    {t('settings.button')}
  </button>
  {#if open}
    <div class="menu" role="menu">
      <button type="button" role="menuitemcheckbox" aria-checked={light} onclick={() => choose(ontheme)}>
        <span class="check" aria-hidden="true">{light ? '✓' : ''}</span>{t('settings.lightTheme')}
      </button>
      <button type="button" role="menuitemcheckbox" aria-checked={focus} onclick={() => choose(onfocus)}>
        <span class="check" aria-hidden="true">{focus ? '✓' : ''}</span>{t('settings.focusMode')}
      </button>
      <button type="button" role="menuitem" lang={t('settings.otherLanguageCode')} onclick={() => choose(onlanguage)}>
        <span class="check" aria-hidden="true"></span>{t('settings.switchLanguage')}
      </button>
      <button type="button" role="menuitem" onclick={() => choose(ondevices)}>
        <span class="check" aria-hidden="true"></span>{t('devices.menu')}
      </button>
      <button type="button" role="menuitem" onclick={() => choose(onpreflight)}>
        <span class="check" aria-hidden="true"></span>{t('settings.preflight')}
      </button>
      {#if canInstall}
        <button type="button" role="menuitem" onclick={() => choose(oninstall)}>
          <span class="check" aria-hidden="true"></span>{t('settings.install')}
        </button>
      {/if}
      <a role="menuitem" href="info.html#help" target="_blank" rel="noopener" onclick={() => (open = false)}>
        <span class="check" aria-hidden="true"></span>{t('settings.help')}
      </a>
      <a role="menuitem" href="editor.html" target="_blank" rel="noopener" onclick={() => (open = false)}>
        <span class="check" aria-hidden="true"></span>{t('settings.editorLogin')}
      </a>
      <!-- A new tab, so the service on this screen keeps running; songs saved
           there appear in search here at once (BroadcastChannel). -->
      <a role="menuitem" href="editor.html#device" target="_blank" rel="noopener" onclick={() => (open = false)}>
        <span class="check" aria-hidden="true"></span>{t('settings.deviceSongs')}
      </a>
      <a role="menuitem" href="editor.html#export" target="_blank" rel="noopener" onclick={() => (open = false)}>
        <span class="check" aria-hidden="true"></span>{t('export.link')}
      </a>
      <button type="button" role="menuitem" onclick={() => choose(onshortcuts)}>
        <span class="check" aria-hidden="true"></span>{t('settings.shortcuts')} <kbd>?</kbd>
      </button>
    </div>
  {/if}
</div>

<style>
  .wrap {
    position: relative;
  }

  .menu-btn {
    height: var(--control-sm);
    padding: 0 var(--space-3);
    background: var(--raised);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    cursor: pointer;
    white-space: nowrap;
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
    min-width: 240px;
    padding: var(--space-2);
    background: var(--panel);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-lg);
    box-shadow: 0 12px 32px rgb(0 0 0 / 0.35);
  }

  .menu a {
    color: inherit;
    text-decoration: none;
  }

  .menu a,
  .menu button {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-height: var(--control-md);
    padding: 0 var(--space-4);
    background: none;
    border: 0;
    border-radius: var(--radius-sm);
    text-align: left;
    cursor: pointer;
  }

  .menu a:hover,
  .menu a:focus-visible,
  .menu button:hover,
  .menu button:focus-visible {
    background: var(--raised);
  }

  .check {
    width: 1em;
    color: var(--accent);
    font-weight: 700;
  }

  kbd {
    margin-left: auto;
    padding: 0 var(--space-1);
    border: 1px solid var(--line-strong);
    border-radius: 4px;
    font-family: inherit;
    font-size: var(--text-label);
    color: var(--text-muted);
  }
</style>
