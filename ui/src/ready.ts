import type { Group } from './types/Group';
import type { Part } from './types/Part';
import type { Preset } from './types/Preset';
import type { Sound } from './types/Sound';

/** How far a knob may be from its place and still be the same sound. */
const CLOSE = 0.002;

const isPlaying = (part: Part, { sound, knobs }: Preset) =>
  part.sound === sound &&
  knobs.every((value, at) => Math.abs(value - (part.knobs[at] ?? 0)) < CLOSE);

export const allOf = (groups: readonly Group[]) => groups.flatMap(({ presets }) => presets);

/** The ready-made sound a part plays now, if it is one. */
export const readyOf = (groups: readonly Group[], part: Part | undefined) =>
  part && allOf(groups).find((preset) => isPlaying(part, preset));

/** What a part is called: its ready-made sound, or else its synth. */
export const nameOf = (
  groups: readonly Group[],
  sounds: readonly Sound[],
  part: Part | undefined,
) => readyOf(groups, part)?.name ?? (part && sounds[part.sound]?.name);

/** The group to look in first: the one with this sound, or else one that uses the same synth. */
export const homeOf = (groups: readonly Group[], part: Part | undefined) => {
  const ready = readyOf(groups, part);
  const has = (fits: (preset: Preset) => boolean) =>
    groups.findIndex(({ presets }) => presets.some(fits));
  const exact = has((preset) => preset === ready);
  return exact >= 0 ? exact : has(({ sound }) => sound === part?.sound);
};
