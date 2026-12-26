import type { DeckEvent } from './types/DeckEvent';

const FLASH = 120;
/** Long enough to read the name of a note. */
const READ = 600;

type Light = { readonly part: number; readonly note: number };
type LightList = readonly Light[];

const isSame = (one: Light) => (other: Light) => one.part === other.part && one.note === other.note;
const without = (lights: LightList, light: Light): LightList =>
  lights.filter((other) => !isSame(light)(other));

/** Which keys and pads are lit, by hand or by the loop. */
export const createLights = () => {
  let live = $state.raw<LightList>([]);
  let loop = $state.raw<LightList>([]);
  let readable = $state.raw<LightList>([]);
  const notesOf = (lights: LightList, part: number) =>
    lights
      .filter((light) => light.part === part)
      .map(({ note }) => note)
      .filter((note, at, all) => all.indexOf(note) === at)
      .toSorted((one, other) => one - other);

  return {
    isLit: (part: number, note: number) => [...live, ...loop].some(isSame({ part, note })),
    /** Whether a part plays anything at all. */
    isPlaying: (part: number) => [...live, ...loop].some((light) => light.part === part),
    /** The notes a part plays now, from low to high. */
    held: (part: number) => notesOf(live, part),
    /** The notes the loop played on a part a moment ago. */
    looped: (part: number) => notesOf(readable, part),
    follow: (event: DeckEvent) => {
      if (event.kind === 'noteOn') live = [...without(live, event), event];
      if (event.kind === 'noteOff') live = without(live, event);
    },
    flash: (part: number, note: number) => {
      const light = { part, note };
      loop = [...loop, light];
      readable = [...readable, light];
      setTimeout(() => {
        readable = readable.filter((other) => other !== light);
      }, READ);
      setTimeout(() => {
        loop = loop.filter((other) => other !== light);
      }, FLASH);
    },
  };
};

export type Lights = ReturnType<typeof createLights>;
