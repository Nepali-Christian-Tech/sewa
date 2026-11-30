<script lang="ts">
  // Operator screen: top bar with quick search, service list (left), the
  // open song (middle), and the live panel (right).
  import { onMount } from 'svelte';
  import { loadLyrics, type LyricsEngine, type Slide } from './lib/lyrics';
  import { current, setLocale, t } from './lib/i18n/i18n.svelte';
  import { newId } from './lib/live/id';
  import { getSong, loadLocal, refreshFromNetwork } from './lib/songs/library';
  import { loadFavorites, loadRecent, pushRecent, saveFavorites, saveRecent, toggleFavorite } from './lib/songs/prefs';
  import { prepareIndex } from './lib/songs/search';
  import type { SearchRow, Song } from './lib/songs/types';
  import { LiveController } from './operator/live.svelte';
  import { isEditableTarget, keyToAction, type KeyAction } from './operator/keys';
  import { jumpTarget, matchKind, matchVerse } from './operator/jump';
  import type { ListItem } from './operator/listItem';
  import SlideTiles from './operator/SlideTiles.svelte';
  import JumpChips from './operator/JumpChips.svelte';
  import LivePanel from './operator/LivePanel.svelte';
  import QuickSearch from './operator/QuickSearch.svelte';
  import ServiceList from './operator/ServiceList.svelte';

  const live = new LiveController();

  let engine = $state<LyricsEngine | null>(null);
  let engineFailed = $state(false);
  // Temporary control; moves into the Display popover in task 1a-09.
  let linesPerSlide = $state(2);

  // Song library. `rows` stays plain ($state.raw): it is only ever replaced.
  let rows = $state.raw<SearchRow[]>([]);
  let libraryState = $state<'loading' | 'ready' | 'unavailable'>('loading');
  const index = $derived(prepareIndex(rows));
  let recent = $state<string[]>([]);
  let favorites = $state<string[]>([]);

  let items = $state<ListItem[]>([]);
  /** The item open in the middle panel. Not necessarily the one on screen. */
  let selected = $state.raw<{ key: string; song: Song } | null>(null);

  let search: ReturnType<typeof QuickSearch>;

  // Slides are derived at show time from the plain lyrics text (hard rule 3).
  const slides = $derived<Slide[]>(
    engine && selected ? engine.buildSlides(selected.song.lyrics, selected.song.order, linesPerSlide).slides : [],
  );

  // If the open item is on screen, rebuilt slides go to the screen too.
  $effect(() => {
    if (selected) live.updateSlides(selected.key, slides);
  });

  onMount(() => {
    loadLyrics()
      .then((loaded) => (engine = loaded))
      .catch((error: unknown) => {
        console.error(error);
        engineFailed = true;
      });
    void startLibrary();
    void loadRecent().then((r) => (recent = r));
    void loadFavorites().then((f) => (favorites = f));
    return live.start();
  });

  /** Use the library on this device at once; then check for a newer one. */
  async function startLibrary() {
    const local = await loadLocal();
    if (local) {
      rows = local.rows;
      libraryState = 'ready';
    }
    try {
      const result = await refreshFromNetwork(local, import.meta.env.BASE_URL);
      if (result.updated) rows = result.library.rows;
      libraryState = 'ready';
    } catch (error) {
      // Offline or server trouble: keep the local library if there is one.
      console.warn('Song library update check failed', error);
      if (!local) libraryState = 'unavailable';
    }
  }

  function buildFor(song: Song): Slide[] {
    return engine ? engine.buildSlides(song.lyrics, song.order, linesPerSlide).slides : [];
  }

  function remember(id: string) {
    recent = pushRecent(recent, id);
    void saveRecent($state.snapshot(recent));
  }

  async function addToList(row: SearchRow) {
    const item: ListItem = { key: `item:${newId()}`, songId: row.id, title: row.t };
    items.push(item);
    remember(row.id);
    if (!selected) await open(item);
  }

  async function open(item: ListItem) {
    const song = await getSong(item.songId); // from this device, no network
    if (song) selected = { key: item.key, song };
  }

  /** Open the song and put its first slide on screen at once. */
  async function showNow(row: SearchRow) {
    const song = await getSong(row.id);
    if (!song) return;
    const key = `song:${row.id}`;
    selected = { key, song };
    live.show(key, buildFor(song), 0);
    remember(row.id);
  }

  function onToggleFavorite(id: string) {
    favorites = toggleFavorite(favorites, id);
    void saveFavorites($state.snapshot(favorites));
  }

  function run(action: KeyAction) {
    switch (action.type) {
      case 'focusSearch':
        return search.focus();
      case 'next':
        // Nothing on screen yet: Next starts the open song.
        if (live.itemKey === null && selected) return live.show(selected.key, slides, 0);
        return live.next();
      case 'back':
        return live.back();
      case 'toggleHide':
        return live.toggleHide(action.value);
      case 'jumpVerse':
      case 'jumpKind': {
        if (!selected) return;
        const matches = action.type === 'jumpVerse' ? matchVerse(action.n) : matchKind(action.kind);
        const liveIndex = live.itemKey === selected.key ? live.index : -1;
        const target = jumpTarget(slides, liveIndex, matches);
        if (target !== null) live.show(selected.key, slides, target);
        return;
      }
    }
  }

  function onKeydown(event: KeyboardEvent) {
    const action = keyToAction({
      key: event.key,
      code: event.code,
      ctrlKey: event.ctrlKey,
      altKey: event.altKey,
      metaKey: event.metaKey,
      repeat: event.repeat,
      editable: isEditableTarget(event.target),
    });
    if (!action) return;
    // Stops Space from also pressing a focused button, and arrows from scrolling.
    event.preventDefault();
    run(action);
  }

  function toggleLocale() {
    setLocale(current.locale === 'ne' ? 'en' : 'ne');
  }
</script>

<svelte:window onkeydown={onKeydown} />

<div class="screen">
  <header class="topbar">
    <span class="app-name">{t('app.name')}</span>
    <QuickSearch
      bind:this={search}
      {index}
      {recent}
      {favorites}
      onadd={addToList}
      onshownow={showNow}
      ontogglefavorite={onToggleFavorite}
    />
    <button type="button" class="lang" onclick={toggleLocale}>{t('settings.switchLanguage')}</button>
  </header>

  <ServiceList {items} selectedKey={selected?.key ?? null} liveKey={live.itemKey} onselect={open} />

  <main class="middle">
    {#if libraryState === 'unavailable'}
      <p class="warning" role="alert">{t('library.unavailable')}</p>
    {/if}
    {#if engineFailed}
      <p class="warning" role="alert">{t('error.lyricsEngine')}</p>
    {/if}

    {#if selected}
      <header class="title-row">
        <h1>{selected.song.title}</h1>
        <div class="lines-per-slide" role="group" aria-label={t('display.linesPerSlide')}>
          <span class="tool-label">{t('display.linesPerSlide')}</span>
          {#each [2, 4, 6] as n (n)}
            <button type="button" aria-pressed={linesPerSlide === n} onclick={() => (linesPerSlide = n)}>{n}</button>
          {/each}
        </div>
      </header>
      <JumpChips {live} itemKey={selected.key} {slides} />
      <SlideTiles {live} itemKey={selected.key} {slides} />
    {:else}
      <p class="nothing-open">{libraryState === 'loading' ? t('library.loading') : t('operator.nothingOpen')}</p>
    {/if}
  </main>

  <LivePanel {live} />
</div>

<style>
  .screen {
    display: grid;
    grid-template-columns: var(--left-panel) minmax(0, 1fr) var(--right-panel);
    grid-template-rows: var(--topbar-height) minmax(0, 1fr);
    height: 100vh;
  }

  .topbar {
    grid-column: 1 / -1;
    display: flex;
    align-items: center;
    gap: var(--space-6);
    padding: 0 var(--space-6);
    background: var(--panel);
    border-bottom: 1px solid var(--line);
  }

  .app-name {
    font-weight: 700;
    white-space: nowrap;
  }

  .lang {
    margin-left: auto;
  }

  .topbar button,
  .lines-per-slide button {
    height: var(--control-sm);
    padding: 0 var(--space-3);
    background: var(--raised);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    cursor: pointer;
    white-space: nowrap;
  }

  .middle {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
    padding: var(--space-6) var(--space-7);
    overflow-y: auto;
  }

  .title-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
    flex-wrap: wrap;
  }

  h1 {
    margin: 0;
    font-size: var(--text-title);
    font-weight: 600;
  }

  .lines-per-slide {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  .tool-label {
    margin-right: var(--space-2);
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  .lines-per-slide [aria-pressed='true'] {
    border-color: var(--accent);
    color: var(--accent);
  }

  .warning {
    margin: 0;
    color: var(--accent);
  }

  .nothing-open {
    margin: auto;
    max-width: 360px;
    text-align: center;
    color: var(--text-muted);
  }

  /* Below about 900px wide the panels stack (docs/DESIGN.md section 2). */
  @media (max-width: 900px) {
    .screen {
      grid-template-columns: 1fr;
      grid-template-rows: auto;
      height: auto;
    }

    .topbar {
      flex-wrap: wrap;
      padding: var(--space-3) var(--space-4);
    }

    .middle {
      overflow: visible;
    }
  }
</style>
