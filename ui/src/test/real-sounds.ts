import type { Everything } from '../types/Everything';
import real from './real-sounds.json';

const pair = (low: string, high: string): [string, string] => [low, high];
/** In JSON it is any number of words. */
const withEnds = <Dial extends { readonly ends: readonly string[] }>({ ends, ...dial }: Dial) => {
  const [low = '', high = ''] = ends;
  return { ...dial, ends: pair(low, high) };
};

/** All the sounds of the real deck. A test in Rust writes them. */
export const REAL: Pick<Everything, 'groups' | 'sounds' | 'switches'> = {
  ...real,
  sounds: real.sounds.map((sound) => ({ ...sound, dials: sound.dials.map(withEnds) })),
};

/** The same, with some switches that start off. */
export const startingOff = (...ids: readonly string[]): typeof REAL => ({
  ...REAL,
  switches: REAL.switches.map((one) => ({ ...one, startsOn: !ids.includes(one.id) })),
});

export const PRESETS = REAL.groups.flatMap(({ name: group, presets }) =>
  presets.map((preset) => ({
    ...preset,
    group,
    switchId: REAL.sounds[preset.sound]?.switchId ?? '',
  })),
);
