import { render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { tick } from 'svelte';
import { describe, expect, it } from 'vitest';
import App from './App.svelte';
import { KINDS, moveBy, movementSliders, moveTo, SPEEDS, STILL, targetsOf } from './movement';
import { createSession } from './session.svelte';
import { PLAIN } from './shape';
import { createFakeDeck } from './test/fake-deck';
import type { Dial } from './types/Dial';
import type { Sound } from './types/Sound';

const open = async (device: boolean) => {
  const deck = createFakeDeck({ device });
  const session = createSession(deck, { getItem: () => null, setItem: () => undefined });
  render(App, { session });
  await waitFor(() => {
    expect(session.device).toBe(device);
    expect(session.parts).not.toHaveLength(0);
  });
  await tick();
  const user = userEvent.setup();
  const shape = screen.getByRole('button', { name: 'Shape' });
  await user.click(shape);
  await user.click(shape);
  return { deck, session, shape, user };
};
const names = (session: { dials: readonly { name: string }[] }) =>
  session.dials.map(({ name }) => name);
const PART = { sound: 0, knobs: [], note: 60, volume: 0.5, shape: PLAIN, movement: STILL };

describe('a sound that moves by itself', () => {
  it('is behind the button of the shape, which says so', async () => {
    const { session, shape, user } = await open(true);
    expect(shape).toHaveTextContent('Move');
    expect(shape).toHaveAttribute('aria-pressed', 'true');
    expect(names(session)).toEqual(['Moves', 'How much', 'How fast', 'How', 'Volume']);
    await user.click(shape);
    expect(shape).toHaveTextContent('Shape');
    expect(shape).toHaveAttribute('aria-pressed', 'false');
    expect(names(session)[0]).toBe('Says');
  });

  it('gives the first four knobs another job, and the volume stays', async () => {
    const { deck, session } = await open(true);
    const turn = (knob: number, by: number) => {
      deck.tell('control', { kind: 'turn', knob, by });
    };
    turn(1, 10);
    expect(deck.play).toHaveBeenLastCalledWith({
      kind: 'movement',
      part: 0,
      dial: 'amount',
      value: 0.3,
    });
    turn(4, 1);
    expect(deck.play).toHaveBeenLastCalledWith({ kind: 'volume', part: 0, value: 0.53 });
    await session.show('beat');
    expect(names(session)[0]).toBe('Pad');
  });

  it('works with the slider and the lists of the computer', async () => {
    const { deck, user } = await open(false);
    expect(screen.getByRole('slider', { name: 'How much' })).toHaveValue('0');
    await user.selectOptions(screen.getByRole('combobox', { name: 'How fast' }), '1 beat');
    expect(deck.play).toHaveBeenLastCalledWith({
      kind: 'movement',
      part: 0,
      dial: 'speed',
      value: 8.5 / 11,
    });
  });

  it('goes away for the effects, and begins with the shape again', async () => {
    const { session, shape, user } = await open(true);
    await user.click(screen.getByRole('button', { name: 'Effects' }));
    expect(shape).toHaveTextContent('Shape');
    await user.click(shape);
    expect(names(session)[0]).toBe('Start');
  });

  it('says that the sound was changed', async () => {
    const { deck, session } = await open(true);
    expect(session.isChanged).toBe(false);
    const movement = { ...STILL, amount: 0.5 };
    deck.tell(
      'parts',
      session.parts.map((part) => ({ ...part, movement })),
    );
    expect(session.isChanged).toBe(true);
  });

  it('moves the dials of a sound that are not a list', async () => {
    const { session } = await open(true);
    expect(session.dials[0]?.text).toBe('Pitch');
    const list: Dial = {
      name: 'Preset',
      ends: ['', ''],
      choices: [{ name: 'One', from: 0, words: [] }],
    };
    const dial = (name: string): Dial => ({ name, ends: ['', ''], choices: [] });
    const dials = [list, dial('Bright'), dial('Long'), dial('Fades out')];
    const sound: Sound = { name: 'FM', about: '', dials };
    expect(targetsOf(sound)).toEqual(['Pitch', 'Filter', 'Loudness', 'Bright', 'Long']);
    const at = (what: number) =>
      movementSliders({ ...PART, movement: { ...STILL, what } }, sound)[0]?.text;
    expect([0, 0.3, 0.5, 0.7, 1].map(at)).toEqual(targetsOf(sound));
  });

  it('leaves the names out of the row on the deck that say nothing more', async () => {
    await open(true);
    const row = [...document.querySelectorAll('.knobs span')].map((each) =>
      each.textContent.trim(),
    );
    expect(row).toEqual(['Pitch', 'How much 0', 'How fast Fast', 'Smooth', 'Volume 50']);
  });

  it('begins as a smooth and fast wobble that is off', () => {
    const [, amount, speed, kind] = movementSliders(PART, undefined);
    expect([amount?.value, speed?.text, kind?.text]).toEqual([0, SPEEDS[3], KINDS[0]]);
  });

  it('stays between the ends, and has no more than four knobs', () => {
    expect(moveBy(1, PART, 1, -5)).toMatchObject({ dial: 'amount', value: 0 });
    expect(moveTo(1, 3, 7)).toMatchObject({ dial: 'kind', value: 1 });
    expect(moveTo(1, 4, 0.5)).toBeUndefined();
  });
});
