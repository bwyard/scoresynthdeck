import { invoke } from '@tauri-apps/api/core';

export type DeckEvent =
  | { kind: 'noteOn'; part: number; note: number; velocity: number }
  | { kind: 'noteOff'; part: number; note: number }
  | { kind: 'sound'; part: number; sound: number }
  | { kind: 'knob'; part: number; knob: number; value: number }
  | { kind: 'allOff' };

export type Part = { sound: number; knobs: number[]; note: number };
export type Sound = { name: string; labels: string[]; knobs: number[] };
export type Everything = { sounds: Sound[]; parts: Part[]; problem: string | null };
export type Status = { keyboards: string[]; buffer: number };

export const everything = () => invoke<Everything>('everything');
export const status = () => invoke<Status>('status');
export const play = (event: DeckEvent) => void invoke('play', { event });
export const record = (on: boolean) => invoke<boolean>('record', { on });
export const tape = (on: boolean) => invoke<boolean>('tape', { on });
export const save = () => invoke<string>('save');

/** Computer keys that play the piano, as semitones above the lowest key shown. */
export const PIANO_KEYS: Readonly<Record<string, number>> = {
  KeyA: 0,
  KeyW: 1,
  KeyS: 2,
  KeyE: 3,
  KeyD: 4,
  KeyF: 5,
  KeyT: 6,
  KeyG: 7,
  KeyY: 8,
  KeyH: 9,
  KeyU: 10,
  KeyJ: 11,
  KeyK: 12,
  KeyO: 13,
  KeyL: 14,
  KeyP: 15,
  Semicolon: 16,
};

/** What is printed on the computer key for a piano key, if it has one. */
export const letter = (above: number) => {
  const code = Object.keys(PIANO_KEYS).find((key) => PIANO_KEYS[key] === above);
  return code === 'Semicolon' ? ';' : (code?.slice(3) ?? '');
};

const BLACK: ReadonlySet<number> = new Set([1, 3, 6, 8, 10]);
export const isBlack = (note: number) => BLACK.has(note % 12);

/** The parts after an event. The same rule as in the Rust code. */
export const changed = (parts: Part[], sounds: Sound[], event: DeckEvent): Part[] => {
  if (event.kind === 'sound')
    return parts.map((part, at) =>
      at === event.part
        ? { ...part, sound: event.sound, knobs: [...(sounds[event.sound]?.knobs ?? part.knobs)] }
        : part,
    );
  if (event.kind === 'knob')
    return parts.map((part, at) =>
      at === event.part
        ? { ...part, knobs: part.knobs.map((value, knob) => (knob === event.knob ? event.value : value)) }
        : part,
    );
  return parts;
};
