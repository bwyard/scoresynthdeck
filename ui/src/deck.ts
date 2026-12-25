import { invoke } from '@tauri-apps/api/core';

export type DeckEvent =
  | { kind: 'noteOn'; part: number; note: number; velocity: number }
  | { kind: 'noteOff'; part: number; note: number }
  | { kind: 'sound'; part: number; sound: number }
  | { kind: 'knob'; part: number; knob: number; value: number }
  | { kind: 'volume'; part: number; value: number }
  | { kind: 'allOff' };

export type Change =
  | { kind: 'tempo'; tempo: number }
  | { kind: 'bars'; bars: number }
  | { kind: 'step'; part: number; step: number; note: number | null }
  | { kind: 'mute'; layer: number; muted: boolean }
  | { kind: 'clear' };

export type Part = { sound: number; knobs: number[]; note: number; volume: number };
export type Sound = { name: string; labels: string[]; knobs: number[] };
export type Layer = { muted: boolean; sounds: string[] };
export type Song = {
  tempo: number;
  bars: number;
  steps: (number | null)[][];
  layers: Layer[];
  canUndo: boolean;
};
export type Everything = { sounds: Sound[]; parts: Part[]; song: Song; problem: string | null; device: boolean };

/** Something on the deck itself was touched. */
export type Control =
  | { kind: 'turn'; knob: number; by: number }
  | { kind: 'lowest'; note: number }
  | { kind: 'press'; button: string };

export const everything = () => invoke<Everything>('everything');
export const keyboards = () => invoke<string[]>('keyboards');
export const play = (event: DeckEvent) => void invoke('play', { event });
export const edit = (change: Change) => invoke<Song>('edit', { change });
export const undo = () => invoke<Song>('undo');
export const run = (countIn: boolean) => invoke<void>('run', { countIn });
export const stop = () => invoke<void>('stop');
export const click = (on: boolean) => void invoke('click', { on });
export const record = (on: boolean) => invoke<Song>('record', { on });
export const save = () => invoke<string>('save');
export const songs = () => invoke<string[]>('songs');
export const open = (name: string) => invoke<Everything>('open', { name });

export const STEPS = 16;
export const LOOPS = [1, 2, 4, 8];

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

const NAMES = ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#', 'B'];
export const noteName = (note: number) => `${NAMES[note % 12]}${Math.floor(note / 12) - 1}`;

const BLACK: ReadonlySet<number> = new Set([1, 3, 6, 8, 10]);
export const isBlack = (note: number) => BLACK.has(note % 12);

/** When a song was saved, from its name. */
export const savedAt = (name: string) =>
  new Date(Number(name.replace('song-', '')) * 1000).toLocaleString([], { dateStyle: 'medium', timeStyle: 'medium' });

const settled = (part: Part, sounds: Sound[], event: DeckEvent): Part => {
  if (event.kind === 'sound')
    return { ...part, sound: event.sound, knobs: [...(sounds[event.sound]?.knobs ?? part.knobs)] };
  if (event.kind === 'knob')
    return { ...part, knobs: part.knobs.map((value, knob) => (knob === event.knob ? event.value : value)) };
  if (event.kind === 'volume') return { ...part, volume: event.value };
  return part;
};

/** The parts after an event. The same rule as in the Rust code. */
export const changed = (parts: Part[], sounds: Sound[], event: DeckEvent): Part[] =>
  event.kind === 'allOff' ? parts : parts.map((part, at) => (at === event.part ? settled(part, sounds, event) : part));
