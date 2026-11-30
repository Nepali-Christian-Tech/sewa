// Keep the screen on while it shows slides (task 1c-03): a TV stick, a
// tablet, or a laptop would otherwise dim or sleep during a long sermon.
//
// The browser drops the lock whenever the page is hidden, so it is asked
// for again each time the page becomes visible. Browsers without the
// Screen Wake Lock API simply do without; nothing else depends on it.

interface WakeLockSentinelLike {
  release(): Promise<void>;
}

interface WakeLockLike {
  request(type: 'screen'): Promise<WakeLockSentinelLike>;
}

/** Starts keeping the screen on; returns a function that stops. */
export function keepScreenOn(): () => void {
  const wakeLock = (navigator as Navigator & { wakeLock?: WakeLockLike }).wakeLock;
  if (!wakeLock) return () => {};
  let sentinel: WakeLockSentinelLike | null = null;
  let stopped = false;

  const request = async () => {
    if (stopped || document.visibilityState !== 'visible') return;
    try {
      sentinel = await wakeLock.request('screen');
    } catch {
      // Refused (battery saver, or no permission): the screen may sleep.
    }
  };
  void request();
  document.addEventListener('visibilitychange', request);
  return () => {
    stopped = true;
    document.removeEventListener('visibilitychange', request);
    void sentinel?.release().catch(() => {});
  };
}
