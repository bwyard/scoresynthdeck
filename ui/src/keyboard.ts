import type { Command } from './commands';

export type Action =
  | { kind: 'key'; above: number }
  | { kind: 'pad'; pad: number }
  | { kind: 'command'; command: Command };

/** Computer keys that play the piano, from the lowest key shown. */
const PIANO = [
  'KeyA',
  'KeyW',
  'KeyS',
  'KeyE',
  'KeyD',
  'KeyF',
  'KeyT',
  'KeyG',
  'KeyY',
  'KeyH',
  'KeyU',
  'KeyJ',
  'KeyK',
  'KeyO',
  'KeyL',
  'KeyP',
  'Semicolon',
] as const;
const PADS = Array.from({ length: 8 }, (_, at) => `Digit${String(at + 1)}`);

export const SHORTCUTS: Readonly<Record<string, Command>> = {
  Space: 'play',
  KeyR: 'record',
  KeyM: 'microphone',
  KeyZ: 'octaveDown',
  KeyX: 'octaveUp',
  ArrowLeft: 'previousSound',
  ArrowRight: 'nextSound',
  Escape: 'back',
  F1: 'help',
  F2: 'panic',
};

const ACTIONS: ReadonlyMap<string, Action> = new Map<string, Action>([
  ...PIANO.map((code, above) => [code, { kind: 'key', above }] as const),
  ...PADS.map((code, at) => [code, { kind: 'pad', pad: at + 1 }] as const),
  ...Object.entries(SHORTCUTS).map(
    ([code, command]) => [code, { kind: 'command', command }] as const,
  ),
]);

type Pressed = Pick<KeyboardEvent, 'code' | 'ctrlKey' | 'altKey' | 'metaKey'>;

/** What a computer key does, if anything. */
export const actionOf = ({ code, ctrlKey, altKey, metaKey }: Pressed) =>
  ctrlKey || altKey || metaKey ? undefined : ACTIONS.get(code);

const KEY_NAMES: Readonly<Record<string, string>> = {
  ArrowLeft: '←',
  ArrowRight: '→',
  Escape: 'Esc',
};

/** What is printed on a computer key with a shortcut. */
export const keyName = (code: string) => KEY_NAMES[code] ?? code.replace('Key', '');

/** What is printed on the computer key for a piano key, if it has one. */
export const letter = (above: number) => {
  const code = PIANO[above];
  return code === 'Semicolon' ? ';' : (code?.replace('Key', '') ?? '');
};
