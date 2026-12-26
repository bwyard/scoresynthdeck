import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { describe, expect, it } from 'vitest';
import App from './App.svelte';
import { loudnessOf, penIn, piecesOf, pointAt, pulled, rubbed } from './drawing';
import { createSession } from './session.svelte';
import { createFakeDeck } from './test/fake-deck';

const LOOP = 2 * 3840;

const open = async () => {
  const deck = createFakeDeck();
  const session = createSession(deck, { getItem: () => null, setItem: () => undefined });
  render(App, { session });
  const user = userEvent.setup();
  await user.click(await screen.findByRole('button', { name: 'Theremin' }));
  await user.click(screen.getByRole('button', { name: 'Draw' }));
  const field = screen.getByRole('button', { name: 'Draw for the theremin here' });
  Object.assign(field, {
    setPointerCapture: () => undefined,
    getBoundingClientRect: () => ({ width: 400, height: 100 }),
  });
  Object.defineProperties(field, { offsetWidth: { value: 400 }, offsetHeight: { value: 100 } });
  const at = (type: string, x: number, y: number, more: object = {}) =>
    fireEvent(
      field,
      Object.assign(new Event(type, { bubbles: true }), {
        pointerId: 1,
        pointerType: 'mouse',
        pressure: 0.5,
        buttons: 1,
        offsetX: x,
        offsetY: y,
        clientX: x,
        clientY: y,
        ...more,
      }),
    );
  return { deck, session, user, field, at };
};
const silent = expect.objectContaining({ kind: 'drawing', volume: 0 }) as unknown;

describe('drawing for the theremin', () => {
  it('sounds while a line is drawn, and keeps it when the pen lifts', async () => {
    const { deck, field, at } = await open();
    await at('pointerdown', 0, 100);
    expect(deck.play).toHaveBeenLastCalledWith({ kind: 'drawing', pitch: 48, volume: 0.7 });
    await at('pointermove', 200, 50);
    expect(deck.play).toHaveBeenLastCalledWith({ kind: 'drawing', pitch: 66, volume: 0.7 });
    expect(deck.draw).not.toHaveBeenCalled();
    await at('pointerup', 200, 50);
    expect(deck.play).toHaveBeenLastCalledWith(silent);
    expect(deck.draw).toHaveBeenCalledWith([
      { at: 0, pitch: 48, volume: 0.7 },
      { at: LOOP / 2, pitch: 66, volume: 0.7 },
    ]);
    await waitFor(() => {
      expect(field.querySelectorAll('line')).toHaveLength(1);
    });
  });

  it('is as loud as a pen presses, and takes every place the browser knows', async () => {
    const { deck, at } = await open();
    const pen = { pointerType: 'pen', pressure: 1 };
    await at('pointerdown', 0, 100, pen);
    const between = [50, 100].map((x) => ({ clientX: x, clientY: 100 }));
    await at('pointermove', 100, 100, { ...pen, getCoalescedEvents: () => between });
    await at('pointerup', 100, 100, pen);
    expect(deck.draw).toHaveBeenCalledWith(
      [0, LOOP / 8, LOOP / 4].map((when) => ({ at: when, pitch: 48, volume: 1 })),
    );
  });

  it('takes the pressure from the deck where every pen looks like a mouse', async () => {
    const { deck, at } = await open();
    deck.tell('pen', [0, false]);
    await at('pointerdown', 0, 100);
    deck.tell('pen', [1, false]);
    await at('pointermove', 100, 100);
    await at('pointerup', 100, 100);
    const [stroke] = deck.draw.mock.lastCall ?? [];
    expect(stroke?.map(({ volume }) => volume)).toEqual([0.05, 1]);
  });

  it('rubs out with the button, and with the back of a pen', async () => {
    const { deck, user, at } = await open();
    await user.click(screen.getByRole('button', { name: 'Erase' }));
    await at('pointerdown', 100, 10);
    await at('pointermove', 200, 90);
    await at('pointerup', 200, 90);
    const range = { kind: 'erase', from: Math.round(0.24 * LOOP), to: Math.round(0.51 * LOOP) };
    expect(deck.edit).toHaveBeenLastCalledWith(range);
    await user.click(screen.getByRole('button', { name: 'Erase' }));
    deck.edit.mockClear();
    await at('pointerdown', 100, 10, { pointerType: 'pen', buttons: 32 });
    await at('pointerup', 200, 10, { pointerType: 'pen', buttons: 0 });
    expect(deck.edit).toHaveBeenCalledOnce();
    expect(deck.draw).not.toHaveBeenCalled();
    expect(deck.play).not.toHaveBeenCalled();
  });

  it('clears every line, and only when there is one', async () => {
    const { deck, user, at } = await open();
    const clear = screen.getByRole('button', { name: 'Clear' });
    expect(clear).toBeDisabled();
    await at('pointerdown', 0, 50);
    await at('pointerup', 0, 50);
    await waitFor(() => {
      expect(clear).toBeEnabled();
    });
    await user.click(clear);
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'clearLines' });
    expect(clear).toBeDisabled();
  });

  it('listens to one pen at a time, and stops when the page is left', async () => {
    const { deck, session, at } = await open();
    await at('pointerdown', 0, 100);
    await at('pointerdown', 300, 0, { pointerId: 2, pointerType: 'touch' });
    await at('pointermove', 300, 0, { pointerId: 2, pointerType: 'touch' });
    expect(deck.play).toHaveBeenCalledOnce();
    session.commands.back();
    await screen.findByRole('button', { name: 'Shape' });
    expect(deck.play).toHaveBeenLastCalledWith(silent);
    expect(deck.draw).not.toHaveBeenCalled();
  });
});

describe('what a pen does', () => {
  it('is known from the browser, or else from the deck', () => {
    const pen = { pointerType: 'pen', pressure: 0.3, buttons: 32 };
    expect(penIn(pen, null)).toEqual([0.3, true]);
    expect(penIn({ pointerType: 'mouse', pressure: 0.5, buttons: 1 }, [0.8, false])).toEqual([
      0.8,
      false,
    ]);
    expect(loudnessOf(null)).toBe(0.7);
  });

  it('is pulled towards a note, but still glides', () => {
    expect(pulled(60)).toBe(60);
    expect(pulled(60.2)).toBeCloseTo(60.032);
    expect(pulled(60.5)).toBeCloseTo(60.5);
    expect(pulled(59.8)).toBeCloseTo(59.968);
  });

  it('stays within the loop and its three octaves', () => {
    const loop = { length: 3840, volume: 1, toNotes: false };
    expect(pointAt({ right: 2, up: -1 }, loop)).toEqual({ at: 3840, pitch: 48, volume: 1 });
    expect(rubbed([{ right: -1, up: 0 }])).toEqual({ from: 0, to: 0 });
  });

  it('is drawn in pieces between its points', () => {
    const line = [
      { at: 0, pitch: 48, volume: 0 },
      { at: 1920, pitch: 84, volume: 1 },
    ];
    expect(piecesOf(line, 3840)).toEqual([{ from: [0, 1], to: [0.5, 0], volume: 0.5 }]);
  });
});
