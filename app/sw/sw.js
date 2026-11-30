// Service worker: keeps the whole app on the device, so it works with no
// internet after one visit (task 1a-12, PLAN.md section 5).
//
// The build (vite.config.ts, offlinePlugin) replaces the two placeholders
// below with this build's version and its list of files. Plain JavaScript,
// because a service worker is loaded on its own, outside the app bundle.
//
// Rules:
// - Install stores every file of this build. A new build installs beside
//   the old one and WAITS: it takes over only when the operator presses
//   "Update now" (CLAUDE.md hard rule 5: never reload during a service).
// - Pages, scripts, fonts, images, songs, and Bible books come from the
//   device first. Nothing on the path from a click to a slide waits for
//   the network (hard rule 1).
// - The song and Bible manifests and the song library files are asked of
//   the network first when online, so updates are noticed, with the
//   stored copy as the fallback.

const VERSION = '__VERSION__';
const FILES = __FILES__;
const CACHE = `webpresent-${VERSION}`;

/** Files whose newest copy matters more than speed. */
const NETWORK_FIRST = /(?:^|\/)(?:songs\/(?:manifest|index|all)\.json|bible\/[^/]+\/manifest\.json)$/;

self.addEventListener('install', (event) => {
  event.waitUntil(
    caches.open(CACHE).then((cache) =>
      // `cache: 'reload'` skips the HTTP cache, so the stored copy is this build's.
      cache.addAll(FILES.map((file) => new Request(file, { cache: 'reload' }))),
    ),
  );
  // No skipWaiting() here: an update waits for the operator.
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches
      .keys()
      .then((keys) => Promise.all(keys.filter((k) => k.startsWith('webpresent-') && k !== CACHE).map((k) => caches.delete(k))))
      .then(() => self.clients.claim()),
  );
});

self.addEventListener('message', (event) => {
  // Sent by the page when the operator presses "Update now".
  if (event.data && event.data.type === 'skip-waiting') self.skipWaiting();
});

self.addEventListener('fetch', (event) => {
  const request = event.request;
  if (request.method !== 'GET') return;
  const url = new URL(request.url);
  if (url.origin !== self.location.origin) return;

  const path = url.pathname.slice(new URL(self.registration.scope).pathname.length);

  if (request.mode === 'navigate') {
    // "/" is the operator page; output.html is the projector page.
    const page = path === '' || path.endsWith('/') ? 'index.html' : path;
    event.respondWith(fromCacheFirst(new Request(page)).catch(() => fetch(request)));
    return;
  }

  if (NETWORK_FIRST.test(path)) {
    event.respondWith(fromNetworkFirst(request));
    return;
  }

  event.respondWith(fromCacheFirst(request));
});

async function fromCacheFirst(request) {
  const cached = await caches.match(request, { ignoreSearch: true, ignoreVary: true });
  return cached ?? fetch(request);
}

async function fromNetworkFirst(request) {
  try {
    const response = await fetch(request);
    if (response.ok) {
      const cache = await caches.open(CACHE);
      await cache.put(request, response.clone());
    }
    return response;
  } catch (error) {
    const cached = await caches.match(request, { ignoreSearch: true, ignoreVary: true });
    if (cached) return cached;
    throw error;
  }
}
