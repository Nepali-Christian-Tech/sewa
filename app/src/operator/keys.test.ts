import { describe, expect, it } from 'vitest';
import { keyToAction, type KeyInput } from './keys';

function press(key: string, code: string, extra: Partial<KeyInput> = {}): KeyInput {
  return { key, code, ctrlKey: false, altKey: false, metaKey: false, repeat: false, editable: false, ...extra };
}

describe('keyToAction', () => {
  it('maps next and back keys', () => {
    for (const [key, code] of [[' ', 'Space'], ['ArrowRight', 'ArrowRight'], ['ArrowDown', 'ArrowDown'], ['PageDown', 'PageDown']] as const) {
      expect(keyToAction(press(key, code))).toEqual({ type: 'next' });
    }
    for (const key of ['ArrowLeft', 'ArrowUp', 'PageUp']) {
      expect(keyToAction(press(key, key))).toEqual({ type: 'back' });
    }
  });

  it('maps jumps and hide toggles', () => {
    expect(keyToAction(press('3', 'Digit3'))).toEqual({ type: 'jumpVerse', n: 3 });
    expect(keyToAction(press('7', 'Numpad7'))).toEqual({ type: 'jumpVerse', n: 7 });
    expect(keyToAction(press('c', 'KeyC'))).toEqual({ type: 'jumpKind', kind: 'c' });
    expect(keyToAction(press('r', 'KeyR'))).toEqual({ type: 'jumpKind', kind: 'b' });
    expect(keyToAction(press('t', 'KeyT'))).toEqual({ type: 'toggleHide', value: 'clear' });
    expect(keyToAction(press('b', 'KeyB'))).toEqual({ type: 'toggleHide', value: 'black' });
    expect(keyToAction(press('/', 'Slash'))).toEqual({ type: 'focusSearch' });
    expect(keyToAction(press('?', 'Slash'))).toEqual({ type: 'shortcutHelp' });
  });

  it('works with a Nepali keyboard layout (uses the physical key)', () => {
    expect(keyToAction(press('छ', 'KeyC'))).toEqual({ type: 'jumpKind', kind: 'c' });
    expect(keyToAction(press('२', 'Digit2'))).toEqual({ type: 'jumpVerse', n: 2 });
  });

  it('ignores 0, other keys, modifiers, and typing in text fields', () => {
    expect(keyToAction(press('0', 'Digit0'))).toBeNull();
    expect(keyToAction(press('x', 'KeyX'))).toBeNull();
    expect(keyToAction(press('c', 'KeyC', { ctrlKey: true }))).toBeNull();
    expect(keyToAction(press('r', 'KeyR', { metaKey: true }))).toBeNull();
    expect(keyToAction(press(' ', 'Space', { editable: true }))).toBeNull();
  });

  it('falls back to the typed character when there is no key code', () => {
    expect(keyToAction(press('/', ''))).toEqual({ type: 'focusSearch' });
    expect(keyToAction(press('C', ''))).toEqual({ type: 'jumpKind', kind: 'c' });
    expect(keyToAction(press('4', ''))).toEqual({ type: 'jumpVerse', n: 4 });
    expect(keyToAction(press(' ', ''))).toEqual({ type: 'next' });
    expect(keyToAction(press('छ', ''))).toBeNull();
  });

  it('maps Ctrl+Z and Cmd+Z to undo, but not while typing', () => {
    expect(keyToAction(press('z', 'KeyZ', { ctrlKey: true }))).toEqual({ type: 'undo' });
    expect(keyToAction(press('z', 'KeyZ', { metaKey: true }))).toEqual({ type: 'undo' });
    expect(keyToAction(press('z', 'KeyZ', { ctrlKey: true, editable: true }))).toBeNull();
    expect(keyToAction(press('z', 'KeyZ'))).toBeNull();
  });

  it('ignores a held key repeating', () => {
    expect(keyToAction(press('t', 'KeyT', { repeat: true }))).toBeNull();
    expect(keyToAction(press(' ', 'Space', { repeat: true }))).toBeNull();
  });
});
