import { screen, waitFor, within } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { HIDDEN } from './off-screen';
import { EMPTY } from './song';
import {
  ALL_ON_SCREEN,
  button,
  createStore,
  inMore,
  onScreen,
  open,
  openNotes,
  openSteps,
  KICK_STEPS,
  TO_STEPS,
  TO_NOTES,
} from './test/app';
import { NEW_LAYER } from './test/fake-deck';
import { openKnobs } from './test/open-knobs';
import type { Layer } from './types/Layer';
import type { Song } from './types/Song';

const NOTE = { length: 240, note: 60, loudness: 0.8, sound: 'Organ', part: 0, chance: 100 };
const ORGAN: Layer = { ...NEW_LAYER, sounds: ['Organ'], notes: [{ ...NOTE, at: 500 }] };
const named = (title: string, of: number | null = null) => ({ name: null, title, of, bars: 2 });
const place = (section: number, id: number) => ({ id, section, times: 1 });
/** The third place has a part that is different only there. */
const DIFFERENT: Partial<Song> = {
  steps: KICK_STEPS,
  layers: [ORGAN],
  sections: [named('Verse'), named('Chorus'), named('Verse, only here', 0)],
  order: [place(0, 0), place(1, 1), place(2, 2)],
  open: 2,
};
const names = () =>
  onScreen()
    .getAllByRole('button')
    .map((one) => one.getAttribute('aria-label') ?? one.textContent.trim());

/** Goes a way and gives every name of a button that was seen on it. */
const seenOn = async (way: readonly (string | RegExp)[], hidden = HIDDEN) => {
  const song = { ...EMPTY, ...DIFFERENT };
  const { user, unmount } = await openKnobs(true, { song }, hidden);
  const all = await way.reduce<Promise<readonly string[]>>(async (before, name) => {
    const seen = await before;
    await user.click(onScreen().getByRole('button', { name }));
    return [...seen, ...names()];
  }, Promise.resolve(names()));
  unmount();
  return all;
};
const WAYS = [
  [...TO_STEPS, 'More'],
  ['Build', 'More', 'Layers', '1 Organ 100'],
  ['Effects', 'Mixer'],
  ['Build', ...TO_NOTES, /^Bar 1, step 3, C4/, 'More', 'Pick lines'],
];

describe('what is off the screen', () => {
  it('is on no page, and all of it is there with everything on the screen', async () => {
    const seen = async (hidden: typeof HIDDEN) =>
      (
        await WAYS.reduce<Promise<readonly string[]>>(
          async (before, way) => [...(await before), ...(await seenOn(way, hidden))],
          Promise.resolve([]),
        )
      ).join('\n');
    const now = await seen(HIDDEN);
    const all = await seen(ALL_ON_SCREEN);
    expect(HIDDEN.filter((name) => now.includes(name))).toEqual([]);
    expect(HIDDEN.filter((name) => !all.includes(name))).toEqual([]);
  });

  it('gives no knob a job on Notes', async () => {
    const { deck, session, user, turn } = await openKnobs(true, {
      song: { ...EMPTY, layers: [ORGAN] },
    });
    const dials = () => session.dials.map(({ name }) => name);
    await user.click(button('Build'));
    await openNotes(user);
    await user.click(button('More'));
    expect(dials()).toEqual(['Line', 'Steps', 'This sound']);
    turn(1, 3);
    session.turnTo(1, 0.9);
    expect(session.listing.writing.by).toBe(1);
    turn(2, 1);
    await waitFor(() => {
      expect(session.listing.gridText).not.toBe('16th');
    });
    await user.click(button('Pick lines'));
    expect(dials()).not.toContain('Every');
    turn(3, 2);
    session.turnTo(3, 0.9);
    expect(session.listing.picking.every).toBe(4);
    expect(deck.edit).not.toHaveBeenCalled();
  });

  it('shows no dots on the beat, also when somebody chose them before', async () => {
    const store = createStore({ 'calm other sounds': 'yes' });
    const { deck, user } = await open({ device: true }, store);
    const steps = Array.from({ length: 17 }, (_, part) => (part === 2 ? [33] : []));
    deck.start({ ...EMPTY, steps });
    await openSteps(user);
    deck.tell('live', { kind: 'noteOn', part: 3, note: 35, velocity: 1 });
    expect(document.querySelectorAll('.dots i')).toHaveLength(0);
    expect(screen.queryByText(/Also playing/)).toBeNull();
    await user.click(button('More'));
    expect(screen.getByText(/Also playing/)).toBeVisible();
    expect(store.getItem('calm other sounds')).toBe('yes');
  });
});

describe('a part that is different in one place already', () => {
  it('says so, and how to change the other places', async () => {
    const { deck, user } = await open();
    deck.start({ ...EMPTY, ...DIFFERENT });
    await user.click(button('Build'));
    await user.click(button('More'));
    const what = within(screen.getByRole('group', { name: 'What a change is for' }));
    expect(what.queryAllByRole('button')).toEqual([]);
    expect(
      what.getByText(/^Heard in place 3 and nowhere else\. To change the others/),
    ).toBeVisible();
    await user.click(button('Close'));
    await user.click(button(/^Verse, place 1/));
    expect(deck.edit).toHaveBeenLastCalledWith({
      kind: 'arrange',
      how: { kind: 'open', section: 0 },
    });
    await user.click(button('More'));
    expect(
      screen.getByText('Heard in all 2 places. What is different in place 3 stays'),
    ).toBeVisible();
  });

  it('can be taken out', async () => {
    const { deck, user } = await open();
    deck.start({ ...EMPTY, ...DIFFERENT });
    await user.click(button('Build'));
    await user.click(button('Take out'));
    expect(deck.edit).toHaveBeenLastCalledWith({
      kind: 'arrange',
      how: { kind: 'remove', place: 2 },
    });
    await inMore(user, 'Layers');
  });
});
