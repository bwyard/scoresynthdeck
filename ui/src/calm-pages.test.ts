import { readFileSync } from 'node:fs';
import { screen } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import type { Unclear } from './off-screen';
import { EMPTY, TICKS_IN_BAR } from './song';
import { ALL_ON_SCREEN, openDrawn } from './test/app';
import { NEW_LAYER } from './test/fake-deck';
import type { Song } from './types/Song';

const [LIST = '', OFF_LIST = ''] = readFileSync('docs/calm-pages.md', 'utf8').split(
  '\n## Not on the screen for now\n',
);
const rowsOf = (list: string) =>
  list
    .split('\n')
    .filter((line) => line.startsWith('| ') && line.includes('`'))
    .map((line) => {
      const cells = line.split('|').slice(1, -1);
      const ways = [...(cells.at(-1) ?? '').matchAll(/`([^`]+)`/g)];
      return { before: cells[0]?.trim() ?? '', way: ways.map(([, step = '']) => step) };
    });
const ROWS = rowsOf(LIST);
const OFF_ROWS = rowsOf(OFF_LIST);

const note = (at: number, more = {}) => ({
  at,
  length: 240,
  note: 60,
  loudness: 0.6,
  sound: 'Organ',
  part: 0,
  chance: 100,
  ...more,
});
const kick = Array.from({ length: 16 }, (_, step) => (step % 4 === 0 ? 33 : null));
const SONG: Song = {
  ...EMPTY,
  layers: [
    { ...NEW_LAYER, sounds: ['Organ'], notes: [note(0), note(500), note(3 * TICKS_IN_BAR)] },
    { ...NEW_LAYER, sounds: ['Microphone'], sung: TICKS_IN_BAR },
  ],
  steps: Array.from({ length: 17 }, (_, part) => (part === 1 || part === 2 ? kick : [])),
  between: [{ part: 1, at: 80, note: 33 }],
  special: [{ part: 1, at: 960, extra: { chance: 50 } }],
  sections: [
    { name: 'Intro', title: 'Intro', of: null, bars: 2 },
    { name: 'Verse', title: 'Verse', of: null, bars: 2 },
    { name: 'Chorus', title: 'Chorus', of: null, bars: 3 },
  ],
  open: 1,
  order: [
    { id: 0, section: 0, times: 1 },
    { id: 1, section: 1, times: 1 },
    { id: 2, section: 2, times: 2, ending: { kind: 'silence', beats: 1 } },
    { id: 3, section: 1, times: 1 },
  ],
  canUndo: true,
};

const TOUCHED = 'button, input, select';
const device = () => screen.getByRole('region', { name: 'Screen' });
const plain = (text: string | null) => (text ?? '').replaceAll(/\s+/g, ' ').trim();
const nameOf = (element: Element) =>
  plain(element.getAttribute('aria-label') ?? element.textContent);
const isUnder = (element: Element) => element.closest('[inert]') !== null;
/** A box that is open covers the page, so what is under it can't be reached. */
const touchable = (name: string) => {
  const all = [...device().querySelectorAll<HTMLElement>(TOUCHED)].filter((it) => !isUnder(it));
  return all.find((it) => nameOf(it) === name) ?? all.find((it) => nameOf(it).startsWith(name));
};
const isSaid = (words: string) =>
  [...device().querySelectorAll('*')].some(
    (it) => !isUnder(it) && it.children.length < 4 && plain(it.textContent).includes(words),
  );

const open = async (hidden?: readonly Unclear[]) => {
  const all = await openDrawn({}, hidden);
  all.deck.start(SONG);
  await all.user.click(screen.getByRole('button', { name: /^Play/ }));
  all.deck.tell('waiting', 0);
  all.deck.tell('live', { kind: 'noteOn', part: 1, note: 33, velocity: 1 });
  all.deck.tell('live', { kind: 'noteOff', part: 1, note: 33 });
  return all;
};

type User = Awaited<ReturnType<typeof open>>['user'];
/** Goes the way, and gives the first step that is not there. */
const missingOn = async (user: User, way: readonly string[]) => {
  const [last = '', ...before] = way.toReversed();
  const missing = await before
    .toReversed()
    .reduce<Promise<string | undefined>>(async (sofar, name) => {
      const already = await sofar;
      if (already !== undefined) return already;
      const next = touchable(name);
      if (!next) return name;
      await user.click(next);
      return undefined;
    }, Promise.resolve(undefined));
  if (missing !== undefined) return missing;
  return touchable(last) !== undefined || isSaid(last) ? undefined : last;
};

describe('nothing is gone from Build, Beat grid and Notes', () => {
  it('has a list with a way to everything', () => {
    expect(ROWS.length).toBeGreaterThan(115);
    expect([...ROWS, ...OFF_ROWS].filter(({ way }) => way.length < 2)).toEqual([]);
  });

  it.each(ROWS)('$before', async ({ way }) => {
    const { user } = await open();
    expect(await missingOn(user, way)).toBeUndefined();
  });
});

/** What is missing on the ways of that list. All steps before it are there. */
const HIDDEN_STEPS = [
  'The change',
  'Everywhere',
  'Only here',
  'Play it again later',
  'Show them on the steps',
  'Keys write',
  'Put on step',
  'Fill more often',
  'Fill less often',
  'Fill with',
  'Go on by less',
  'Go on by more',
  'Go on by 1',
];

describe('what is not on the screen for now', () => {
  it('has a list with a way to everything', () => {
    expect(OFF_ROWS).toHaveLength(15);
  });

  it.each(OFF_ROWS)('$before is there with everything on the screen', async ({ way }) => {
    const { user } = await open(ALL_ON_SCREEN);
    expect(await missingOn(user, way)).toBeUndefined();
  });

  it.each(OFF_ROWS)('$before is not there now', async ({ way }) => {
    const { user } = await open();
    expect(HIDDEN_STEPS).toContain(await missingOn(user, way));
  });
});
