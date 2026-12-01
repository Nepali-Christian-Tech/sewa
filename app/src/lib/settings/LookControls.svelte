<script lang="ts">
  // Top-right controls on every page: an En | ने switch and a light/dark
  // theme button. Each language is written in its own script (and marked
  // with lang), so it is readable whichever is on. The short label keeps
  // the switch small; the full name is its accessible name and hover tip.
  import { current, t, type Locale } from '../i18n/i18n.svelte';
  import Icon from '../icons/Icon.svelte';
  import { chooseLocale, look, toggleTheme } from './look.svelte';

  interface Props {
    /** The operator screen passes its own state; other pages use look.svelte.ts. */
    light?: boolean;
    ontheme?: () => void;
    onlocale?: (locale: Locale) => void;
    /** Smaller controls (phone remote). */
    small?: boolean;
  }

  let { light, ontheme = toggleTheme, onlocale = chooseLocale, small = false }: Props = $props();

  const isLight = $derived(light ?? look.light);
  const LANGS: {
    code: Locale;
    short: 'settings.langEnShort' | 'settings.langNeShort';
    full: 'settings.langEn' | 'settings.langNe';
  }[] = [
    { code: 'en', short: 'settings.langEnShort', full: 'settings.langEn' },
    { code: 'ne', short: 'settings.langNeShort', full: 'settings.langNe' },
  ];
</script>

<div class="look" class:small>
  <div class="langs" role="group" aria-label={t('settings.language')}>
    {#each LANGS as lang (lang.code)}
      <button
        type="button"
        lang={lang.code}
        aria-label={t(lang.full)}
        title={t(lang.full)}
        aria-pressed={current.locale === lang.code}
        onclick={() => current.locale !== lang.code && onlocale(lang.code)}>{t(lang.short)}</button
      >
    {/each}
  </div>
  <button
    type="button"
    class="theme"
    aria-label={isLight ? t('settings.toDark') : t('settings.toLight')}
    title={isLight ? t('settings.toDark') : t('settings.toLight')}
    onclick={ontheme}
  >
    <Icon name={isLight ? 'moon' : 'sun'} size={small ? 16 : 18} />
  </button>
</div>

<style>
  .look {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    flex: none;
  }

  /* One joined switch: the language in use is filled amber. */
  .langs {
    display: flex;
    height: var(--control-sm);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    overflow: hidden;
  }

  .langs button {
    min-width: 34px;
    padding: 0 var(--space-3);
    background: var(--raised);
    color: var(--text-muted);
    border: 0;
    font: inherit;
    font-size: var(--text-secondary);
    font-weight: 600;
    white-space: nowrap;
    cursor: pointer;
  }

  .langs button + button {
    border-left: 1px solid var(--line-strong);
  }

  .langs [aria-pressed='true'] {
    background: var(--accent);
    color: var(--on-accent);
    cursor: default;
  }

  .theme {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    width: var(--control-sm);
    height: var(--control-sm);
    padding: 0;
    background: var(--raised);
    color: var(--text);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    cursor: pointer;
  }

  .langs button:hover:not([aria-pressed='true']),
  .theme:hover {
    color: var(--text);
    border-color: var(--line-strong);
  }

  .small .langs,
  .small .theme {
    height: 30px;
  }

  .small .theme {
    width: 30px;
  }

  .small .langs button {
    padding: 0 var(--space-2);
    font-size: var(--text-small);
  }
</style>
