import { isLiveMessage, type LiveMessage } from './messages';

/** One channel name for every window of the app in this browser. */
const CHANNEL_NAME = 'webpresent-live';

export interface LiveChannel {
  send(message: LiveMessage): void;
  close(): void;
}

/**
 * Open the local live channel. BroadcastChannel delivers to every other
 * same-origin window or tab, never back to the sender, and never over the
 * network (CLAUDE.md hard rule 1).
 */
export function openLiveChannel(onMessage: (message: LiveMessage) => void): LiveChannel {
  const channel = new BroadcastChannel(CHANNEL_NAME);
  channel.onmessage = (event: MessageEvent<unknown>) => {
    if (isLiveMessage(event.data)) onMessage(event.data);
  };
  return {
    // postMessage copies the object (structured clone). A Svelte $state
    // proxy cannot be copied this way, so callers must pass plain data,
    // using $state.snapshot(...) if the data came from $state.
    send: (message) => channel.postMessage(message),
    close: () => channel.close(),
  };
}
