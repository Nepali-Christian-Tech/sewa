// Adding songs to the current service list from another page (task 1d-06:
// "Add to service list" on the device song list in editor.html).
//
// The operator screen keeps its lists in memory and saves them on every
// change, so writing to IndexedDB behind its back would be overwritten.
// Instead this asks an open operator tab over BroadcastChannel to add the
// songs itself. Only when no operator answers is the stored list changed
// directly; the operator reads it on its next start.
import { addSong, createList, localDate, sortLists } from './ops';
import { loadCurrentId, loadLists, saveCurrentId, saveList } from './store';

export const ADD_CHANNEL = 'webpresent-add-songs';

export type AddMessage =
  | { type: 'add'; songIds: string[]; nonce: string }
  | { type: 'added'; nonce: string; title: string };

/**
 * How long to wait for an operator tab to answer. It answers within a few
 * milliseconds; the margin is for a busy old laptop. The wait is only felt
 * when no operator is open.
 */
const ANSWER_MS = 1500;

/**
 * Adds the songs to the current service list. Returns the list's title.
 * `defaultTitle` names a new list when this device has none yet.
 */
export async function addSongsToCurrentList(songIds: string[], defaultTitle: string): Promise<string> {
  const answered = await askOperator(songIds);
  if (answered !== null) return answered;
  return addToStoredList(songIds, defaultTitle);
}

function askOperator(songIds: string[]): Promise<string | null> {
  let channel: BroadcastChannel;
  try {
    channel = new BroadcastChannel(ADD_CHANNEL);
  } catch {
    return Promise.resolve(null); // no BroadcastChannel: write directly
  }
  const nonce = Math.random().toString(36).slice(2);
  return new Promise((resolve) => {
    const timer = setTimeout(() => {
      channel.close();
      resolve(null);
    }, ANSWER_MS);
    channel.onmessage = (event: MessageEvent<AddMessage>) => {
      if (event.data?.type !== 'added' || event.data.nonce !== nonce) return;
      clearTimeout(timer);
      channel.close();
      resolve(event.data.title);
    };
    channel.postMessage({ type: 'add', songIds, nonce } satisfies AddMessage);
  });
}

async function addToStoredList(songIds: string[], defaultTitle: string): Promise<string> {
  const [lists, currentId] = await Promise.all([loadLists(), loadCurrentId()]);
  let list = lists.find((l) => l.id === currentId) ?? sortLists(lists)[0] ?? null;
  if (!list) {
    list = createList(defaultTitle, localDate());
    await saveCurrentId(list.id);
  }
  for (const id of songIds) list = addSong(list, id);
  await saveList(list);
  return list.title;
}

/**
 * The operator's side: answers requests from other pages with the title
 * of the list the songs went into. Known limit: with the operator screen
 * open in two tabs, each one adds the songs.
 */
export function listenForAdds(add: (songIds: string[]) => string | null): () => void {
  let channel: BroadcastChannel;
  try {
    channel = new BroadcastChannel(ADD_CHANNEL);
  } catch {
    return () => {};
  }
  channel.onmessage = (event: MessageEvent<AddMessage>) => {
    const message = event.data;
    if (message?.type !== 'add' || !Array.isArray(message.songIds)) return;
    const title = add(message.songIds.filter((id) => typeof id === 'string'));
    if (title !== null) channel.postMessage({ type: 'added', nonce: message.nonce, title } satisfies AddMessage);
  };
  return () => channel.close();
}
