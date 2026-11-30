// Operator keyboard shortcuts (docs/DESIGN.md section 6).

export type KeyAction =
  | { type: 'next' }
  | { type: 'back' }
  | { type: 'jumpVerse'; n: number }
  | { type: 'jumpKind'; kind: 'c' | 'b' }
  | { type: 'toggleHide'; value: 'clear' | 'black' }
  | { type: 'focusSearch' }
  | { type: 'shortcutHelp' }
  | { type: 'undo' };

/** The parts of a KeyboardEvent the mapping needs. */
export interface KeyInput {
  key: string;
  code: string;
  ctrlKey: boolean;
  altKey: boolean;
  metaKey: boolean;
  /** Auto-repeat from a held key. Ignored, so holding T cannot flicker Clear. */
  repeat: boolean;
  /** True when focus is in a text field; shortcuts are ignored there. */
  editable: boolean;
}

const NEXT_KEYS = new Set(['ArrowRight', 'ArrowDown', 'PageDown']);
const BACK_KEYS = new Set(['ArrowLeft', 'ArrowUp', 'PageUp']);

/**
 * Map a key press to an operator action, or null if it is not a shortcut.
 *
 * Letters and digits use `code` (the physical key), not `key` (the typed
 * character), so shortcuts keep working when the computer's keyboard is set
 * to Nepali and the C key types `छ`. Some on-screen keyboards and remote
 * tools send no `code`; then the typed character is used instead.
 */
export function keyToAction(input: KeyInput): KeyAction | null {
  if (input.repeat || input.editable) return null;

  const code = input.code || codeFromKey(input.key);

  // Ctrl+Z (Cmd+Z on a Mac): undo the last service-list change.
  if ((input.ctrlKey || input.metaKey) && !input.altKey && code === 'KeyZ') return { type: 'undo' };
  if (input.ctrlKey || input.altKey || input.metaKey) return null;

  if (code === 'Space' || NEXT_KEYS.has(input.key)) return { type: 'next' };
  if (BACK_KEYS.has(input.key)) return { type: 'back' };
  // ? is Shift+/ on most layouts; check it before / (focus search).
  if (input.key === '?') return { type: 'shortcutHelp' };

  switch (code) {
    case 'Slash':
      return { type: 'focusSearch' };
    case 'KeyC':
      return { type: 'jumpKind', kind: 'c' };
    case 'KeyR':
      return { type: 'jumpKind', kind: 'b' };
    case 'KeyT':
      return { type: 'toggleHide', value: 'clear' };
    case 'KeyB':
      return { type: 'toggleHide', value: 'black' };
  }

  const digit = /^(?:Digit|Numpad)([1-9])$/.exec(code);
  if (digit) return { type: 'jumpVerse', n: Number(digit[1]) };

  return null;
}

/** Best guess at the physical key from the typed character (Latin layouts only). */
function codeFromKey(key: string): string {
  if (key === ' ') return 'Space';
  if (key === '/') return 'Slash';
  if (/^[a-z]$/i.test(key)) return `Key${key.toUpperCase()}`;
  if (/^[0-9]$/.test(key)) return `Digit${key}`;
  return '';
}

/** True when the event target is somewhere the user types text. */
export function isEditableTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  if (target.isContentEditable) return true;
  if (target instanceof HTMLTextAreaElement || target instanceof HTMLSelectElement) return true;
  if (target instanceof HTMLInputElement) {
    // Buttons, checkboxes and radios are not text fields.
    return !['button', 'checkbox', 'radio', 'range', 'reset', 'submit'].includes(target.type);
  }
  return false;
}
