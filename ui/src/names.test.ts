import { expect, it } from 'vitest';
import actions from '../../crates/deck-controls/src/action.rs?raw';
import { COMMANDS } from './commands';
import { volumeSlider } from './dials';
import { EFFECT_DIALS } from './effects';
import { MIX_DIALS } from './mixing';
import { SHAPE_DIALS } from './shape';
import { PUSHES } from './tapping.svelte';

/** Such as `job("filter", "Cutoff", Does::Shape(ShapeDial::Cutoff))` and `command("Play", Command::Play)`. */
const JOB = /^ +(?:job\("\w+"|command\(\s*"[^"]+"), .*$/gm;
/** The name for a MIDI device, and what the code calls the thing: a command, a dial, or how far it pushes. */
const NAME = /"([^"]+)", \w+::(?:(?:Level|Shape|Effect|Push)\((?:\w+::)?)?([\w.-]+)/;
const jobs = [...actions.matchAll(JOB)].map(([line]) => {
  const [, name = '', what = ''] = NAME.exec(line) ?? [];
  return { name, what: what.replace(/^[A-Z]/, (letter) => letter.toLowerCase()) };
});

const DIALS = [...SHAPE_DIALS, ...EFFECT_DIALS, ...MIX_DIALS];
const ON_SCREEN = new Map<string, string>([
  ...Object.entries(COMMANDS),
  ...DIALS.map(({ dial, name }) => [dial, name] as const),
  ...PUSHES.map(({ how, name }) => [how.toFixed(1), name] as const),
  ['thisSound', volumeSlider(undefined).name],
]);

it('has one name for a thing on the screen and among the jobs for a MIDI device', () => {
  const both = jobs.filter(({ what }) => ON_SCREEN.has(what));
  expect(both.map(({ name }) => name)).toEqual(both.map(({ what }) => ON_SCREEN.get(what)));
  // Nothing is left out because the list is written in another way now.
  expect(jobs).toHaveLength(31);
  expect(both).toHaveLength(9 + DIALS.length + PUSHES.length + 1);
});
