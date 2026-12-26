import { render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { tick } from 'svelte';
import { describe, expect, it } from 'vitest';
import App from './App.svelte';
import { ECHO_TIMES, effectBy, effectSliders, effectTo, NO_EFFECTS } from './effects';
import { createSession } from './session.svelte';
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
  const effects = screen.getByRole('button', { name: 'Effects' });
  return { deck, session, effects, user: userEvent.setup() };
};
const names = (session: { dials: readonly { name: string }[] }) =>
  session.dials.map(({ name }) => name);

describe('echo and reverb', () => {
  it('gives the first four knobs another job, and the volume stays', async () => {
    const { deck, session, effects, user } = await open(true);
    const turn = (knob: number, by: number) => {
      deck.tell('control', { kind: 'turn', knob, by });
    };
    await user.click(effects);
    expect(names(session)).toEqual(['Echo', 'Echo time', 'Reverb', 'Room size', 'Volume']);
    turn(0, 10);
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'effect', dial: 'echo', value: 0.3 });
    await waitFor(() => {
      expect(session.dials[0]?.text).toBe('30');
    });
    turn(4, 1);
    expect(deck.play).toHaveBeenLastCalledWith({ kind: 'volume', part: 0, value: 0.53 });
    await user.click(effects);
    turn(0, 1);
    expect(deck.play).toHaveBeenLastCalledWith({ kind: 'knob', part: 0, knob: 0, value: 0.53 });
  });

  it('works with the sliders and the list of the computer', async () => {
    const { deck, effects, user } = await open(false);
    await user.click(effects);
    expect(screen.getByRole('slider', { name: 'Reverb' })).toHaveValue('0');
    await user.selectOptions(screen.getByRole('combobox', { name: 'Echo time' }), '1 beat');
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'effect', dial: 'echoTime', value: 0.75 });
  });

  it('is there instead of the shape, and never both', async () => {
    const { session, effects, user } = await open(true);
    const shape = screen.getByRole('button', { name: 'Shape' });
    await user.click(shape);
    await user.click(effects);
    expect(effects).toHaveAttribute('aria-pressed', 'true');
    expect(shape).toHaveAttribute('aria-pressed', 'false');
    await user.click(shape);
    expect(names(session)[0]).toBe('Start');
    await session.show('sounds');
    expect(names(session)[0]).toBe('Group');
  });

  it('names every echo time, from the shortest to the longest', () => {
    const named = [0, 0.2, 0.4, NO_EFFECTS.echoTime, 0.7, 1].map(
      (echoTime) => effectSliders({ ...NO_EFFECTS, echoTime })[1]?.text,
    );
    expect(named).toEqual(ECHO_TIMES);
  });

  it('stays between the ends, and has no more than four knobs', () => {
    expect(effectBy(NO_EFFECTS, 0, -5)).toMatchObject({ dial: 'echo', value: 0 });
    expect(effectTo(3, 7)).toMatchObject({ dial: 'room', value: 1 });
    expect(effectTo(4, 0.5)).toBeUndefined();
  });
});
