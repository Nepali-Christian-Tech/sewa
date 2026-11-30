<script lang="ts">
  // Help, terms, privacy, and copyright contact (task 1a-13), one page
  // with a section for each. Stored by the service worker, so Help opens
  // with no internet. The terms, privacy, and copyright texts are written
  // by the owner; until then they show a clear placeholder.
  import { current, setLocale, t, type MessageKey } from '../lib/i18n/i18n.svelte';
  import { loadPrefs, savePrefs } from '../lib/settings/prefs';

  const SECTIONS: { id: string; title: MessageKey; body: MessageKey[] }[] = [
    {
      id: 'help',
      title: 'info.helpTitle',
      body: ['info.helpConnect', 'info.helpExtend', 'info.helpPresent', 'info.helpFullscreen', 'info.helpInstall', 'info.helpOffline'],
    },
    { id: 'terms', title: 'info.termsTitle', body: ['info.termsBody'] },
    { id: 'privacy', title: 'info.privacyTitle', body: ['info.privacyBody'] },
    { id: 'copyright', title: 'info.copyrightTitle', body: ['info.copyrightBody'] },
  ];

  function toggleLocale() {
    const locale = current.locale === 'ne' ? 'en' : 'ne';
    setLocale(locale);
    savePrefs({ ...loadPrefs(), locale });
  }
</script>

<div class="page">
  <header>
    <a class="back" href="./">← {t('info.backToApp')}</a>
    <nav aria-label={t('info.contents')}>
      {#each SECTIONS as section (section.id)}
        <a href={`#${section.id}`}>{t(section.title)}</a>
      {/each}
    </nav>
    <button type="button" onclick={toggleLocale}>{t('settings.switchLanguage')}</button>
  </header>

  <main>
    {#each SECTIONS as section (section.id)}
      <section id={section.id} aria-labelledby={`${section.id}-title`}>
        <h1 id={`${section.id}-title`}>{t(section.title)}</h1>
        {#each section.body as key (key)}
          <p>{t(key)}</p>
        {/each}
      </section>
    {/each}
  </main>
</div>

<style>
  .page {
    max-width: 760px;
    margin: 0 auto;
    padding: var(--space-6);
  }

  header {
    position: sticky;
    top: 0;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-4) var(--space-6);
    padding: var(--space-4) 0;
    background: var(--bg);
    border-bottom: 1px solid var(--line);
  }

  nav {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-4);
  }

  a {
    color: var(--accent);
  }

  .back {
    font-weight: 700;
  }

  button {
    margin-left: auto;
    height: var(--control-sm);
    padding: 0 var(--space-3);
    background: var(--raised);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    cursor: pointer;
  }

  section {
    padding: var(--space-8) 0 var(--space-4);
    border-bottom: 1px solid var(--line);
    scroll-margin-top: 64px;
  }

  h1 {
    margin: 0 0 var(--space-4);
    font-size: var(--text-title);
  }

  p {
    line-height: var(--leading-lyrics);
  }
</style>
