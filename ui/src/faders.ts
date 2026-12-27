import type { Slider } from './dials';
import type { createMaster } from './master.svelte';
import type { createMixing } from './mixing';

type Given = {
  readonly master: Pick<ReturnType<typeof createMaster>, 'dial' | 'turnTo'>;
  readonly mixing: Pick<ReturnType<typeof createMixing>, 'dials' | 'turnTo'>;
  readonly say: (words: string) => void;
};
export type Fader = Pick<Slider, 'name' | 'value' | 'text'> & {
  readonly turnTo: (value: number) => Promise<void>;
};

/** The sliders beside the screen. They do the same on every page, and the screen says where they are. */
export const createFaders = ({ master, mixing, say }: Given) => {
  const all = (): readonly Fader[] => [
    faderFor(master.dial, master.turnTo),
    ...mixing.dials.map((dial) => faderFor(dial, (value) => mixing.turnTo(dial.knob, value))),
  ];
  const named = (name: string) => all().find((fader) => fader.name === name);
  const faderFor = ({ name, value, text }: Slider, move: (value: number) => unknown): Fader => ({
    name,
    value,
    text,
    turnTo: async (next) => {
      await move(next);
      say(`${name}: ${named(name)?.text ?? ''}`);
    },
  });
  return { named };
};
