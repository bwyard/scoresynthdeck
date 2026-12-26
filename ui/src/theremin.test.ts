import { fireEvent, render, screen } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { describe, expect, it } from 'vitest';
import App from './App.svelte';
import { createSession } from './session.svelte';
import { createFakeDeck } from './test/fake-deck';
import { thereminFor } from './theremin';

const open = async () => {
  const deck = createFakeDeck();
  const session = createSession(deck, { getItem: () => null, setItem: () => undefined });
  render(App, { session });
  const user = userEvent.setup();
  await user.click(await screen.findByRole('button', { name: 'Theremin' }));
  const field = screen.getByRole('button', { name: 'Play the theremin here' });
  Object.assign(field, { setPointerCapture: () => undefined });
  Object.defineProperties(field, { offsetWidth: { value: 300 }, offsetHeight: { value: 100 } });
  const at = (type: 'pointerdown' | 'pointermove', x: number, y: number) =>
    fireEvent(
      field,
      Object.assign(new Event(type, { bubbles: true }), { pointerId: 1, offsetX: x, offsetY: y }),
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
    await fireEvent.pointerUp(field);
    expect(deck.play).toHaveBeenLastCalledWith(silent);
  });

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
  });
});
