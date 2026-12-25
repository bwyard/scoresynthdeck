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

const SHORTCUTS: Readonly<Record<string, Command>> = {
  Space: 'play',
  KeyR: 'record',
  KeyZ: 'octaveDown',
  KeyX: 'octaveUp',
  ArrowLeft: 'previousSound',
  ArrowRight: 'nextSound',
  Escape: 'back',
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

/** What is printed on the computer key for a piano key, if it has one. */
export const letter = (above: number) => {
  const code = PIANO[above];
  return code === 'Semicolon' ? ';' : (code?.replace('Key', '') ?? '');
};
