import { render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { tick } from 'svelte';
import { describe, expect, it } from 'vitest';
import App from './App.svelte';
import { createSession } from './session.svelte';
import { STILL } from './movement';
import { PLAIN, shapeBy, shapeTo } from './shape';
import { createFakeDeck } from './test/fake-deck';

const open = async (device: boolean) => {
  const deck = createFakeDeck({ device });
  const session = createSession(deck, { getItem: () => null, setItem: () => undefined });
  render(App, { session });
  await waitFor(() => {
    expect(session.device).toBe(device);
    expect(session.parts).not.toHaveLength(0);
  });
  await tick();
  const shape = screen.getByRole('button', { name: 'Shape' });
  return { deck, session, shape, user: userEvent.setup() };
};

describe('shaping a sound', () => {
  it('gives the first four knobs another job, and the volume stays', async () => {
    const { deck, session, shape, user } = await open(true);
    const turn = (knob: number, by: number) => {
      deck.tell('control', { kind: 'turn', knob, by });
    };
    await user.click(shape);
    expect(session.dials.map(({ name }) => name)).toEqual([
      'Start',
      'Fade',
      'Filter',
      'Edge',
      'Volume',
    ]);
    turn(0, 10);
    expect(deck.play).toHaveBeenLastCalledWith({
      kind: 'shape',
      part: 0,
      dial: 'attack',
      value: 0.3,
    });
    turn(4, 1);
    expect(deck.play).toHaveBeenLastCalledWith({ kind: 'volume', part: 0, value: 0.53 });
    await user.click(shape);
    await user.click(shape);
    turn(0, 1);
    expect(deck.play).toHaveBeenLastCalledWith({ kind: 'knob', part: 0, knob: 0, value: 0.53 });
  });

  it('works with the sliders of the computer', async () => {
    const { deck, session, shape, user } = await open(false);
    await user.click(shape);
    expect(screen.getByRole('slider', { name: 'Filter' })).toHaveValue('100');
    session.turnTo(2, 0.4);
    expect(deck.play).toHaveBeenLastCalledWith({
      kind: 'shape',
      part: 0,
      dial: 'cutoff',
      value: 0.4,
    });
  });

  it('leaves the knobs of the other pages alone', async () => {
    const { session, shape, user } = await open(true);
    await user.click(shape);
    await session.show('beat');
    expect(session.dials[0]?.name).toBe('Pad');
    await session.show('sounds');
    expect(session.dials[0]?.name).toBe('Group');
  });

  it('says that the sound was changed', async () => {
    const { deck, session } = await open(true);
    const parts = session.parts.map((part) => ({ ...part, shape: { ...PLAIN, cutoff: 0.5 } }));
    deck.tell('parts', parts);
    expect(session.isChanged).toBe(true);
  });

  it('stays between the ends, and has no more than four knobs', () => {
    const part = { sound: 0, knobs: [], note: 60, volume: 0.5, shape: PLAIN, movement: STILL };
    expect(shapeBy(1, part, 2, 5)).toMatchObject({ dial: 'cutoff', value: 1 });
    expect(shapeTo(1, 4, 0.5)).toBeUndefined();
  });
});
