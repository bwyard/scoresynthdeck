import { screen, waitFor, within } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { outsideText } from './length';
import { EMPTY, TICKS_IN_BAR } from './song';
import { steer } from './steer';
import { NEW_LAYER } from './test/fake-deck';
import { button, openDrawn, status } from './test/app';
import type { Song } from './types/Song';

const note = (bar: number) => ({
  at: (bar - 1) * TICKS_IN_BAR,
  length: 240,
  note: 60,
  loudness: 1,
  sound: 'Organ',
  part: 0,
  chance: 100,
});
const layer = { ...NEW_LAYER, sounds: ['Organ'], notes: [note(1), note(3), note(4)] };
const LOOP: Song = { ...EMPTY, bars: 4, layers: [layer], canUndo: true };
const onScreen = () => within(screen.getByRole('region', { name: 'Screen' }));
const sheet = () => within(onScreen().getByRole('region', { name: 'Loop' }));
const loopButton = (length: string) => onScreen().getByRole('button', { name: `Loop ${length}` });

const openLoop = async () => {
  const all = await openDrawn();
  all.deck.start(LOOP);
  return all;
};

describe('the button for how long the loop is', () => {
  it.each([[['Beat']], [['Build']], [['Build', 'Notes']]])('is on %s', async (way) => {
    const { user } = await openLoop();
    await way.reduce(async (before, name) => {
      await before;
      await user.click(onScreen().getByRole('button', { name }));
    }, Promise.resolve());
    await user.click(loopButton('4 bars'));
    await user.click(sheet().getByRole('button', { name: '6, 14.4 seconds' }));
    expect(sheet().getByRole('heading')).toHaveTextContent('Loop 6 bars, 14.4 seconds');
    await user.click(sheet().getByRole('button', { name: 'Close' }));
    expect(loopButton('6 bars')).toBeVisible();
    expect(onScreen().queryByRole('region', { name: 'Loop' })).toBeNull();
  });

  it('says how many notes are outside, and Undo brings them back', async () => {
    const { user } = await openLoop();
    await user.click(onScreen().getByRole('button', { name: 'Beat' }));
    await user.click(loopButton('4 bars'));
    await user.click(sheet().getByRole('button', { name: '2, 4.8 seconds' }));
    expect(sheet().getByText('2 notes are outside now. Undo brings them back.')).toBeVisible();
    await user.click(button('Undo'));
    expect(sheet().getByRole('heading')).toHaveTextContent('Loop 4 bars, 9.6 seconds');
    expect(sheet().queryByText(/outside/)).toBeNull();
  });

  it('only gets longer while it is locked', async () => {
    const { deck, user } = await openLoop();
    await user.click(onScreen().getByRole('button', { name: 'Settings' }));
    await user.click(onScreen().getByRole('button', { name: /^Playing live/ }));
    await user.click(onScreen().getByRole('button', { name: 'Lock' }));
    expect(deck.lock).toHaveBeenCalledWith(true);
    await user.click(onScreen().getByRole('button', { name: 'Beat' }));
    await user.click(loopButton('4 bars'));
    await user.click(sheet().getByRole('button', { name: '2, 4.8 seconds' }));
    expect(sheet().getByText('Locked. Only longer works.')).toBeVisible();
    expect(sheet().getByRole('heading')).toHaveTextContent('Loop 4 bars, 9.6 seconds');
    await user.click(sheet().getByRole('button', { name: '5, 12.0 seconds' }));
    expect(sheet().getByRole('heading')).toHaveTextContent('Loop 5 bars, 12.0 seconds');
    expect(sheet().queryByText(/Locked/)).toBeNull();
  });

  it('leaves the arrows in the box until it is closed, and with the page it closes too', async () => {
    const { user } = await openLoop();
    await user.click(onScreen().getByRole('button', { name: 'Beat' }));
    await user.click(loopButton('4 bars'));
    expect(sheet().getByRole('button', { name: '4, 9.6 seconds' })).toHaveFocus();
    expect(screen.getByRole('button', { name: 'Sound after' }).closest('[inert]')).not.toBeNull();
    steer(screen.getByRole('region', { name: 'Screen' }), 'ok');
    await user.click(onScreen().getByRole('button', { name: 'Build' }));
    expect(onScreen().queryByRole('region', { name: 'Loop' })).toBeNull();
  });
});

describe('a layer with a length of its own', () => {
  it('has the same button and the same box, up to the length of its part', async () => {
    const { deck, user } = await openLoop();
    await user.click(onScreen().getByRole('button', { name: 'Layers' }));
    const row = onScreen().getAllByRole('button', { name: /^1 .* 100$/ })[0];
    if (row) await user.click(row);
    await user.click(loopButton('4 bars'));
    expect(sheet().getByRole('button', { name: '5, 12.0 seconds' })).toBeDisabled();
    await user.click(sheet().getByRole('button', { name: '1, 2.4 seconds' }));
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'round', layer: 0, bars: 1 });
    expect(sheet().getByRole('heading')).toHaveTextContent('Loop 1 bar, 2.4 seconds');
    expect(sheet().getByRole('button', { name: 'Close' })).toBeVisible();
  });

  it('never lets the box go on to the part when the layer is gone', async () => {
    const { deck, user } = await openLoop();
    deck.start({ ...LOOP, layers: [layer, layer] });
    await user.click(onScreen().getByRole('button', { name: 'Layers' }));
    const row = onScreen().getAllByRole('button', { name: /^2 .* 100$/ })[0];
    if (row) await user.click(row);
    await user.click(loopButton('4 bars'));
    deck.start(LOOP);
    await waitFor(() => {
      expect(onScreen().queryByRole('region', { name: 'Loop' })).toBeNull();
    });
    deck.start({ ...LOOP, layers: [layer, layer] });
    expect(onScreen().queryByRole('region', { name: 'Loop' })).toBeNull();
  });
});

describe('the first recording', () => {
  const record = async (bar: number) => {
    const all = await openDrawn();
    await all.user.click(button('Record'));
    expect(status()).toHaveTextContent('Press Record again and it goes round');
    all.deck.tell('step', (bar - 1) * 16 + 7);
    all.deck.recordsUntil(bar);
    all.deck.addLayer();
    return all;
  };
  const row = () => onScreen().queryByRole('group', { name: /^Loop / });

  it('has a box for every bar, and right after it the loop can be longer or shorter', async () => {
    const { deck, user } = await record(3);
    expect(await onScreen().findByText(/● REC 6\.0 s/)).toBeVisible();
    expect(row()).toBeNull();
    await user.click(button('Record'));
    expect(deck.record).toHaveBeenLastCalledWith(false);
    expect(row()).toHaveAccessibleName('Loop 3 bars');
    await user.click(onScreen().getByRole('button', { name: 'Shorter loop' }));
    expect(row()).toHaveAccessibleName('Loop 2 bars');
    await user.click(onScreen().getByRole('button', { name: 'Longer loop' }));
    expect(row()).toHaveAccessibleName('Loop 3 bars');
  });

  it('takes the row away after two rounds without a touch, with a new recording and with another page', async () => {
    const { deck, user } = await record(2);
    const again = async (rounds: number) => {
      Array.from({ length: rounds }).forEach(() => {
        deck.tell('step', 0);
      });
      await Promise.resolve();
    };
    await user.click(button('Record'));
    await again(2);
    expect(row()).not.toBeNull();
    await user.click(onScreen().getByRole('button', { name: 'Longer loop' }));
    await again(2);
    expect(row()).not.toBeNull();
    await again(1);
    expect(row()).toBeNull();
  });

  it.each([
    ['a new recording', () => button('Record')],
    ['another page', () => onScreen().getByRole('button', { name: 'Songs' })],
  ])('takes the row away with %s', async (_, next) => {
    const { user } = await record(2);
    await user.click(button('Record'));
    expect(row()).not.toBeNull();
    await user.click(next());
    expect(row()).toBeNull();
  });

  it('keeps the row while an arrow is on it', async () => {
    const { deck, user } = await record(2);
    await user.click(button('Record'));
    onScreen().getByRole('button', { name: 'Longer loop' }).focus();
    Array.from({ length: 5 }).forEach(() => {
      deck.tell('step', 0);
    });
    await Promise.resolve();
    expect(row()).not.toBeNull();
  });
});

describe('what is outside of a loop', () => {
  it('is said for one note, for a voice, and not for a layer that is shorter by itself', () => {
    const one = { ...layer, notes: [note(1), note(4)] };
    const said = (one_: typeof layer, bars = 2) => outsideText({ bars, layers: [one_] });
    expect(said(one)).toBe('1 note is outside now. Undo brings it back.');
    expect(said({ ...layer, bars: 1 })).toBeUndefined();
    expect(said({ ...layer, notes: [], sung: 3 * TICKS_IN_BAR })).toBe(
      'A part of it is outside now. Undo brings it back.',
    );
    expect(said({ ...layer, notes: [], sung: 2 * TICKS_IN_BAR })).toBeUndefined();
  });
});
