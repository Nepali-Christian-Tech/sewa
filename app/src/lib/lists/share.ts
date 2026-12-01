// Sharing a service list by link (task 1c-01; docs/DATA_SHAPES.md section 4).
// Pure functions: what is sent, what a received list becomes, and links.
//
// A shared song item carries its id and title, never lyrics: a device-only
// song's text stays on the device (CLAUDE.md hard rule 4). The receiver
// sees the title marked "not in your library" for songs it does not have.
import type { Reference } from '../bible/types';
import { newItemId, newListId } from './ops';
import { DEFAULT_SETTINGS, type ListSettings, type ServiceList } from './types';

export type SharedItem =
  | { type: 'song'; songId: string; library: 'public' | 'device'; title: string; order: string[] | null }
  | { type: 'bible'; ref: Reference };

/** As the server keeps it (server/src/lists.rs). */
export interface SharedList {
  title: string;
  date: string;
  items: SharedItem[];
  settings: ListSettings;
}

/**
 * What is sent. `titleOf` gives a song's title (from the library, this
 * device, or the title the item came with); only fields listed here are
 * copied, so nothing else can travel by accident.
 */
export function toShared(list: ServiceList, titleOf: (songId: string, fallback?: string) => string): SharedList {
  return {
    title: list.title,
    date: list.date,
    items: list.items.map((item): SharedItem => {
      if (item.type === 'bible') return { type: 'bible', ref: { ...item.ref } };
      return {
        type: 'song',
        songId: item.songId,
        library: item.library,
        title: titleOf(item.songId, item.title).slice(0, 200),
        order: item.order ? [...item.order] : null,
      };
    }),
    // A video or own image is a file on this laptop (tasks 2d-01, 2d-02): the receiver gets the default.
    settings: {
      ...list.settings,
      background:
        list.settings.background.type === 'video' || list.settings.background.type === 'custom'
          ? { ...DEFAULT_SETTINGS.background }
          : { ...list.settings.background },
    },
  };
}

/** A received list as a new list on this device: new ids, titles kept for missing songs. */
export function fromShared(shared: SharedList, now = new Date().toISOString()): ServiceList {
  return {
    id: newListId(),
    title: shared.title,
    date: shared.date,
    items: shared.items.map((item) =>
      item.type === 'bible'
        ? { id: newItemId(), type: 'bible', ref: { ...item.ref } }
        : {
            id: newItemId(),
            type: 'song',
            songId: item.songId,
            library: item.library,
            order: item.order,
            title: item.title,
          },
    ),
    settings: { ...shared.settings },
    updatedAt: now,
  };
}

/** `#list=<id>` in the address, or null. */
export function sharedIdFromHash(hash: string): string | null {
  const match = /^#list=([a-z0-9]{4,20})$/.exec(hash);
  return match?.[1] ?? null;
}

/** The link to send: the operator page with `#list=<id>`. */
export function shareLink(pageUrl: string, id: string): string {
  return `${pageUrl.split('#')[0]}#list=${id}`;
}

/** Opens WhatsApp (app or web) with the text ready to send. */
export function whatsappLink(text: string): string {
  return `https://wa.me/?text=${encodeURIComponent(text)}`;
}
