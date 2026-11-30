// Offline and install (task 1a-12): registers the service worker, notices
// a new version waiting, and keeps the browser's install offer.
//
// A new version never takes over by itself. `updateReady` turns on, the
// page shows a quiet prompt (only while not presenting), and only the
// operator's "Update now" makes it reload (CLAUDE.md hard rule 5).

/** Chrome and Edge's install offer. Not in TypeScript's DOM types yet. */
interface BeforeInstallPromptEvent extends Event {
  prompt(): Promise<void>;
  userChoice: Promise<{ outcome: 'accepted' | 'dismissed' }>;
}

/** How often an open page asks the server whether a new version exists. */
const UPDATE_CHECK_MS = 60 * 60 * 1000;

export class AppUpdates {
  /** A new version is installed and waiting for the operator. */
  updateReady = $state(false);
  /** The browser offers to install the app. */
  canInstall = $state(false);

  #waiting: ServiceWorker | null = null;
  #installOffer: BeforeInstallPromptEvent | null = null;
  #reloadWhenReady = false;

  /** Only in a production build: in development the service worker would hide code changes. */
  start(enabled = import.meta.env.PROD) {
    window.addEventListener('beforeinstallprompt', (event) => {
      event.preventDefault(); // offer it from our own button instead of the browser bar
      this.#installOffer = event as BeforeInstallPromptEvent;
      this.canInstall = true;
    });
    window.addEventListener('appinstalled', () => {
      this.#installOffer = null;
      this.canInstall = false;
    });

    if (!enabled || !('serviceWorker' in navigator)) return;
    void this.#register();
  }

  async #register() {
    const container = navigator.serviceWorker;
    try {
      const registration = await container.register(`${import.meta.env.BASE_URL}sw.js`);
      // A version that finished installing while no page was open.
      if (registration.waiting && container.controller) this.#offer(registration.waiting);
      registration.addEventListener('updatefound', () => {
        const worker = registration.installing;
        worker?.addEventListener('statechange', () => {
          // "installed" with a controller present means an update, not the first install.
          if (worker.state === 'installed' && container.controller) this.#offer(worker);
        });
      });
      container.addEventListener('controllerchange', () => {
        if (this.#reloadWhenReady) window.location.reload();
      });
      const check = () => void registration.update().catch(() => {});
      setInterval(check, UPDATE_CHECK_MS);
      window.addEventListener('online', check);
    } catch (error) {
      console.warn('Offline support is not available in this browser', error);
    }
  }

  #offer(worker: ServiceWorker) {
    this.#waiting = worker;
    this.updateReady = true;
  }

  /** The operator pressed "Update now": switch to the new version and reload. */
  applyUpdate() {
    if (!this.#waiting) return;
    this.#reloadWhenReady = true;
    this.#waiting.postMessage({ type: 'skip-waiting' });
  }

  /** The operator pressed "Install app". */
  async install() {
    const offer = this.#installOffer;
    if (!offer) return;
    await offer.prompt();
    const choice = await offer.userChoice;
    if (choice.outcome === 'accepted') {
      this.#installOffer = null;
      this.canInstall = false;
    }
  }
}
