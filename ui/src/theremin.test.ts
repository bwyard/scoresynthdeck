import { fireEvent, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { describe, expect, it } from 'vitest';
import App from './App.svelte';
import { createSession } from './session.svelte';
import { createStore } from './test/app';
import { createFakeDeck } from './test/fake-deck';
import { placeIn } from './pointing';
import { thereminFor } from './theremin';

const open = async () => {
  const deck = createFakeDeck();
  const session = createSession(deck, createStore());
  render(App, { session });
  const user = userEvent.setup();
  await user.click(await screen.findByRole('button', { name: 'Theremin' }));
  const field = screen.getByRole('button', { name: 'Play the theremin here' });
  Object.assign(field, {
    setPointerCapture: () => undefined,
  });
  Object.defineProperties(field, { offsetWidth: { value: 300 }, offsetHeight: { value: 100 } });
  const at = (type: string, x: number, y: number, pointerId = 1) =>
    fireEvent(
      field,
      Object.assign(new Event(type, { bubbles: true }), { pointerId, offsetX: x, offsetY: y }),
    );
  return { deck, session, user, field, at };
};
const silent = expect.objectContaining({ kind: 'theremin', volume: 0 }) as unknown;

describe('the theremin', () => {
  it('follows a finger, and stops when it lets go', async () => {
    const { deck, field, at } = await open();
    await at('pointermove', 10, 10);
    expect(deck.play).not.toHaveBeenCalled();
    await at('pointerdown', 100, 50);
    expect(deck.play).toHaveBeenLastCalledWith({ kind: 'theremin', pitch: 60, volume: 0.5 });
    expect(field).toHaveTextContent('C4');
    await at('pointermove', 200, 0);
    expect(deck.play).toHaveBeenLastCalledWith({ kind: 'theremin', pitch: 72, volume: 1 });
    await at('pointerup', 200, 0);
    expect(deck.play).toHaveBeenLastCalledWith(silent);
  });

  it.each(['pointerup', 'pointercancel', 'lostpointercapture'])(
    'follows the second of two fingers, also when the first is gone: %s',
    async (gone) => {
      const { deck, at } = await open();
      await at('pointerdown', 0, 50);
      await at('pointerdown', 100, 50, 2);
      await at(gone, 0, 50);
      expect(deck.play).toHaveBeenLastCalledWith({ kind: 'theremin', pitch: 60, volume: 0.5 });
      await at('pointermove', 200, 50, 2);
      expect(deck.play).toHaveBeenLastCalledWith({ kind: 'theremin', pitch: 72, volume: 0.5 });
      await at(gone, 200, 50, 2);
      expect(deck.play).toHaveBeenLastCalledWith(silent);
    },
  );

  it('stops when the page is left, and the knobs do nothing there', async () => {
    const { deck, session, at } = await open();
    expect(session.dials).toEqual([]);
    session.turnTo(4, 1);
    deck.tell('control', { kind: 'turn', knob: 0, by: 1 });
    expect(deck.play).not.toHaveBeenCalled();
    await at('pointerdown', 100, 50);
    session.commands.back();
    await screen.findByRole('button', { name: 'Theremin' });
    expect(deck.play).toHaveBeenLastCalledWith(silent);
  });

  it('stays within its three octaves', () => {
    expect(thereminFor({ right: 2, up: -1 })).toEqual({ kind: 'theremin', pitch: 84, volume: 0 });
    expect(thereminFor({ right: -1, up: 2 })).toEqual({ kind: 'theremin', pitch: 48, volume: 1 });
  });
});

/** The same finger, halfway and a quarter down, in something that is drawn at 0.8 of its size. */
it.each([
  { browser: 'Edge', width: 160 },
  { browser: 'WebKit', width: 200 },
])('finds a finger in something with zoom, in $browser', ({ width }) => {
  const outer = document.createElement('div');
  const field = document.createElement('div');
  outer.append(field);
  outer.style.zoom = '0.8';
  document.body.append(outer);
  Object.defineProperties(field, { offsetWidth: { value: 200 }, offsetHeight: { value: 100 } });
  field.getBoundingClientRect = () => new DOMRect(0, 0, width, 0);
  const { right, down } = placeIn({ currentTarget: field, offsetX: 80, offsetY: 20 });
  field.style.zoom = '0.5';
  const both = placeIn({ currentTarget: field, offsetX: 40, offsetY: 10 });
  outer.remove();
  expect(right).toBeCloseTo(0.5);
  expect(down).toBeCloseTo(0.25);
  expect(both.right).toBeCloseTo(0.5);
  expect(both.down).toBeCloseTo(0.25);
});
