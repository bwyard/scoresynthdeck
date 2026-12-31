import { type Slider, sliderOf } from './dials';
import { layerName } from './layers';
import { inRange } from './notes';
import { TURN } from './parts';
import type { Change } from './types/Change';
import type { Levels } from './types/Levels';
import type { Mix } from './types/Mix';
import type { MixDial } from './types/MixDial';
import type { Output } from './types/Output';
import type { Song } from './types/Song';
import type { SoundGroup } from './types/SoundGroup';
import type { Source } from './types/Source';
import type { Speakers } from './types/Speakers';

/** Where the song and everything played by hand begin. The engine has the same. */
export const NO_MIX: Mix = {
  levels: { fade: 0.5, one: 1, two: 1 },
  beat: { group: 'one', speakers: 'both' },
  keys: { group: 'two', speakers: 'both' },
  theremin: { group: 'two', speakers: 'both' },
};

type Job = {
  readonly dial: MixDial;
  readonly name: string;
  readonly ends: [string, string];
};
/** The sliders, which are the first three knobs on the page Groups. */
export const MIX_DIALS: readonly Job[] = [
  { dial: 'fade', name: 'Crossfader', ends: ['1', '2'] },
  { dial: 'one', name: 'Group 1', ends: ['Quiet', 'Loud'] },
  { dial: 'two', name: 'Group 2', ends: ['Quiet', 'Loud'] },
];
const MIDDLE = 0.5;
const FADES: Readonly<Record<number, string>> = {
  0: 'Only group 1',
  [MIDDLE]: 'Both',
  1: 'Only group 2',
};

type Choice<Value> = { readonly name: string; readonly value: Value };
export const GROUPS: readonly Choice<SoundGroup>[] = [
  { name: 'Group 1', value: 'one' },
  { name: 'Group 2', value: 'two' },
];
export const SPEAKERS: readonly Choice<Speakers>[] = [
  { name: 'Left', value: 'left' },
  { name: 'Both', value: 'both' },
  { name: 'Right', value: 'right' },
];

const sliderFor = (levels: Levels, { dial, name, ends }: Job, knob: number): Slider => {
  const slider = sliderOf({ name, ends, choices: [] }, knob, levels[dial]);
  return dial === 'fade' ? { ...slider, text: FADES[levels.fade] ?? slider.text } : slider;
};

const fadedText = (fade: number) => {
  if (fade === MIDDLE) return undefined;
  const group = fade < MIDDLE ? 2 : 1;
  const how = fade === 0 || fade === 1 ? 'silent' : 'softer';
  return `Crossfader makes group ${String(group)} ${how}`;
};

/** A knob that comes past the middle of the fade stops there, where nothing is faded. */
const turnedFrom = (dial: MixDial, value: number, by: number) => {
  const next = value + by;
  return dial === 'fade' && Math.abs(next - MIDDLE) < TURN / 2 ? MIDDLE : next;
};

type Sounding = { readonly name: string; readonly source: Source; readonly output: Output };
const soundingIn = ({ mix, layers }: Song): readonly Sounding[] => [
  { name: 'Pads and beat', source: { kind: 'beat' }, output: mix.beat },
  { name: 'Piano keys', source: { kind: 'keys' }, output: mix.keys },
  { name: 'Theremin', source: { kind: 'theremin' }, output: mix.theremin },
  ...layers.flatMap((one, layer) =>
    one.sweep
      ? []
      : [
          {
            name: `Layer ${String(layer + 1)}: ${layerName(one)}`,
            source: { kind: 'layer', layer } as const,
            output: one.output,
          },
        ],
  ),
];

type Editor = { readonly song: () => Song; readonly edit: (change: Change) => unknown };

/** The two groups of sounds: how loud they are, what is in them, and from which speaker it comes. */
export const createMixing = ({ song, edit }: Editor) => {
  const turnTo = (knob: number, value: number) => {
    const dial = MIX_DIALS[knob]?.dial;
    return dial && edit({ kind: 'mix', dial, value: inRange(value) });
  };
  return {
    get dials() {
      const { levels } = song().mix;
      return MIX_DIALS.map((job, knob) => sliderFor(levels, job, knob));
    },
    get faded() {
      return fadedText(song().mix.levels.fade);
    },
    turnTo,
    turnBy: (knob: number, clicks: number) => {
      const dial = MIX_DIALS[knob]?.dial;
      if (dial) turnTo(knob, turnedFrom(dial, song().mix.levels[dial], clicks * TURN));
    },
    /** Everything that makes sound, and where it goes. */
    get sounding() {
      return soundingIn(song());
    },
    /** Puts one of them in another group, or lets it come from another speaker. */
    send: ({ source, output }: Sounding, to: Partial<Output>) =>
      edit({ kind: 'output', source, output: { ...output, ...to } }),
  };
};
