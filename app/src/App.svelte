<script lang="ts">
  // Operator screen: top bar with quick search, service list (left), the
  // open item (middle), the live panel (right), and a footer for undo.
  import { onMount, untrack } from 'svelte';
  import { loadLyrics, type LyricsEngine, type Slide } from './lib/lyrics';
  import { current, setLocale, t } from './lib/i18n/i18n.svelte';
  import { itemAfter } from './lib/lists/ops';
  import type { ListItem } from './lib/lists/types';
  import { getSong, loadLocal, refreshFromNetwork } from './lib/songs/library';
  import { loadFavorites, loadRecent, pushRecent, saveFavorites, saveRecent, toggleFavorite } from './lib/songs/prefs';
  import { prepareIndex } from './lib/songs/search';
  import type { SearchRow, Song } from './lib/songs/types';
  import { LiveController } from './operator/live.svelte';
  import { ListsController } from './operator/lists.svelte';
  import { isEditableTarget, keyToAction, type KeyAction } from './operator/keys';
  import { jumpTarget, matchKind, matchVerse } from './operator/jump';
  import SlideTiles from './operator/SlideTiles.svelte';
  import JumpChips from './operator/JumpChips.svelte';
  import LivePanel from './operator/LivePanel.svelte';
  import QuickSearch from './operator/QuickSearch.svelte';
  import ServiceList from './operator/ServiceList.svelte';
  import UpNext from './operator/UpNext.svelte';

  const TOAST_MS = 6000;

  const live = new LiveController();
  const lists = new ListsController();

  let engine = $state<LyricsEngine | null>(null);
  let engineFailed = $state(false);

  // --- Song library (search index) and full songs used by the list ---
  let rows = $state.raw<SearchRow[]>([]);
  let libraryState = $state<'loading' | 'ready' | 'unavailable'>('loading');
  const index = $derived(prepareIndex(rows));
  const rowById = $derived(new Map(rows.map((r) => [r.id, r])));
  /** Full songs read from IndexedDB, so moving to the next item is instant. */
  let songCache = $state.raw<Record<string, Song>>({});
  let recent = $state<string[]>([]);
  let favorites = $state<string[]>([]);

  // --- What is open in the middle panel (not necessarily on screen) ---
  type Selection = { kind: 'item'; itemId: string } | { kind: 'song'; song: Song } | null;
  let selected = $state.raw<Selection>(null);
  /** Items the operator has moved on from. Saved across reloads in task 1a-11. */
  let doneItemIds = $state.raw<Set<string>>(new Set());

  let search: ReturnType<typeof QuickSearch>;

  const list = $derived(lists.current);
  const linesPerSlide = $derived(list?.settings.linesPerSlide ?? 2);

  const itemKey = (itemId: string) => `item:${itemId}`;
  const itemIdOf = (key: string | null) => (key?.startsWith('item:') ? key.slice(5) : null);
  const titleOf = (songId: string) => rowById.get(songId)?.t ?? songCache[songId]?.title ?? null;

  const openItem = $derived.by(() => {
    const s = selected; // a local copy keeps TypeScript's narrowing inside the callback
    return s?.kind === 'item' ? (list?.items.find((i) => i.id === s.itemId) ?? null) : null;
  });
  const openSong = $derived(
    selected?.kind === 'song' ? selected.song : openItem ? (songCache[openItem.songId] ?? null) : null,
  );
  const openKey = $derived(
    selected?.kind === 'song' ? `song:${selected.song.id}` : openItem ? itemKey(openItem.id) : null,
  );
  // Slides are derived at show time from the plain lyrics text (hard rule 3).
  const slides = $derived<Slide[]>(
    engine && openSong ? build(openSong, openItem?.order ?? openSong.order) : [],
  );

  const liveItemId = $derived(itemIdOf(live.itemKey));
  /** Up next follows the item on screen; with none, the open item; with neither, the start of the list. */
  const upNextItem = $derived.by(() => {
    if (!list) return null;
    const base = liveItemId ?? (selected?.kind === 'item' ? selected.itemId : null);
    return base ? itemAfter(list, base) : (list.items[0] ?? null);
  });
  const canAdvance = $derived(list !== null && liveItemId !== null && itemAfter(list, liveItemId) !== null);

  function build(song: Song, order: string[]): Slide[] {
    return engine ? engine.buildSlides(song.lyrics, order, linesPerSlide).slides : [];
  }

  function slidesForItem(item: ListItem): Slide[] | null {
    const song = songCache[item.songId];
    return song ? build(song, item.order ?? song.order) : null;
  }

  // Keep full songs for every item of the current list in memory.
  $effect(() => {
    const ids = (list?.items ?? []).map((i) => i.songId);
    untrack(() => void loadSongs(ids));
  });

  async function loadSongs(ids: string[]) {
    const missing = ids.filter((id) => !(id in songCache));
    if (missing.length === 0) return;
    const loaded = await Promise.all(missing.map((id) => getSong(id))); // this device, no network
    const next = { ...songCache };
    loaded.forEach((song, i) => {
      if (song) next[missing[i] ?? ''] = song;
    });
    songCache = next;
  }

  // When lines per slide changes (or a song finishes loading), rebuild what is on screen.
  $effect(() => {
    void linesPerSlide;
    void engine;
    void songCache;
    untrack(() => {
      const key = live.itemKey;
      if (!key) return;
      const item = list?.items.find((i) => itemKey(i.id) === key);
      const rebuilt = item ? slidesForItem(item) : key === openKey ? slides : null;
      if (rebuilt) live.updateSlides(key, rebuilt);
    });
  });

  // An item is finished once the screen moves on to a different item.
  let previousLive: string | null = null;
  $effect(() => {
    const now = liveItemId;
    untrack(() => {
      if (previousLive && previousLive !== now) doneItemIds = new Set([...doneItemIds, previousLive]);
      previousLive = now;
    });
  });

  // The undo toast hides itself after a few seconds.
  $effect(() => {
    if (!lists.toast) return;
    const timer = setTimeout(() => lists.dismissToast(), TOAST_MS);
    return () => clearTimeout(timer);
  });

  onMount(() => {
    loadLyrics()
      .then((loaded) => (engine = loaded))
      .catch((error: unknown) => {
        console.error(error);
        engineFailed = true;
      });
    void startLibrary();
    void lists.load(t('list.defaultTitle'));
    void loadRecent().then((r) => (recent = r));
    void loadFavorites().then((f) => (favorites = f));
    // Next on the last slide moves on to the next item, keeping Clear or Black.
    live.onEnd = () => goToNextItem(false);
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

  function remember(id: string) {
    recent = pushRecent(recent, id);
    void saveRecent($state.snapshot(recent));
  }

  function addToList(row: SearchRow) {
    lists.addSong(row.id);
    remember(row.id);
    void loadSongs([row.id]);
    const added = lists.current?.items.at(-1);
    if (!selected && added) openListItem(added.id);
  }

  function openListItem(itemId: string) {
    selected = { kind: 'item', itemId };
    const item = list?.items.find((i) => i.id === itemId);
    if (item) void loadSongs([item.songId]);
  }

  /** Open the song and put its first slide on screen at once. */
  async function showNow(row: SearchRow) {
    const song = songCache[row.id] ?? (await getSong(row.id));
    if (!song) return;
    selected = { kind: 'song', song };
    live.show(`song:${row.id}`, build(song, song.order), 0);
    remember(row.id);
  }

  /**
   * Move to the first slide of the item after the one on screen (or after
   * the open item). `reveal` is true for the button, false for Next.
   */
  function goToNextItem(reveal: boolean) {
    const item = upNextItem;
    if (!item) return;
    const itemSlides = slidesForItem(item);
    selected = { kind: 'item', itemId: item.id };
    if (itemSlides) {
      live.show(itemKey(item.id), itemSlides, 0, reveal);
    } else {
      // Not in memory yet (rare): read it from this device, then show.
      void loadSongs([item.songId]).then(() => {
        const loaded = slidesForItem(item);
        if (loaded) live.show(itemKey(item.id), loaded, 0, reveal);
      });
    }
  }

  function onToggleFavorite(id: string) {
    favorites = toggleFavorite(favorites, id);
    void saveFavorites($state.snapshot(favorites));
  }

  function run(action: KeyAction) {
    switch (action.type) {
      case 'focusSearch':
        return search.focus();
      case 'undo':
        return lists.undo();
      case 'next':
        // Nothing on screen yet: Next starts the open item.
        if (live.itemKey === null && openKey) return live.show(openKey, slides, 0);
        return live.next();
      case 'back':
        return live.back();
      case 'toggleHide':
        return live.toggleHide(action.value);
      case 'jumpVerse':
      case 'jumpKind': {
        if (!openKey) return;
        const matches = action.type === 'jumpVerse' ? matchVerse(action.n) : matchKind(action.kind);
        const liveIndex = live.itemKey === openKey ? live.index : -1;
        const target = jumpTarget(slides, liveIndex, matches);
        if (target !== null) live.show(openKey, slides, target);
        return;
      }
    }
  }

  function onKeydown(event: KeyboardEvent) {
    // A modal dialog (delete confirmation) handles its own keys.
    if (document.querySelector('dialog[open]')) return;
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

  <ServiceList
    {lists}
    {titleOf}
    selectedItemId={selected?.kind === 'item' ? selected.itemId : null}
    {liveItemId}
    {doneItemIds}
    onopen={openListItem}
    onfocussearch={() => search.focus()}
  />

  <main class="middle">
    {#if libraryState === 'unavailable'}
      <p class="warning" role="alert">{t('library.unavailable')}</p>
    {/if}
    {#if engineFailed}
      <p class="warning" role="alert">{t('error.lyricsEngine')}</p>
    {/if}

    {#if openSong && openKey}
      <header class="title-row">
        <h1>{openSong.title}</h1>
        <div class="lines-per-slide" role="group" aria-label={t('display.linesPerSlide')}>
          <span class="tool-label">{t('display.linesPerSlide')}</span>
          {#each [2, 4, 6] as n (n)}
            <button
              type="button"
              aria-pressed={linesPerSlide === n}
              onclick={() => lists.setSettings({ linesPerSlide: n })}>{n}</button
            >
          {/each}
        </div>
      </header>
      <JumpChips {live} itemKey={openKey} {slides} />
      <SlideTiles {live} itemKey={openKey} {slides} />
    {:else}
      <p class="nothing-open">{libraryState === 'loading' ? t('library.loading') : t('operator.nothingOpen')}</p>
    {/if}

    {#if list && list.items.length > 0}
      <UpNext
        nextTitle={upNextItem ? (titleOf(upNextItem.songId) ?? t('list.songMissing')) : null}
        ongonext={() => goToNextItem(true)}
      />
    {/if}
  </main>

  <LivePanel {live} {canAdvance} />

  <footer class="footer">
    {#if lists.toast}
      <div class="toast" role="status">
        <span>{lists.toast.message}</span>
        {#if lists.toast.canUndo}
          <button type="button" onclick={() => lists.undo()}>{t('common.undo')}</button>
        {/if}
      </div>
    {/if}
  </footer>
</div>

<style>
  .screen {
    display: grid;
    grid-template-columns: var(--left-panel) minmax(0, 1fr) var(--right-panel);
    grid-template-rows: var(--topbar-height) minmax(0, 1fr) 40px;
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
    padding: var(--space-6) var(--space-7) var(--space-4);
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

  .footer {
    grid-column: 1 / -1;
    display: flex;
    align-items: center;
    justify-content: flex-end;
    padding: 0 var(--space-6);
    background: var(--panel);
    border-top: 1px solid var(--line);
    font-size: var(--text-secondary);
  }

  .toast {
    display: flex;
    align-items: center;
    gap: var(--space-4);
  }

  .toast button {
    height: 28px;
    padding: 0 var(--space-4);
    background: var(--accent);
    color: var(--on-accent);
    border: 0;
    border-radius: var(--radius-sm);
    font-weight: 700;
    cursor: pointer;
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

    .footer {
      position: sticky;
      bottom: 0;
      min-height: 40px;
    }
  }
</style>
