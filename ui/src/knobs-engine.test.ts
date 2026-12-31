import { describe, expect, it } from 'vitest';
import effects from '../../crates/deck-core/src/effects.rs?raw';
import movement from '../../crates/deck-core/src/movement.rs?raw';
import song from '../../crates/deck-core/src/song.rs?raw';
import sounds from '../../crates/deck-core/src/sounds.rs?raw';
import easy from '../../crates/deck-song/src/easy.rs?raw';
import effectSettings from '../../crates/deck-song/src/effects.rs?raw';
import movementSettings from '../../crates/deck-song/src/movement.rs?raw';
import shape from '../../crates/deck-song/src/shape.rs?raw';
import time from '../../crates/deck-song/src/time.rs?raw';
import { NO_HELP, SETTINGS } from './easy';
import { ECHO_TIMES, NO_EFFECTS } from './effects';
import { KINDS, SPEEDS, STILL, targetsOf } from './movement';
import { PLAIN } from './shape';
import { EMPTY, LOOPS, STEPS, TEMPO } from './song';

/** What the engine says at a place in its code. Fails when that place is gone. */
const found = (code: string, place: RegExp) => {
  const text = place.exec(code)?.[1];
  if (text === undefined) throw new Error(`Not in the engine any more: ${String(place)}`);
  return text;
};
const listed = (text: string) =>
  text
    .split(/[,\n]/)
    .map((each) => each.trim())
    .filter((each) => each !== '');
/** A number of the engine, which can be a division. */
const numberOf = (text: string) =>
  text
    .split('/')
    .map(Number)
    .reduce((all, by) => all / by);
/** What `name: value` is in the part of the code that says how something begins. */
const startOf = (code: string, begin: string, names: readonly string[]) => {
  const body = found(code, new RegExp(`${begin}[^{]*\\{([^}]*)\\}`));
  return names.map((name) => found(body, new RegExp(`\\b${name}: ([^,]+),`)));
};

/** How long the names of the window say something is, in beats. */
const BEATS: Readonly<Record<string, number>> = {
  '2 bars': 8,
  '1 bar': 4,
  Half: 2,
  Quarter: 1,
  'Dotted Eighth': 3 / 4,
  Eighth: 1 / 2,
  'Eighth Triplet': 1 / 3,
  '16th': 1 / 4,
};
const beatsOf = (name: string) => BEATS[name];

describe('the window names what the engine does', () => {
  it('for every echo time', () => {
    const beats = listed(found(effects, /const ECHO_BEATS: \[f32; \d+\] = \[([^\]]+)\]/));
    expect(ECHO_TIMES.map(beatsOf)).toEqual(beats.map(numberOf));
  });

  it('for every speed: first the free ones, from slow to fast, then those in time', () => {
    const list = found(movement, /const EACH_SPEED: \[Speed; SPEEDS\] = \[([^\]]+)\]/);
    const bar = found(movement, /const BEATS_IN_A_BAR: f64 = ([\d.]+);/);
    const beats = [...list.matchAll(/Beats\((.+)\)/g)].map(([, count = '']) =>
      count
        .replace('BEATS_IN_A_BAR', bar)
        .split('*')
        .map(Number)
        .reduce((all, by) => all * by),
    );
    const free = [...list.matchAll(/Free\((.+)\)/g)].map(([, rounds]) => Number(rounds));
    expect(free).toEqual(free.toSorted((one, other) => one - other));
    expect(SPEEDS.slice(0, free.length)).toEqual([
      'Very slow',
      'Slow',
      'Medium',
      'Fast',
      'Very fast',
    ]);
    expect(SPEEDS.slice(free.length).map(beatsOf)).toEqual(beats);
    expect(list.lastIndexOf('Free')).toBeLessThan(list.indexOf('Beats'));
  });

  it('for every speed of an arpeggio', () => {
    const paces = found(easy, /impl Pace \{[^{]*\{\s*match self \{([^}]+)\}/);
    const beats = [...paces.matchAll(/=> BEAT(?: \/ (\d))?,/g)].map(
      ([, by = '1']) => 1 / Number(by),
    );
    const speeds = SETTINGS.find(({ name }) => name === 'Arpeggio speed')?.choices ?? [];
    expect(speeds.map(beatsOf)).toEqual(beats);
  });

  it('for every way to move', () => {
    const ways = found(movement, /match chosen\(movement\.kind, \d+\) \{([^}]+)\}/);
    const calls = [...ways.matchAll(/=> (\w+)\(/g)].map(([, call]) => call);
    const names = {
      lfo_sine: 'Smooth',
      lfo_triangle: 'Zigzag',
      lfo_square: 'Jump',
      drift: 'Drift',
    };
    expect(calls).toEqual(Object.keys(names));
    expect(KINDS).toEqual(Object.values(names));
    expect(Number(found(movement, /chosen\(movement\.kind, (\d+)\)/))).toBe(KINDS.length);
  });

  it('for everything that can move', () => {
    const places = [...movement.matchAll(/^const (PITCH|FILTER|LOUDNESS): usize = (\d);/gm)];
    expect(places.map(([, name, at]) => [name, Number(at)])).toEqual(
      targetsOf(undefined).map((name, at) => [name.toUpperCase(), at]),
    );
    const moving = Number(found(sounds, /const MOVING_DIALS: usize = (\d+);/));
    const dials = Array.from({ length: moving + 1 }, (_, at) => ({
      name: String(at),
      ends: ['', ''] as [string, string],
      choices: [],
    }));
    expect(targetsOf({ name: '', about: '', dials, switchId: null })).toHaveLength(3 + moving);
  });

  it('for every key a scale can begin at', () => {
    const homes = SETTINGS.find(({ name }) => name === 'Home')?.choices;
    expect(homes).toHaveLength(Number(found(easy, /const OCTAVE: u8 = (\d+);/)));
  });
});

describe('the window begins as the engine does', () => {
  it('with the effects', () => {
    const { echo, echoTime, reverb, room } = NO_EFFECTS;
    const start = startOf(effectSettings, 'fn default\\(\\) -> Self \\{\\s*Self', [
      'echo',
      'echo_time',
      'reverb',
      'room',
    ]);
    expect(start.map(numberOf)).toEqual([echo, echoTime, reverb, room]);
  });

  it('with the movement', () => {
    const { what, amount, speed, kind } = STILL;
    const start = startOf(movementSettings, 'fn default\\(\\) -> Self \\{\\s*Self', [
      'what',
      'amount',
      'speed',
      'kind',
    ]);
    const count = found(movementSettings, /const SPEEDS: usize = (\d+);/);
    expect(start.map((text) => numberOf(text.replace('SPEEDS as f32', count)))).toEqual([
      what,
      amount,
      speed,
      kind,
    ]);
  });

  it('with the shape', () => {
    const { attack, release, cutoff, resonance } = PLAIN;
    const own = found(shape, /const OWN_RELEASE: f32 = ([\d.]+);/);
    const start = startOf(shape, 'const PLAIN: Self = Self', [
      'attack',
      'release',
      'cutoff',
      'resonance',
    ]);
    expect(start.map((text) => numberOf(text.replace('OWN_RELEASE', own)))).toEqual([
      attack,
      release,
      cutoff,
      resonance,
    ]);
  });

  it('with how the keys are played', () => {
    const first = (name: string) =>
      found(easy, new RegExp(`pub enum ${name} \\{[^}]*#\\[default\\]\\s*(\\w+)`)).toLowerCase();
    expect(['Scale', 'Chord', 'Strum', 'Arpeggio', 'Pace'].map(first)).toEqual([
      NO_HELP.scale,
      NO_HELP.chord,
      NO_HELP.strum,
      NO_HELP.arpeggio,
      NO_HELP.pace,
    ]);
  });

  it('with the song, and never asks for more than the engine can do', () => {
    const { tempo, bars } = EMPTY;
    const start = [/\btempo: (\d[\d.]*),/, /\bbars: (\d+),/].map((place) => found(song, place));
    expect(start.map(Number)).toEqual([tempo, bars]);
    expect(Number(found(time, /const STEPS: usize = (\d+);/))).toBe(STEPS);
    expect(LOOPS.at(-1)).toBe(Number(found(time, /const MAX_BARS: u8 = (\d+);/)));
    const [least = NaN, most = NaN] = found(song, /const TEMPOS: \(f32, f32\) = \(([^)]+)\)/)
      .split(',')
      .map(Number);
    expect(TEMPO.least).toBeGreaterThanOrEqual(least);
    expect(TEMPO.most).toBeLessThanOrEqual(most);
  });
});
