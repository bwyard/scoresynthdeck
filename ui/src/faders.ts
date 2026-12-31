import type { Slider } from './dials';
import type { createMainVolume } from './main-volume.svelte';
import type { createMixing } from './mixing';

type Given = {
  readonly soundVolume: {
    readonly dial: Slider | undefined;
    readonly turnTo: (value: number) => unknown;
  };
  readonly mainVolume: Pick<ReturnType<typeof createMainVolume>, 'dial' | 'turnTo'>;
  readonly mixing: Pick<ReturnType<typeof createMixing>, 'dials' | 'turnTo'>;
  readonly say: (words: string) => void;
};
export type Fader = Pick<Slider, 'name' | 'value' | 'text'> & {
  readonly turnTo: (value: number) => Promise<void>;
};

const PERCENT = 100;

export const createFaders = ({ soundVolume, mainVolume, mixing, say }: Given) => {
  const faderFor = (
    { name, value, text, most = PERCENT }: Slider,
    move: (value: number) => unknown,
  ): Fader => ({
    name,
    value,
    text,
    turnTo: async (next) => {
      await move(next);
      say(`${name}: ${String(Math.round(next * most))}`);
    },
  });
  const all = (): readonly Fader[] => [
    ...(soundVolume.dial ? [faderFor(soundVolume.dial, soundVolume.turnTo)] : []),
    faderFor(mainVolume.dial, mainVolume.turnTo),
    ...mixing.dials.map((dial) => faderFor(dial, (value) => mixing.turnTo(dial.knob, value))),
  ];
  return { named: (name: string) => all().find((fader) => fader.name === name) };
};
