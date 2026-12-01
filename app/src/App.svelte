<script lang="ts">
  // Operator screen: top bar with quick search, service list (left), the
  // open item (middle), the live panel (right), and a footer for undo.
  import { onMount, untrack } from 'svelte';
  import { loadLyrics, transposeChords, type ChordAt, type LyricsEngine, type Slide } from './lib/lyrics';
  import { withRoman } from './lib/lyrics/roman';
  import { preloadBackgrounds } from './lib/slide/backgrounds';
  import { localDigits, setLocale, t, toDevanagariDigits, type Locale } from './lib/i18n/i18n.svelte';
  import LookControls from './lib/settings/LookControls.svelte';
  import { itemAfter } from './lib/lists/ops';
  import { DEFAULT_SETTINGS, type ListItem } from './lib/lists/types';
  import { BibleLibrary, DEFAULT_TRANSLATION } from './lib/bible/library';
  import {
    buildBibleSlides,
    chapterReference,
    formatReference,
    resolveReference,
    type BibleSlide,
  } from './lib/bible/passage';
  import { parseReference, prepareBooks, type PassageHit } from './lib/bible/reference';
  import type { BibleManifest, BookFile, Reference, TranslationInfo } from './lib/bible/types';
  import {
    markWords,
    queryTerms,
    type VerseHit,
    type VersePlace,
    type VerseResults,
    type WordIndex,
  } from './lib/bible/words';
  import { getSong, loadLocal, refreshFromNetwork } from './lib/songs/library';
  import { DEVICE_CHANNEL, deviceRows, listDeviceSongs } from './lib/songs/device';
  import { loadFavorites, loadRecent, pushRecent, saveFavorites, saveRecent, toggleFavorite } from './lib/songs/prefs';
  import { collections, loadChurchTags, saveChurchTags, setChurchTags, type ChurchTags } from './lib/songs/tags';
  import TagsPopover from './operator/TagsPopover.svelte';
  import { isTuneUrl, tuneHost } from './lib/songs/tune';
  import { openPrint } from './lib/print/job';
  import { passageSheet, songSheet, type Sheet } from './lib/print/sheet';
  import { prepareIndex } from './lib/songs/search';
  import type { SearchRow, Song } from './lib/songs/types';
  import { LiveController, type LiveSlide } from './operator/live.svelte';
  import type { CmdMessage } from './lib/live/messages';
  import { ListsController } from './operator/lists.svelte';
  import { isEditableTarget, keyToAction, type KeyAction } from './operator/keys';
  import { jumpTarget, matchKind, matchVerse } from './operator/jump';
  import { sectionTitle } from './operator/sectionTitle';
  import SlideTiles from './operator/SlideTiles.svelte';
  import JumpChips from './operator/JumpChips.svelte';
  import BiblePanel from './operator/BiblePanel.svelte';
  import DisplayPopover from './operator/DisplayPopover.svelte';
  import LivePanel from './operator/LivePanel.svelte';
  import QuickSearch from './operator/QuickSearch.svelte';
  import ServiceList from './operator/ServiceList.svelte';
  import UpNext from './operator/UpNext.svelte';
  import Clock from './operator/Clock.svelte';
  import SettingsMenu from './operator/SettingsMenu.svelte';
  import ShortcutsDialog from './operator/ShortcutsDialog.svelte';
  import ShortcutStrip from './operator/ShortcutStrip.svelte';
  import LiveRail from './operator/LiveRail.svelte';
  import { listenForAdds } from './lib/lists/addFromElsewhere';
  import PreflightDialog from './operator/PreflightDialog.svelte';
  import {
    loadOperatorState,
    saveOperatorState,
    sourceKey,
    type OperatorState,
    type SlideSource,
  } from './lib/session/operatorState';
  import type { PreflightFacts } from './lib/session/preflight';
  import { AppUpdates } from './lib/pwa/pwa.svelte';
  import FirstRunTips from './operator/FirstRunTips.svelte';
  import ReportDialog from './operator/ReportDialog.svelte';
  import ShareDialog from './operator/ShareDialog.svelte';
  import ReceivedListDialog from './operator/ReceivedListDialog.svelte';
  import DevicesDialog from './operator/DevicesDialog.svelte';
  import { DevicesController } from './operator/devices.svelte';
  import { fromShared, sharedIdFromHash, toShared, type SharedList } from './lib/lists/share';
  import { ApiClient } from './lib/api/client';
  import { loadPrefs, savePrefs, type UiPrefs } from './lib/settings/prefs';

  const TOAST_MS = 6000;

  const live = new LiveController();
  /** Other screens and phones over the relay (task 1c-02). */
  const devices = new DevicesController(new ApiClient(import.meta.env.BASE_URL), live);
  const lists = new ListsController();
  const bible = new BibleLibrary(import.meta.env.BASE_URL);
  const updates = new AppUpdates();
  /** Only for reports and missing-song requests (task 1b-09); never used to present. */
  const api = new ApiClient(import.meta.env.BASE_URL);
  let reportDialog = $state<ReturnType<typeof ReportDialog>>();
  let shareDialog = $state<ReturnType<typeof ShareDialog>>();
  let receivedDialog = $state<ReturnType<typeof ReceivedListDialog>>();
  let devicesDialog = $state<ReturnType<typeof DevicesDialog>>();

  // --- Shared lists (task 1c-01) ---

  function shareCurrentList() {
    if (!list) return;
    shareDialog?.open(toShared(list, (songId, fallback) => titleOfSong(songId) ?? fallback ?? songId));
  }

  /** A `#list=<id>` link was opened: fetch it and offer to add it. */
  async function openSharedFromHash() {
    const id = sharedIdFromHash(location.hash);
    if (!id) return;
    // Take the id out of the address, so a reload does not ask again.
    history.replaceState(null, '', `${location.pathname}${location.search}`);
    receivedDialog?.loading();
    const result = await api.openSharedList(id);
    if (result.ok) void receivedDialog?.show(result.data.list);
    else receivedDialog?.fail(result.error === 'not_found');
  }

  function addReceived(shared: SharedList) {
    lists.addReceived(fromShared(shared));
    showNotice(t('received.added', { title: shared.title }));
  }

  async function sendReport(note: string): Promise<'sent' | 'tooMany' | 'failed'> {
    const song = openSong;
    if (!song) return 'failed';
    const result = await api.sendReport(song.id, song.version, note);
    if (result.ok) return 'sent';
    return result.error === 'too_many_attempts' ? 'tooMany' : 'failed';
  }

  async function sendMissing(query: string): Promise<'sent' | 'tooMany' | 'failed'> {
    const result = await api.sendMissing(query);
    if (result.ok) return 'sent';
    return result.error === 'too_many_attempts' ? 'tooMany' : 'failed';
  }
  /** How often an open page checks for a newer song library (also when it comes back online). */
  const LIBRARY_CHECK_MS = 30 * 60 * 1000;

  let engine = $state<LyricsEngine | null>(null);
  let engineFailed = $state(false);

  // --- Song library (search index) and full songs used by the list ---
  let libraryRows = $state.raw<SearchRow[]>([]);
  /** Songs made on this device (task 1b-06), searched with the library and marked. */
  let deviceSongs = $state.raw<Song[]>([]);
  const rows = $derived([
    ...deviceRows(deviceSongs, engine ? engine.romanize : null, engine ? engine.stripChords : undefined),
    ...libraryRows,
  ]);
  let libraryState = $state<'loading' | 'ready' | 'unavailable'>('loading');
  const index = $derived(prepareIndex(rows));
  const rowById = $derived(new Map(rows.map((r) => [r.id, r])));
  /** Full songs read from IndexedDB, so moving to the next item is instant. */
  let songCache = $state.raw<Record<string, Song>>({});
  let recent = $state<string[]>([]);
  let favorites = $state<string[]>([]);
  /** The church's own tags on songs, kept on this device (task 2b-01). */
  let churchTags = $state.raw<ChurchTags>({});
  /** Every tag in use, for suggestions in the Tags popover. */
  const tagNames = $derived(collections(rows, churchTags).map((c) => c.name));

  // --- Bible: manifest, and the books in use, kept in memory ---
  let manifest = $state.raw<BibleManifest | null>(null);
  const bookIndex = $derived(manifest ? prepareBooks(manifest.books) : null);
  /** Every translation there is (bible/index.json), for the second-translation choice. */
  let translations = $state.raw<TranslationInfo[]>([]);
  /** The manifest of the second translation chosen in the Bible panel (task 2a-01). */
  let secondManifest = $state.raw<BibleManifest | null>(null);
  /** Books by "<translation>/<BOOK>". */
  let bookCache = $state.raw<Record<string, BookFile>>({});
  /** Books that could not be loaded (offline on first use). */
  let bookFailed = $state.raw<Set<string>>(new Set());
  /** A short notice in the footer, such as a verse that does not exist. */
  let notice = $state<{ id: number; message: string } | null>(null);

  // --- What is open in the middle panel (not necessarily on screen) ---
  type Selection =
    | { kind: 'item'; itemId: string }
    | { kind: 'song'; song: Song }
    | { kind: 'passage'; ref: Reference }
    | null;
  let selected = $state.raw<Selection>(null);
  /** Items the operator has moved on from. Saved across reloads in task 1a-11. */
  let doneItemIds = $state.raw<Set<string>>(new Set());

  let search: ReturnType<typeof QuickSearch>;
  let shortcuts: ReturnType<typeof ShortcutsDialog>;
  let preflightDialog: ReturnType<typeof PreflightDialog>;

  // --- Interface settings (theme, Focus mode, collapsed panel, language) ---
  let prefs = $state<UiPrefs>(loadPrefs());

  function setPrefs(change: Partial<UiPrefs>) {
    prefs = { ...prefs, ...change };
    savePrefs($state.snapshot(prefs));
  }

  $effect(() => {
    document.documentElement.dataset.theme = prefs.theme;
  });

  // If the output closes mid-service while the live panel is collapsed,
  // open the panel so its warning and Reopen button are seen.
  $effect(() => {
    if (live.closedMidService && prefs.liveCollapsed) untrack(() => setPrefs({ liveCollapsed: false }));
  });

  // Narrow windows (task 1d-04): the live panel starts as a rail so the
  // slide tiles keep their room. Opening it there lasts for this visit
  // (a resize keeps it); it is not remembered, unlike the operator's own
  // choice on a wide window.
  // Phones (700px and under) stack the panels instead, with the full panel.
  const NARROW_QUERY = '(min-width: 701px) and (max-width: 1100px)';
  let narrow = $state(window.matchMedia(NARROW_QUERY).matches);
  let narrowOpen = $state(false);
  $effect(() => {
    const query = window.matchMedia(NARROW_QUERY);
    const onChange = () => {
      narrow = query.matches;
    };
    query.addEventListener('change', onChange);
    return () => query.removeEventListener('change', onChange);
  });
  // Narrow windows and phones: the Settings button shows only its icon, so
  // the language switch and theme button fit beside it.
  const COMPACT_QUERY = '(max-width: 1100px)';
  let compactBar = $state(window.matchMedia(COMPACT_QUERY).matches);
  $effect(() => {
    const query = window.matchMedia(COMPACT_QUERY);
    const onChange = () => {
      compactBar = query.matches;
    };
    query.addEventListener('change', onChange);
    return () => query.removeEventListener('change', onChange);
  });
  const railShown = $derived(
    !live.closedMidService && (narrow ? !narrowOpen : prefs.liveCollapsed),
  );

  /** The footer has no status or toast to show (task 1d-02 puts key hints there then). */
  const footerQuiet = $derived(
    !(updates.updateReady && !live.connected) && !lists.saveProblem && !notice && !lists.toast,
  );

  function expandLive() {
    if (narrow) narrowOpen = true;
    else setPrefs({ liveCollapsed: false });
  }

  function collapseLive() {
    if (narrow) narrowOpen = false;
    else setPrefs({ liveCollapsed: true });
  }

  const list = $derived(lists.current);
  const settings = $derived(list?.settings ?? DEFAULT_SETTINGS);
  const linesPerSlide = $derived(list?.settings.linesPerSlide ?? 2);
  const showRoman = $derived(list?.settings.showRoman ?? false);
  const versesPerSlide = $derived(list?.settings.versesPerSlide ?? 1);
  const showReference = $derived(list?.settings.showReference ?? true);

  const itemKey = (itemId: string) => `item:${itemId}`;
  const itemIdOf = (key: string | null) => (key?.startsWith('item:') ? key.slice(5) : null);
  const bookCacheKey = (ref: Pick<Reference, 'translation' | 'book'>) => `${ref.translation}/${ref.book}`;
  const passageKey = (ref: Reference) => sourceKey({ kind: 'passage', ref });
  const titleOfSong = (songId: string) => rowById.get(songId)?.t ?? songCache[songId]?.title ?? null;

  /** Book name and language for a reference, from the manifest of its translation. */
  function bookInfo(ref: Pick<Reference, 'translation' | 'book'>) {
    const same = manifest?.id === ref.translation ? manifest : null;
    const name = same?.books.find((b) => b.id === ref.book)?.name ?? ref.book;
    return { name, lang: same?.lang ?? 'ne' };
  }

  function referenceTitle(ref: Reference): string {
    const { name, lang } = bookInfo(ref);
    return formatReference(name, ref.chapter, ref.verseStart, ref.verseEnd, lang);
  }

  function titleOfItem(item: ListItem): string {
    if (item.type === 'bible') return referenceTitle(item.ref);
    const title = titleOfSong(item.songId);
    if (title) return title;
    // From a shared list: the song is not here, but its title came along.
    return item.title ? t('list.notInLibrary', { title: item.title }) : t('list.songMissing');
  }

  const openItem = $derived.by(() => {
    const s = selected; // a local copy keeps TypeScript's narrowing inside the callback
    return s?.kind === 'item' ? (list?.items.find((i) => i.id === s.itemId) ?? null) : null;
  });
  const openSong = $derived(
    selected?.kind === 'song'
      ? selected.song
      : openItem?.type === 'song'
        ? (songCache[openItem.songId] ?? null)
        : null,
  );
  const openRef = $derived(
    selected?.kind === 'passage' ? selected.ref : openItem?.type === 'bible' ? openItem.ref : null,
  );
  const openBook = $derived(openRef ? (bookCache[bookCacheKey(openRef)] ?? null) : null);
  const openKey = $derived(
    selected?.kind === 'song'
      ? `song:${selected.song.id}`
      : selected?.kind === 'passage'
        ? passageKey(selected.ref)
        : openItem
          ? itemKey(openItem.id)
          : null,
  );
  // Slides are derived at show time from the plain text (hard rule 3).
  const songOrder = $derived(
    openSong ? (openItem?.type === 'song' ? (openItem.order ?? openSong.order) : openSong.order) : [],
  );
  const songSlides = $derived<Slide[]>(
    engine && openSong ? build(openSong, songOrder, openItem?.type === 'song' ? (openItem.transpose ?? 0) : 0) : [],
  );
  const passageSlides = $derived<BibleSlide[]>(openRef ? (bibleSlides(openRef) ?? []) : []);
  const slides = $derived<LiveSlide[]>(openRef ? passageSlides : songSlides);
  const tileLabels = $derived.by(() => {
    const ref = openRef;
    if (!ref) return songSlides.map((s) => sectionTitle(s.sectionName, s.sectionLabel));
    const { name, lang } = bookInfo(ref);
    return passageSlides.map((s) => formatReference(name, ref.chapter, s.verseStart, s.verseEnd, lang));
  });

  const liveItemId = $derived(itemIdOf(live.itemKey));
  /** The chords' move for the song on screen (task 2c-01): a change rebuilds its slides for the stage. */
  const liveTranspose = $derived.by(() => {
    const item = list?.items.find((i) => i.id === liveItemId);
    return item?.type === 'song' ? (item.transpose ?? 0) : 0;
  });
  /** Up next follows the item on screen; with none, the open item; with neither, the start of the list. */
  const upNextItem = $derived.by(() => {
    if (!list) return null;
    const base = liveItemId ?? (selected?.kind === 'item' ? selected.itemId : null);
    return base ? itemAfter(list, base) : (list.items[0] ?? null);
  });
  const canAdvance = $derived(list !== null && liveItemId !== null && itemAfter(list, liveItemId) !== null);

  /** A song's slides; `transpose` moves the chords for this service (task 2c-01), for stage screens. */
  function build(song: Song, order: string[], transpose = 0): Slide[] {
    if (!engine) return [];
    const lyrics = engine;
    let slides = lyrics.buildSlides(song.lyrics, order, linesPerSlide).slides;
    if (transpose % 12 !== 0) {
      slides = slides.map((s) => ({ ...s, chords: transposeChords(s.chords, transpose, song.key, lyrics) }));
    }
    if (!showRoman) return slides;
    // The song's own romanized text when it has one, else automatic.
    const own = song.lyricsRoman ? engine.buildSlides(song.lyricsRoman, order, linesPerSlide).slides : null;
    const romanize = engine.romanize;
    return withRoman(slides, own, (line) => romanize(line));
  }

  /**
   * The second translation to show with a passage (task 2a-01): the one
   * chosen, if its manifest is here, it is not the passage's own, and it
   * has the book. Otherwise null, and the passage shows alone.
   */
  function secondFor(ref: Pick<Reference, 'translation' | 'book'>): string | null {
    const id = prefs.secondTranslation;
    if (!id || id === ref.translation || secondManifest?.id !== id) return null;
    return secondManifest.books.some((b) => b.id === ref.book) ? id : null;
  }

  /** Slides for a passage, or null while its book is not in memory yet. */
  function bibleSlides(ref: Reference): BibleSlide[] | null {
    const book = bookCache[bookCacheKey(ref)];
    if (!book) return null;
    const { name, lang } = bookInfo(ref);
    // Until the second translation's book is here, the passage shows alone;
    // the slides are rebuilt when it arrives. Showing never waits (hard rule 1).
    const secondId = secondFor(ref);
    const secondBook = secondId ? bookCache[bookCacheKey({ translation: secondId, book: ref.book })] : undefined;
    const second =
      secondBook && secondManifest
        ? {
            book: secondBook,
            bookName: secondManifest.books.find((b) => b.id === ref.book)?.name ?? ref.book,
            lang: secondManifest.lang,
          }
        : null;
    return buildBibleSlides(book, ref, { bookName: name, lang, versesPerSlide, showReference, second });
  }

  function slidesForItem(item: ListItem): LiveSlide[] | null {
    if (item.type === 'bible') return bibleSlides(item.ref);
    const song = songCache[item.songId];
    return song ? build(song, item.order ?? song.order, item.transpose ?? 0) : null;
  }

  /** Read whatever an item needs (song or book) into memory. */
  function loadItem(item: ListItem): Promise<void> {
    return item.type === 'bible' ? loadBooks([item.ref]) : loadSongs([item.songId]);
  }

  // Keep full songs and Bible books for every item of the current list in memory,
  // and the open passage's, in the second translation too (task 2a-01).
  $effect(() => {
    const items = list?.items ?? [];
    const songIds = items.flatMap((i) => (i.type === 'song' ? [i.songId] : []));
    const refs = items.flatMap((i) => (i.type === 'bible' ? [i.ref] : []));
    if (openRef) refs.push(openRef);
    void secondManifest;
    untrack(() => {
      void loadSongs(songIds);
      void loadBooks(refs);
    });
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

  /** Books come from memory, this device, or (first use only) the server. */
  async function loadBooks(refs: Pick<Reference, 'translation' | 'book'>[]) {
    // Each book in the second translation as well, when one is chosen.
    const all = refs.flatMap((ref) => {
      const second = secondFor(ref);
      return second ? [ref, { translation: second, book: ref.book }] : [ref];
    });
    const keys = [...new Set(all.map(bookCacheKey))].filter((key) => !(key in bookCache));
    await Promise.all(
      keys.map(async (key) => {
        const [translation = '', book = ''] = key.split('/');
        try {
          const file = await bible.book(translation, book);
          bookCache = { ...bookCache, [key]: file };
          if (bookFailed.has(key)) bookFailed = new Set([...bookFailed].filter((k) => k !== key));
        } catch (error) {
          console.warn('Could not load Bible book', key, error);
          bookFailed = new Set([...bookFailed, key]);
        }
      }),
    );
  }

  // Background and text size apply to the whole service, on screen at once.
  $effect(() => {
    live.setLook(settings.background, settings.textScale);
  });

  // When display settings change (or a song or book finishes loading), rebuild what is on screen.
  $effect(() => {
    void linesPerSlide;
    void showRoman;
    void versesPerSlide;
    void showReference;
    void engine;
    void songCache;
    void bookCache;
    void manifest;
    void secondManifest;
    void liveTranspose;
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

  // The undo toast and the notice hide themselves after a few seconds.
  $effect(() => {
    if (!lists.toast) return;
    const timer = setTimeout(() => lists.dismissToast(), TOAST_MS);
    return () => clearTimeout(timer);
  });
  $effect(() => {
    if (!notice) return;
    const timer = setTimeout(() => (notice = null), TOAST_MS);
    return () => clearTimeout(timer);
  });

  onMount(() => {
    const engineReady = loadLyrics()
      .then((loaded) => (engine = loaded))
      .catch((error: unknown) => {
        console.error(error);
        engineFailed = true;
      });
    const libraryReady = startLibrary();
    const bibleReady = startBible();
    preloadBackgrounds();
    const listsReady = lists.load(t('list.defaultTitle'));
    void restoreSession(Promise.all([engineReady, bibleReady, listsReady]));
    // First visit on this device: a sample service to present at once.
    void listsReady.then((firstRun) => {
      if (firstRun) void seedFirstRun(Promise.all([libraryReady, bibleReady]));
    });
    updates.start();
    // Background check of songs/manifest.json while the page is open. It
    // only updates IndexedDB and the search index; nothing on screen moves.
    const checkLibrary = () => void refreshLibrary();
    const libraryTimer = setInterval(checkLibrary, LIBRARY_CHECK_MS);
    window.addEventListener('online', checkLibrary);
    void loadRecent().then((r) => (recent = r));
    // A shared list's link (#list=...), now or when the address changes.
    void listsReady.then(() => openSharedFromHash());
    const onHash = () => void openSharedFromHash();
    window.addEventListener('hashchange', onHash);
    // Device songs, and again whenever the editor in another tab saves one.
    void reloadDeviceSongs();
    let deviceChannel: BroadcastChannel | null = null;
    try {
      deviceChannel = new BroadcastChannel(DEVICE_CHANNEL);
      deviceChannel.onmessage = () => void reloadDeviceSongs();
    } catch {
      // No BroadcastChannel: changes show after a reload.
    }
    void loadFavorites().then((f) => (favorites = f));
    void loadChurchTags().then((tags) => (churchTags = tags));
    // "Add to service list" from the device song list in another tab (task 1d-06).
    const stopAdds = listenForAdds((songIds) => {
      if (!lists.current) return null;
      lists.addSongs(songIds);
      return lists.current.title;
    });
    // Next on the last slide moves on to the next item, keeping Clear or Black.
    live.onEnd = () => goToNextItem(false);
    // A phone remote's commands (task 1c-04) do what the same keys do here.
    live.onCommand = onRemoteCommand;
    const stopLive = live.start();
    // Back to the room from before a reload, so joined screens stay joined.
    devices.resume();
    return () => {
      stopLive();
      clearInterval(libraryTimer);
      window.removeEventListener('online', checkLibrary);
      deviceChannel?.close();
      stopAdds();
      window.removeEventListener('hashchange', onHash);
      devices.close();
    };
  });

  /**
   * Reads the device songs again and forgets cached copies of them, so an
   * item in the list shows the edited lyrics next time it is opened. What
   * is on the output now does not change.
   */
  async function reloadDeviceSongs() {
    try {
      deviceSongs = await listDeviceSongs();
      const kept = Object.fromEntries(Object.entries(songCache).filter(([id]) => !id.startsWith('d_')));
      if (Object.keys(kept).length !== Object.keys(songCache).length) songCache = kept;
      const ids = (list?.items ?? []).flatMap((i) => (i.type === 'song' && i.songId.startsWith('d_') ? [i.songId] : []));
      void loadSongs(ids);
    } catch (error) {
      console.warn('Device songs unavailable', error);
    }
  }

  /** Ask the server for a newer song library; quiet when offline. */
  async function refreshLibrary() {
    try {
      const local = await loadLocal();
      const result = await refreshFromNetwork(local, import.meta.env.BASE_URL);
      if (result.updated) libraryRows = result.library.rows;
      libraryState = 'ready';
    } catch {
      // Offline or server trouble: keep what is on the device.
    }
  }

  // --- Crash recovery (task 1a-11) ---

  /**
   * Off until the saved state has been restored, so the empty start-up
   * state is not saved over it.
   */
  let restored = false;
  /** Passages that have been opened or shown, by key, so they can be saved. */
  const passageRefs = new Map<string, Reference>();

  function sourceOfKey(key: string): SlideSource | null {
    if (key.startsWith('item:')) return { kind: 'item', itemId: key.slice(5) };
    if (key.startsWith('song:')) return { kind: 'song', songId: key.slice(5) };
    const ref = passageRefs.get(key);
    return ref ? { kind: 'passage', ref } : null;
  }

  function sourceOfSelection(selection: Selection): SlideSource | null {
    if (!selection) return null;
    if (selection.kind === 'item') return { kind: 'item', itemId: selection.itemId };
    if (selection.kind === 'song') return { kind: 'song', songId: selection.song.id };
    return { kind: 'passage', ref: selection.ref };
  }

  // Remember passages as they are opened, so a live passage can be saved.
  $effect(() => {
    if (selected?.kind === 'passage') passageRefs.set(passageKey(selected.ref), selected.ref);
  });

  // Save the operator state on every change: open item, slide on screen,
  // Clear or Black, message, finished items.
  $effect(() => {
    const listId = list?.id ?? null;
    const open = sourceOfSelection(selected);
    const liveKey = live.itemKey;
    const index = live.index;
    const hide = live.hide;
    const message = live.message;
    const done = [...doneItemIds];
    if (!restored || listId === null) return;
    const source = liveKey ? sourceOfKey(liveKey) : null;
    const state: OperatorState = {
      listId,
      open,
      live: source ? { source, index, hide } : null,
      message,
      doneItemIds: done,
      savedAt: new Date().toISOString(),
    };
    void saveOperatorState($state.snapshot(state) as OperatorState);
  });

  /** Slides for a saved source, reading its song or book first. */
  async function slidesForSource(source: SlideSource): Promise<LiveSlide[] | null> {
    switch (source.kind) {
      case 'item': {
        const item = list?.items.find((i) => i.id === source.itemId);
        if (!item) return null;
        await loadItem(item);
        return slidesForItem(item);
      }
      case 'song': {
        const song = songCache[source.songId] ?? (await getSong(source.songId));
        return song ? build(song, song.order) : null;
      }
      case 'passage':
        passageRefs.set(passageKey(source.ref), source.ref);
        await loadBooks([source.ref]);
        return bibleSlides(source.ref);
    }
  }

  async function selectionFor(source: SlideSource): Promise<Selection> {
    switch (source.kind) {
      case 'item':
        return list?.items.some((i) => i.id === source.itemId) ? { kind: 'item', itemId: source.itemId } : null;
      case 'song': {
        const song = songCache[source.songId] ?? (await getSong(source.songId));
        return song ? { kind: 'song', song } : null;
      }
      case 'passage':
        return { kind: 'passage', ref: source.ref };
    }
  }

  /**
   * Put back what the operator had after a reload or crash: the same list
   * item open, the same slide on screen with the same Clear or Black, the
   * message, and the finished items. An output window that stayed open
   * receives it at once; a new one asks for it when it opens.
   */
  async function restoreSession(ready: Promise<unknown>) {
    try {
      const [state] = await Promise.all([loadOperatorState(), ready]);
      if (!state || state.listId !== lists.current?.id) return;
      doneItemIds = new Set(state.doneItemIds);
      if (state.open) selected = await selectionFor(state.open);
      if (state.live) {
        const slides = await slidesForSource(state.live.source);
        if (slides && slides.length > 0) {
          live.restore(sourceKey(state.live.source), slides, state.live.index, state.live.hide, state.message);
        }
      } else if (state.message) {
        live.setMessage(state.message);
      }
    } catch (error) {
      console.warn('Could not restore the last session', error);
    } finally {
      restored = true;
    }
  }

  /**
   * The first two songs of the library and one Bible passage (Psalm 23,
   * or John 3:16-18 if the translation has no Psalms), in the first list.
   */
  async function seedFirstRun(ready: Promise<unknown>) {
    await ready;
    const songIds = libraryRows.slice(0, 2).map((r) => r.id);
    const refs: Reference[] = [];
    if (manifest && bookIndex) {
      for (const text of ['PSA 23', 'JHN 3:16-18']) {
        const parsed = parseReference(bookIndex, text);
        if (!parsed) continue;
        const translation = manifest.id;
        await loadBooks([{ translation, book: parsed.book.id }]);
        const book = bookCache[bookCacheKey({ translation, book: parsed.book.id })];
        const ref = book ? resolveReference(translation, parsed, book) : null;
        if (ref) {
          refs.push(ref);
          break;
        }
      }
    }
    if (songIds.length > 0 || refs.length > 0) lists.seedSample(t('firstRun.sampleTitle'), songIds, refs);
  }

  /** Facts for the pre-service check that only this page knows. */
  async function gatherPreflight(): Promise<Omit<PreflightFacts, 'fontsLoaded' | 'storage'>> {
    const items = list?.items ?? [];
    await Promise.all(items.map((item) => loadItem(item)));
    const missingItems = items.filter((item) => slidesForItem(item) === null).map(titleOfItem);
    return {
      outputOpen: live.connected,
      songsOnDevice: libraryRows.length + deviceSongs.length,
      itemCount: items.length,
      missingItems,
      saveFailed: lists.saveProblem !== null,
    };
  }

  /** Use the library on this device at once; then check for a newer one. */
  async function startLibrary() {
    const local = await loadLocal();
    if (local) {
      libraryRows = local.rows;
      libraryState = 'ready';
    }
    try {
      const result = await refreshFromNetwork(local, import.meta.env.BASE_URL);
      if (result.updated) libraryRows = result.library.rows;
      libraryState = 'ready';
    } catch (error) {
      // Offline or server trouble: keep the local library if there is one.
      console.warn('Song library update check failed', error);
      if (!local) libraryState = 'unavailable';
    }
  }

  async function startBible() {
    // The list of translations is not needed to present, so it never holds up the start.
    void bible.translations((updated) => (translations = updated)).then((list) => (translations = list));
    try {
      manifest = await bible.manifest(DEFAULT_TRANSLATION, (updated) => (manifest = updated));
    } catch (error) {
      // Offline on the very first visit: songs still work, references are not recognised yet.
      console.warn('Bible manifest unavailable', error);
    }
  }

  // The second translation's manifest, whenever the choice changes (task 2a-01).
  $effect(() => {
    const id = prefs.secondTranslation;
    untrack(() => void loadSecondManifest(id));
  });

  async function loadSecondManifest(id: string | null) {
    if (!id) {
      secondManifest = null;
      return;
    }
    // A late answer for an earlier choice is ignored.
    const keep = (loaded: BibleManifest) => {
      if (prefs.secondTranslation === id) secondManifest = loaded;
    };
    try {
      keep(await bible.manifest(id, keep));
    } catch (error) {
      // Offline before this translation was ever loaded: passages show alone.
      console.warn('Second Bible translation unavailable', id, error);
      secondManifest = null;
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
    if (item) void loadItem(item);
  }

  /** Open the song and put its first slide on screen at once. */
  async function showNow(row: SearchRow) {
    const song = songCache[row.id] ?? (await getSong(row.id));
    if (!song) return;
    selected = { kind: 'song', song };
    live.show(`song:${row.id}`, build(song, song.order), 0);
    remember(row.id);
  }

  // --- Bible passages from the search box ---

  function findPassage(query: string): PassageHit | null {
    if (!bookIndex || !manifest) return null;
    const parsed = parseReference(bookIndex, query);
    if (!parsed) return null;
    const title = formatReference(parsed.book.name, parsed.chapter, parsed.verseStart, parsed.verseEnd, manifest.lang);
    return { title, parsed };
  }

  /** Start loading the book while the operator is still typing. */
  function preloadPassage(hit: PassageHit) {
    if (manifest) void loadBooks([{ translation: manifest.id, book: hit.parsed.book.id }]);
  }

  /** The stored reference for a hit once its book is here; null (with a notice) if it does not exist. */
  async function resolveHit(hit: PassageHit): Promise<Reference | null> {
    if (!manifest) return null;
    const translation = manifest.id;
    const key = bookCacheKey({ translation, book: hit.parsed.book.id });
    await loadBooks([{ translation, book: hit.parsed.book.id }]);
    const book = bookCache[key];
    if (!book) {
      showNotice(t('bible.unavailable'));
      return null;
    }
    const ref = resolveReference(translation, hit.parsed, book);
    if (!ref) showNotice(t('bible.noSuchVerse', { reference: hit.title }));
    return ref;
  }

  // --- Bible keyword search (task 2a-02) ---

  /** Verses shown for a word search; one more is asked for, to know if there are more. */
  const VERSE_LIMIT = 20;

  /**
   * Verses with every word of the query, in the list's translation. The
   * word index loads on the first search; the books of the hits load so
   * their text can be shown (from this device after the first time).
   */
  async function findVerses(query: string): Promise<VerseResults> {
    const none: VerseResults = { hits: [], more: false };
    if (!manifest) return none;
    const terms = queryTerms(query);
    if (terms.length === 0) return none;
    const translation = manifest.id;
    let words: WordIndex;
    try {
      words = await bible.words(translation);
    } catch (error) {
      // Offline before the index was ever downloaded: songs and references still work.
      console.warn('Bible word index unavailable', error);
      return none;
    }
    const numbers = words.search(terms, VERSE_LIMIT + 1);
    const places = numbers
      .slice(0, VERSE_LIMIT)
      .map((n) => words.place(n))
      .filter((p): p is VersePlace => p !== null);
    await loadBooks(places.map((p) => ({ translation, book: p.book })));
    const hits = places.flatMap((p): VerseHit[] => {
      const text = bookCache[bookCacheKey({ translation, book: p.book })]?.chapters[p.chapter - 1]?.[p.verse - 1];
      if (!text) return [];
      const ref: Reference = { translation, book: p.book, chapter: p.chapter, verseStart: p.verse, verseEnd: p.verse };
      return [{ key: `${p.book}.${p.chapter}.${p.verse}`, ref, title: referenceTitle(ref), pieces: markWords(text, terms) }];
    });
    return { hits, more: numbers.length > VERSE_LIMIT };
  }

  /** Enter on a verse found by words: add it to the list, like a reference. */
  function addVerse(hit: VerseHit) {
    lists.addBible(hit.ref);
    const added = lists.current?.items.at(-1);
    if (!selected && added) openListItem(added.id);
  }

  /** Shift+Enter on a verse found by words: open it and put it on screen. */
  function showVerse(hit: VerseHit) {
    selected = { kind: 'passage', ref: hit.ref };
    const passage = bibleSlides(hit.ref);
    if (passage) live.show(passageKey(hit.ref), passage, 0);
  }

  async function addPassage(hit: PassageHit) {
    const ref = await resolveHit(hit);
    if (!ref) return;
    lists.addBible(ref);
    const added = lists.current?.items.at(-1);
    if (!selected && added) openListItem(added.id);
  }

  /** Open the passage and put its first verse on screen. */
  async function showPassage(hit: PassageHit) {
    const ref = await resolveHit(hit);
    if (!ref) return;
    selected = { kind: 'passage', ref };
    const passage = bibleSlides(ref);
    if (passage) live.show(passageKey(ref), passage, 0);
  }

  /** Previous or next chapter: opens it in the middle panel; the screen does not change. */
  function openChapter(delta: number): (() => void) | null {
    if (!openRef || !openBook) return null;
    const target = chapterReference(openRef, openRef.chapter + delta, openBook);
    return target ? () => (selected = { kind: 'passage', ref: target }) : null;
  }

  function showNotice(message: string) {
    notice = { id: (notice?.id ?? 0) + 1, message };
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
      // Not in memory yet (rare): read it, then show.
      void loadItem(item).then(() => {
        const loaded = slidesForItem(item);
        if (loaded) live.show(itemKey(item.id), loaded, 0, reveal);
      });
    }
  }

  /**
   * A song's own tags, from the search index when it is there: collections
   * are built from the index, and a full song kept in memory may be from
   * before the library last updated.
   */
  function ownTags(song: Song): string[] {
    return rowById.get(song.id)?.g ?? song.tags;
  }

  /**
   * Lyric sheets for list items (task 2b-03), or the whole list for null:
   * songs in the service's order, Bible passages with their verses. The
   * print page opens in a new tab; this screen does not change.
   */
  async function printItems(itemIds: string[] | null) {
    const current = list;
    if (!current) return;
    const items = itemIds ? current.items.filter((i) => itemIds.includes(i.id)) : current.items;
    const first = items[0];
    if (!first) return;
    const opened = await openPrint(async () => {
      const lyrics = engine ?? (await loadLyrics());
      await Promise.all(items.map((item) => loadItem(item)));
      const sheets: Sheet[] = [];
      for (const item of items) {
        if (item.type === 'song') {
          const song = songCache[item.songId];
          if (song) {
            // Chords moved for this service (task 2c-01).
            const steps = item.transpose ?? 0;
            const move = (chords: ChordAt[][] | null) => transposeChords(chords, steps, song.key, lyrics);
            const key = song.key && steps !== 0 ? lyrics.transposeKey(song.key, steps) : song.key;
            sheets.push(songSheet(song, lyrics.parse(song.lyrics), item.order, move, key));
          }
          continue;
        }
        const chapter = bookCache[bookCacheKey(item.ref)]?.chapters[item.ref.chapter - 1];
        if (!chapter) continue;
        const { lang } = bookInfo(item.ref);
        const digits = (n: number) => (lang === 'ne' ? toDevanagariDigits(String(n)) : String(n));
        sheets.push(passageSheet(referenceTitle(item.ref), chapter, item.ref.verseStart, item.ref.verseEnd, digits));
      }
      return { title: itemIds ? titleOfItem(first) : current.title, sheets };
    });
    if (!opened) showNotice(t('print.blocked'));
  }

  /**
   * Moving the open song's chords for this service (task 2c-01): only for
   * a song in the list (the item keeps the steps) that has chords.
   */
  const openTranspose = $derived.by(() => {
    const item = openItem;
    if (item?.type !== 'song' || !openSong || !engine || !songSlides.some((s) => s.chords)) return null;
    const steps = item.transpose ?? 0;
    const key = openSong.key;
    const sign = steps > 0 ? `+${steps}` : String(steps);
    const shown = key ? (steps === 0 ? key : `${key} → ${engine.transposeKey(key, steps)}`) : steps === 0 ? '0' : sign;
    return { steps, shown: localDigits(shown), onchange: (next: number) => lists.setTranspose(item.id, next) };
  });

  /** The church's tags on one song changed in the Tags popover: saved on this device at once. */
  function changeChurchTags(song: Song, tags: string[]) {
    churchTags = setChurchTags(churchTags, { id: song.id, g: ownTags(song) }, tags);
    void saveChurchTags(churchTags).catch((error: unknown) => console.warn('Could not save tags', error));
  }

  function onToggleFavorite(id: string) {
    favorites = toggleFavorite(favorites, id);
    void saveFavorites($state.snapshot(favorites));
  }

  function run(action: KeyAction) {
    switch (action.type) {
      case 'focusSearch':
        return search.focus();
      case 'shortcutHelp':
        return shortcuts.open();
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
        if (openRef) {
          // In a passage, 1 to 9 jump to that verse; C and R do nothing.
          if (action.type !== 'jumpVerse') return;
          const n = action.n;
          const target = passageSlides.findIndex((s) => s.verseStart <= n && n <= s.verseEnd);
          if (target !== -1) live.show(openKey, slides, target);
          return;
        }
        const matches = action.type === 'jumpVerse' ? matchVerse(action.n) : matchKind(action.kind);
        const liveIndex = live.itemKey === openKey ? live.index : -1;
        const target = jumpTarget(songSlides, liveIndex, matches);
        if (target !== null) live.show(openKey, slides, target);
        return;
      }
    }
  }

  /** Commands from a phone remote act on what is on screen (task 1c-04). */
  function onRemoteCommand(command: CmdMessage) {
    switch (command.action) {
      case 'next':
        return run({ type: 'next' });
      case 'back':
        return live.back();
      case 'goto':
        return live.goto(command.slideIndex);
      case 'jump':
        return live.jump(command.section);
      case 'hide':
        return live.setHide(command.value);
    }
  }

  // Remotes show the title of what is on screen.
  $effect(() => {
    const key = live.itemKey;
    const source = key ? sourceOfKey(key) : null;
    let title: string | null = null;
    if (source?.kind === 'item') {
      const item = list?.items.find((i) => i.id === source.itemId);
      title = item ? titleOfItem(item) : null;
    } else if (source?.kind === 'song') {
      title = titleOfSong(source.songId);
    } else if (source?.kind === 'passage') {
      title = referenceTitle(source.ref);
    }
    untrack(() => live.setTitle(title));
  });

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

  function chooseLocale(locale: Locale) {
    setLocale(locale);
    setPrefs({ locale });
  }
</script>

<svelte:window onkeydown={onKeydown} />

<div class="screen" class:focus={prefs.focus} class:rail={railShown}>
  <header class="topbar">
    <span class="app-name">{t('app.name')}</span>
    <QuickSearch
      bind:this={search}
      {index}
      {churchTags}
      {recent}
      {favorites}
      onadd={addToList}
      onshownow={showNow}
      ontogglefavorite={onToggleFavorite}
      {findPassage}
      onaddpassage={(hit) => void addPassage(hit)}
      onshowpassage={(hit) => void showPassage(hit)}
      onpassagehint={preloadPassage}
      {findVerses}
      onverseshint={() => {
        // The library loads it once; a failure is retried on the next search.
        if (manifest) bible.words(manifest.id).catch(() => {});
      }}
      onaddverse={addVerse}
      onshowverse={showVerse}
      onreportmissing={sendMissing}
    />
    <div class="topbar-end">
      <!-- Language and theme open the right-hand group, set apart from the
           service controls by a thin line. -->
      <LookControls
        light={prefs.theme === 'light'}
        ontheme={() => setPrefs({ theme: prefs.theme === 'light' ? 'dark' : 'light' })}
        onlocale={chooseLocale}
      />
      <span class="topbar-divider" aria-hidden="true"></span>
      {#if devices.keys}
        <!-- Other screens and phones (task 1c-02): how many, or that the connection is lost. -->
        <button
          type="button"
          class="devices-chip"
          class:lost={devices.status !== 'open'}
          onclick={() => devicesDialog?.open()}
          >{devices.status === 'open'
            ? t('devices.chip', { n: localDigits(live.deviceCounts.display + live.deviceCounts.remote) })
            : t('devices.chipOff')}</button
        >
      {/if}
      <Clock />
      <SettingsMenu
        compact={compactBar}
        focus={prefs.focus}
        onfocus={() => setPrefs({ focus: !prefs.focus })}
        onshortcuts={() => shortcuts.open()}
        onpreflight={() => preflightDialog.open()}
        ondevices={() => devicesDialog?.open()}
        canInstall={updates.canInstall}
        oninstall={() => void updates.install()}
      />
    </div>
  </header>

  {#if !prefs.focus}
    <ServiceList
      {lists}
      titleOf={titleOfItem}
      onshare={shareCurrentList}
      selectedItemId={selected?.kind === 'item' ? selected.itemId : null}
      {liveItemId}
      {doneItemIds}
      onopen={openListItem}
      onfocussearch={() => search.focus()}
      onprint={(ids) => void printItems(ids)}
    />
  {/if}

  <main class="middle">
    {#if libraryState === 'unavailable'}
      <p class="warning" role="alert">{t('library.unavailable')}</p>
    {/if}
    {#if engineFailed}
      <p class="warning" role="alert">{t('error.lyricsEngine')}</p>
    {/if}

    {#if openRef && openKey}
      {#if passageSlides.length > 0}
        <BiblePanel
          {live}
          itemKey={openKey}
          title={referenceTitle(openRef)}
          translationName={manifest?.id === openRef.translation ? manifest.name : openRef.translation}
          translations={translations.filter((tr) => tr.id !== openRef.translation)}
          second={prefs.secondTranslation}
          onsecond={(id) => setPrefs({ secondTranslation: id })}
          {slides}
          labels={tileLabels}
          {settings}
          onsettings={(change) => lists.setSettings(change)}
          onprevious={openChapter(-1)}
          onnext={openChapter(1)}
        />
      {:else if bookFailed.has(bookCacheKey(openRef))}
        <p class="warning" role="alert">{t('bible.unavailable')}</p>
      {:else}
        <p class="nothing-open">{t('bible.loading')}</p>
      {/if}
    {:else if openSong && openKey}
      <header class="title-row">
        <h1>{openSong.title}</h1>
        <span class="title-tools">
          <!-- The tune link (task 2b-02): opened only by a click, in a new tab;
               never by itself, and never on the projector or other screens. -->
          {#if openSong.tuneUrl && isTuneUrl(openSong.tuneUrl)}
            <a
              class="tune"
              href={openSong.tuneUrl.trim()}
              target="_blank"
              rel="noopener noreferrer"
              title={t('tune.title', { site: tuneHost(openSong.tuneUrl) })}>{t('tune.link')} ↗</a
            >
          {/if}
          <!-- Public songs only: a device song never leaves the device (hard rule 4). -->
          {#if openSong.id.startsWith('s_')}
            <button type="button" class="report" onclick={() => openSong && reportDialog?.open(openSong.title)}
              >{t('report.button')}</button
            >
          {/if}
          <TagsPopover
            own={ownTags(openSong)}
            church={churchTags[openSong.id] ?? []}
            suggestions={tagNames}
            onchange={(tags) => openSong && changeChurchTags(openSong, tags)}
          />
          <DisplayPopover
            kind="song"
            {settings}
            onchange={(change) => lists.setSettings(change)}
            transpose={openTranspose}
          />
        </span>
      </header>
      <JumpChips {live} itemKey={openKey} slides={songSlides} />
      <SlideTiles {live} itemKey={openKey} {slides} labels={tileLabels} />
    {:else}
      {#if !prefs.tipsDismissed}
        <FirstRunTips ondismiss={() => setPrefs({ tipsDismissed: true })} />
      {/if}
      <p class="nothing-open">{libraryState === 'loading' ? t('library.loading') : t('operator.nothingOpen')}</p>
    {/if}

    {#if list && list.items.length > 0}
      <UpNext
        nextTitle={upNextItem ? titleOfItem(upNextItem) : null}
        ongonext={() => goToNextItem(true)}
      />
    {/if}
  </main>

  {#if railShown}
    <!-- The rail keeps the live state visible (hard rule 7). -->
    <LiveRail {live} {canAdvance} onexpand={expandLive} />
  {:else}
    <LivePanel
      {live}
      {canAdvance}
      background={settings.background}
      onbackground={(background) => lists.setSettings({ background })}
      oncollapse={collapseLive}
    />
  {/if}

  <footer class="footer" class:quiet={footerQuiet}>
    {#if !prefs.focus && footerQuiet}
      <!-- Shortcut hints only while the footer has no status or toast to show (task 1d-02). -->
      <ShortcutStrip onhelp={() => shortcuts.open()} />
    {/if}
    {#if updates.updateReady && !live.connected}
      <!-- Never shown while presenting, and never applied without this button (hard rule 5). -->
      <div class="update" role="status">
        <span>{t('update.ready')}</span>
        <button type="button" onclick={() => updates.applyUpdate()}>{t('update.now')}</button>
      </div>
    {/if}
    {#if lists.saveProblem}
      <!-- Stays until a save works again: changes made meanwhile would be lost. -->
      <p class="save-problem" role="alert">
        {lists.saveProblem === 'full' ? t('storage.full') : t('storage.failed')}
      </p>
    {/if}
    {#if notice}
      <div class="toast" role="status">
        <span>{notice.message}</span>
      </div>
    {:else if lists.toast}
      <div class="toast" role="status">
        <span>{lists.toast.message}</span>
        {#if lists.toast.canUndo}
          <button type="button" onclick={() => lists.undo()}>{t('common.undo')}</button>
        {/if}
      </div>
    {/if}
  </footer>
</div>

<ShortcutsDialog bind:this={shortcuts} />
<ReportDialog bind:this={reportDialog} onsend={sendReport} />
<ShareDialog bind:this={shareDialog} {api} />
<DevicesDialog bind:this={devicesDialog} {devices} {live} />
<ReceivedListDialog bind:this={receivedDialog} hasSong={(id) => rowById.has(id)} onadd={addReceived} />
<PreflightDialog bind:this={preflightDialog} gather={gatherPreflight} />

<style>
  .screen {
    display: grid;
    grid-template-columns: var(--left-panel) minmax(0, 1fr) var(--right-panel);
    grid-template-rows: var(--topbar-height) minmax(0, 1fr) 40px;
    height: 100vh;
  }

  /* Focus mode hides the service list; the live rail gives the panel's room to the slides. */
  .screen.focus {
    grid-template-columns: minmax(0, 1fr) var(--right-panel);
  }

  .screen.rail {
    grid-template-columns: var(--left-panel) minmax(0, 1fr) var(--live-rail);
  }

  .screen.focus.rail {
    grid-template-columns: minmax(0, 1fr) var(--live-rail);
  }

  /* Narrow laptops and tablets: a slimmer service list (task 1d-04). */
  @media (max-width: 1100px) {
    .screen {
      --left-panel: 220px;
    }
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

  .devices-chip {
    height: var(--control-sm);
    padding: 0 var(--space-3);
    background: transparent;
    color: var(--text-muted);
    border: 1px solid var(--line-strong);
    border-radius: 999px;
    font-size: var(--text-secondary);
    cursor: pointer;
  }

  .devices-chip.lost {
    color: var(--danger);
    border-color: var(--danger);
  }

  .topbar-end {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: var(--space-4);
  }

  .topbar-divider {
    width: 1px;
    height: 20px;
    background: var(--line-strong);
  }

  .update {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    margin-right: auto;
    color: var(--text-muted);
  }

  .update button {
    height: 28px;
    padding: 0 var(--space-4);
    background: var(--raised);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    cursor: pointer;
  }

  .save-problem {
    margin: 0 auto 0 0;
    color: var(--danger);
    font-weight: 600;
  }

  .topbar button {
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

  .title-tools {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }

  /* The tune link beside a song's title (task 2b-02). */
  .tune {
    display: inline-flex;
    align-items: center;
    height: var(--control-sm);
    padding: 0 var(--space-3);
    color: var(--accent);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    font-size: var(--text-secondary);
    font-weight: 600;
    text-decoration: none;
    white-space: nowrap;
  }

  .tune:hover {
    border-color: var(--line-strong);
  }

  .report {
    height: var(--control-sm);
    padding: 0 var(--space-3);
    background: transparent;
    color: var(--text-muted);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    font-size: var(--text-secondary);
    cursor: pointer;
  }

  .report:hover {
    color: var(--text);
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

  /* Below 700px wide (phones) the panels stack (docs/DESIGN.md section 2).
     Between 700 and 1100px the live panel is a rail instead. */
  @media (max-width: 700px) {
    .screen,
    .screen.focus,
    .screen.rail,
    .screen.focus.rail {
      grid-template-columns: 1fr;
      grid-template-rows: auto;
      height: auto;
    }

    .topbar {
      flex-wrap: wrap;
      gap: var(--space-3);
      padding: var(--space-3) var(--space-4);
    }

    .app-name {
      order: 1;
    }

    .topbar-end {
      order: 2;
      gap: var(--space-2);
    }

    /* On a phone the search takes a full row under the name and clock. */
    .topbar > :global(.search) {
      order: 3;
      width: 100%;
    }

    .middle {
      overflow: visible;
    }

    /* No keyboard on a phone, and no room on a narrow window. */
    .footer > :global(.strip) {
      display: none;
    }

    .footer {
      position: sticky;
      bottom: 0;
      min-height: 40px;
    }

    /* With nothing to say it would only cover the page while scrolling. */
    .footer.quiet {
      display: none;
    }
  }
</style>
