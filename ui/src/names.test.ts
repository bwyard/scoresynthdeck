import { expect, it } from 'vitest';
import actions from '../../crates/deck-controls/src/action.rs?raw';
import { AROUND, CONTROLS } from './click-names';
import { COMMANDS } from './commands';
import { soundVolume } from './dials';
import { createMainVolume } from './main-volume.svelte';
import { EFFECT_DIALS, effectName } from './effects';
import { MIX_DIALS } from './mixing';
import { SHAPE_DIALS } from './shape';
import { DIALS } from './strip';
import { PUSHES, TAP } from './tapping.svelte';

/** Such as `job("filter", "Cutoff", Does::Shape(ShapeDial::Cutoff))` and `command("Play", Command::Play)`. */
const JOB = /^ +(?:job\("\w+", |command\()"([^"]+)", \w+::(.+)\),$/gm;
/** What the code calls the thing: a command, a dial, or how far it pushes. */
const thing = (code: string) =>
  code
    .replace(/^(?:Level|Shape|Effect|Push)\((?:\w+::)?|\)$/g, '')
    .replace(/^[A-Z]/, (letter) => letter.toLowerCase());
const jobs = [...actions.matchAll(JOB)].map(([, name = '', code = '']) => ({
  name,
  what: thing(code),
}));

const TURNED = [...SHAPE_DIALS, ...EFFECT_DIALS, ...MIX_DIALS];
const ON_SCREEN = new Map<string, string>([
  ...Object.entries(COMMANDS),
  ...TURNED.map(({ dial, name }) => [dial, name] as const),
  ...PUSHES.map(({ how, name }) => [how.toFixed(1), name] as const),
  ['tap', TAP],
  ['thisSound', soundVolume(undefined).name],
  ['volume', createMainVolume({ volume: () => undefined }).dial.name],
]);
/** Everybody has other sounds, so their knobs only have a number. Sustain is a pedal. */
const ONLY_MIDI = ['Sound knob 1', 'Sound knob 2', 'Sound knob 3', 'Sound knob 4', 'Sustain'];

it('has one name for a thing on the screen and among the jobs for a MIDI device', () => {
  // Fewer would say that the list is written in another way now.
  expect(jobs).toHaveLength(31);
  const both = jobs.filter(({ what }) => ON_SCREEN.has(what));
  expect(both.map(({ name }) => name)).toEqual(both.map(({ what }) => ON_SCREEN.get(what)));
  const shown = [...Object.values(CONTROLS).flat(), ...AROUND, ...ONLY_MIDI];
  const others = jobs.filter((job) => !both.includes(job)).map(({ name }) => name);
  expect(others.filter((name) => !shown.includes(name))).toEqual([]);
});

it('has one name for an effect of the whole song and of one sound', () => {
  const names = DIALS.filter(({ dial }) => dial === 'echo' || dial === 'reverb');
  expect(names.map(({ name }) => name)).toEqual([effectName('echo'), effectName('reverb')]);
});
