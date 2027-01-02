import type { BoxDial } from '../types/BoxDial';
import type { BoxKind } from '../types/BoxKind';
import type { Rack } from '../types/Rack';
import type { Rig } from '../types/Rig';
import type { RigBox } from '../types/RigBox';
import type { RigChange } from '../types/RigChange';
import type { Song } from '../types/Song';
import type { Through } from '../types/Through';

const dial = (
  dial: number,
  name: string,
  [least, most]: readonly [number, number],
  isInOctaves = false,
) => ({ dial, name, least, most, isInOctaves }) satisfies BoxDial;
const slider = (name: string) => ({ name, isInBeats: name === 'Time' });

/** A few of the effects of the real deck. */
export const RACK: Rack = {
  ready: [
    { name: 'Dub echo', sliders: ['Amount', 'Time', 'Repeats', 'Dirt'].map(slider) },
    { name: 'Big hall', sliders: ['Amount', 'Length', 'Bright', 'Size'].map(slider) },
  ],
  boxes: [
    {
      kind: 'echo',
      points: 2,
      most: 12,
      dials: [
        dial(0, 'amount', [0, 1]),
        dial(1, 'time', [0.001, 4], true),
        dial(7, 'repeats', [0, 0.95]),
      ],
      choices: [],
    },
    {
      kind: 'svf',
      points: 1,
      most: 255,
      dials: [dial(2, 'pitch', [20, 20_000], true), dial(3, 'ring', [0.5, 8], true)],
      choices: ['Low', 'Middle', 'High'],
    },
    {
      kind: 'phaser',
      points: 5,
      most: 8,
      dials: [
        dial(0, 'amount', [0, 1]),
        dial(12, 'rate', [0.01, 50], true),
        dial(14, 'depth', [0, 1]),
        dial(15, 'feedback', [0, 0.95]),
        dial(17, 'stages', [2, 12]),
      ],
      choices: [],
    },
    {
      kind: 'level',
      points: 1,
      most: 255,
      dials: [dial(4, 'level', [0, 4]), dial(5, 'place', [-1, 1])],
      choices: [],
    },
  ],
  beats: [1 / 4, 1 / 3, 1 / 2, 3 / 4, 1, 2],
  most: 100,
};

/** How a new box is. */
const FRESH: Partial<Record<BoxKind, RigBox['dials']>> = {
  echo: { amount: 0.4, repeats: 0.3, time: 0.25 },
  svf: { pitch: 1000, ring: 0.7 },
  phaser: { amount: 0.5, depth: 0.5, feedback: 0.5, rate: 0.5, stages: 4 },
  level: { level: 1, place: 0 },
};
const MOST_BOXES = 12;
const MOST_RIGS = 8;
const EMPTY_POINTS = 5;
const NO_RIG: Rig = {
  ready: null,
  sliders: [0, 0, 0, 0],
  boxes: [],
  row: [],
  cables: [],
  movers: [],
};
const WHOLE: Through = { rig: 0, share: 1 };

const withBox = (rig: Rig, kind: BoxKind): Rig => {
  const ids = Array.from({ length: MOST_BOXES }, (_, id) => id);
  const id = ids.find((free) => !rig.boxes.some((box) => box.id === free));
  if (id === undefined) return rig;
  const beats = kind === 'echo' ? 3 : null;
  const box: RigBox = { id, kind, dials: FRESH[kind] ?? {}, choice: 0, beats };
  return { ...rig, boxes: [...rig.boxes, box], row: [...rig.row, { id, isOff: false }] };
};
const shifted = (rig: Rig, id: number | null, later: boolean): Rig => {
  const at = rig.row.findIndex((unit) => unit.id === id);
  const [first, second] = [rig.row[later ? at : at - 1], rig.row[later ? at + 1 : at]];
  if (at < 0 || !first || !second) return rig;
  return { ...rig, row: rig.row.toSpliced(later ? at : at - 1, 2, second, first) };
};
/** The box of a ready-made effect is only a number here. */
const readyRig = (at: number): Rig => ({
  ...NO_RIG,
  ready: RACK.ready[at]?.name ?? null,
  sliders: [0.4, 0.58, 0.5, 0.5],
  boxes: [{ id: 0, kind: 'echo', dials: {}, choice: 0, beats: 3 }],
  row: [{ id: null, isOff: false }],
});
const without = (rig: Rig, id: number | null): Rig => {
  const row = rig.row.filter((unit) => unit.id !== id);
  const isIn = (box: RigBox) => row.some((unit) => unit.id === box.id);
  const isAlone = (box: RigBox) => rig.row.some((unit) => unit.id === box.id);
  const boxes = rig.boxes.filter((box) =>
    id === null ? isAlone(box) : isIn(box) || !isAlone(box),
  );
  const next = { ...rig, boxes, row };
  return id === null ? { ...next, ready: null, sliders: [0, 0, 0, 0] } : next;
};
const withBoxes = (rig: Rig, id: number, change: (box: RigBox) => RigBox): Rig => ({
  ...rig,
  boxes: rig.boxes.map((box) => (box.id === id ? change(box) : box)),
});
const nameOfDial = (at: number) =>
  RACK.boxes.flatMap(({ dials }) => dials).find((own) => own.dial === at)?.name ?? '';

const withSlider = (
  [a, b, c, d]: Rig['sliders'],
  slider: number,
  value: number,
): Rig['sliders'] => {
  const at = (own: number, old: number) => (own === slider ? value : old);
  return [at(0, a), at(1, b), at(2, c), at(3, d)];
};
const boxAfter = (box: RigBox, how: RigChange): RigBox => {
  switch (how.kind) {
    case 'dial': {
      const name = nameOfDial(how.dial);
      const beats = name === 'time' ? null : box.beats;
      return { ...box, beats, dials: { ...box.dials, [name]: how.value } };
    }
    case 'choice':
      return { ...box, choice: how.choice };
    case 'beats':
      return { ...box, beats: how.beats };
    // No page does these.
    default:
      return box;
  }
};
const after = (rig: Rig, how: RigChange): Rig => {
  switch (how.kind) {
    case 'ready':
      return how.ready === null ? NO_RIG : readyRig(how.ready);
    case 'slider':
      return { ...rig, sliders: withSlider(rig.sliders, how.slider, how.value) };
    case 'put':
      return withBox(rig, how.kindOfBox);
    case 'shift':
      return shifted(rig, how.id, how.later);
    case 'off': {
      const row = rig.row.map((it) => (it.id === how.id ? { ...it, isOff: how.off } : it));
      return { ...rig, row };
    }
    case 'takeOut':
      return without(rig, how.id);
    default:
      return 'id' in how ? withBoxes(rig, how.id, (box) => boxAfter(box, how)) : rig;
  }
};

const pointsOf = (rigs: readonly Rig[]) =>
  rigs
    .filter(({ boxes }) => boxes.length > 0)
    .flatMap(({ boxes }) => [
      EMPTY_POINTS,
      ...boxes.map(({ kind }) => RACK.boxes.find((spec) => spec.kind === kind)?.points ?? 0),
    ])
    .reduce((all, points) => all + points, 0);

const isSame = (one: Rig, other: Rig) => JSON.stringify(one) === JSON.stringify(other);
const placeOfRig = (way: Through | undefined) => (way?.rig ?? 0) - 1;
const hasRoom = (rigs: readonly Rig[]) => rigs.length <= MOST_RIGS && pointsOf(rigs) <= RACK.most;
const isThere = (rig: Rig | undefined) => (rig?.boxes.length ?? 0) > 0;
const firstFree = (rigs: readonly Rig[]) => {
  const free = rigs.findIndex((rig) => !isThere(rig));
  return free < 0 ? rigs.length : free;
};

const withRig = (rigs: readonly Rig[], at: number, rig: Rig) => {
  const all = at < rigs.length ? rigs.with(at, rig) : [...rigs, rig];
  return all.slice(0, all.findLastIndex(isThere) + 1);
};

type Ways = readonly (Through | undefined)[];
const usersOf = (ways: Ways, at: number) => ways.filter((way) => way?.rig === at + 1).length;
const usedRigs = (rigs: readonly Rig[], ways: Ways) =>
  rigs.map((rig, at) => (usersOf(ways, at) > 0 ? rig : NO_RIG));
const ownOrFree = (rigs: readonly Rig[], own: number) =>
  isThere(rigs[own]) ? own : firstFree(rigs);
/** What the effects take that something goes through. */
export const pointsUsed = (rigs: readonly Rig[], ways: Ways) => pointsOf(usedRigs(rigs, ways));

/** Changes the effects of something that goes this way, and says which way it goes then. Nothing when it has no room. */
export const withEffects = (song: Song, way: Through | undefined, how: RigChange, ways: Ways) => {
  const own = placeOfRig(way);
  const start = song.rigs[own] ?? NO_RIG;
  const rig = after(start, how);
  if (isSame(rig, start)) return how.kind === 'put' ? undefined : { song, way };
  const isShared = usersOf(ways, own) > 1;
  if (isShared && !isThere(rig)) return { song, way: undefined };
  const rigs = usedRigs(song.rigs, ways);
  const at = isShared ? firstFree(rigs) : ownOrFree(rigs, own);
  const used = withRig(rigs, at, rig);
  if (!hasRoom(used)) return undefined;
  return {
    song: { ...song, rigs: used, points: pointsOf(used) },
    way: isThere(rig) ? { ...(way ?? WHOLE), rig: at + 1 } : undefined,
  };
};
