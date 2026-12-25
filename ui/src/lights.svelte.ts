import type { DeckEvent } from './types/DeckEvent';

const FLASH = 120;

type Light = { readonly part: number; readonly note: number };
type Lights = readonly Light[];

const isSame = (one: Light) => (other: Light) => one.part === other.part && one.note === other.note;
const without = (lights: Lights, light: Light): Lights =>
  lights.filter((other) => !isSame(light)(other));

/** Which keys and pads are lit, by hand or by the loop. */
export const createLights = () => {
  let live = $state.raw<Lights>([]);
  let loop = $state.raw<Lights>([]);

  return {
    isLit: (part: number, note: number) => [...live, ...loop].some(isSame({ part, note })),
    follow: (event: DeckEvent) => {
      if (event.kind === 'noteOn') live = [...without(live, event), event];
      if (event.kind === 'noteOff') live = without(live, event);
    },
    flash: (part: number, note: number) => {
      const light = { part, note };
      loop = [...loop, light];
      setTimeout(() => {
        loop = loop.filter((other) => other !== light);
      }, FLASH);
    },
  };
};
