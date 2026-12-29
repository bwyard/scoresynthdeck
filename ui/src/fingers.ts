import type { DeckEvent } from './types/DeckEvent';

const VELOCITY = 0.8;

type Held = { readonly part: number; readonly note: number };

/** Remembers which key every finger, mouse or computer key holds, so that the right one is let go. */
export const createFingers = (play: (event: DeckEvent, by: string) => void) => {
  let held: ReadonlyMap<string, Held> = new Map();

  const letGo = (by: string) => {
    const was = held.get(by);
    if (!was) return;
    held = new Map([...held].filter(([other]) => other !== by));
    play({ kind: 'noteOff', ...was }, by);
  };

  return {
    letGo,
    letAllGo: () => {
      [...held.keys()].forEach(letGo);
    },
    press: (by: string, part: number, note: number) => {
      letGo(by);
      held = new Map([...held, [by, { part, note }]]);
      play({ kind: 'noteOn', part, note, velocity: VELOCITY }, by);
    },
    partOf: (by: string) => held.get(by)?.part,
  };
};
