import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';
import App from './App.svelte';
import { loudnessOf, penIn, piecesOf, pointAt, pulled, rubbed } from './drawing';
import { createSession } from './session.svelte';
import { createStore } from './test/app';
import { createFakeDeck } from './test/fake-deck';
import type { Song } from './types/Song';

const LOOP = 2 * 3840;

const open = async () => {
  const deck = createFakeDeck();
  const session = createSession(deck, createStore());
  render(App, { session });
  const user = userEvent.setup();
  await user.click(await screen.findByRole('button', { name: 'Theremin' }));
  await user.click(screen.getByRole('button', { name: 'Draw' }));
  const field = screen.getByRole('button', { name: 'Draw for the theremin here' });
  const capture = vi.fn();
  Object.assign(field, {
    setPointerCapture: capture,
  });
  Object.defineProperties(field, { offsetWidth: { value: 400 }, offsetHeight: { value: 100 } });
  const at = (type: string, x: number, y: number, more: object = {}) =>
    fireEvent(
      field,
      Object.assign(new Event(type, { bubbles: true }), {
        pointerId: 1,
        pointerType: 'mouse',
        pressure: 0.5,
        button: 0,
        buttons: 1,
        offsetX: x,
        offsetY: y,
        clientX: x,
        clientY: y,
        ...more,
      }),
    );
  return { deck, session, user, field, capture, at };
};
/** A song that the deck only gives when told to. */
const songForLater = () => {
  let resolve: (song: Song) => void = () => undefined;
  const promise = new Promise<Song>((give) => {
    resolve = give;
  });
  return {
    promise,
    resolve: (song: Song) => {
      resolve(song);
    },
  };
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

  it('takes every place in between on a deck that is drawn smaller', async () => {
    const { deck, field, at } = await open();
    field.parentElement?.style.setProperty('scale', '0.5');
    await at('pointerdown', 0, 100, { clientX: 0, clientY: 50 });
    const between = [25, 50].map((x) => ({ clientX: x, clientY: 50 }));
    const now = { clientX: 50, clientY: 50, getCoalescedEvents: () => between };
    await at('pointermove', 100, 100, now);
    await at('pointerup', 100, 100, { clientX: 50, clientY: 50 });
    expect(deck.draw).toHaveBeenCalledWith(
      [0, LOOP / 8, LOOP / 4].map((when) => expect.objectContaining({ at: when }) as unknown),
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
    await at('pointerdown', 100, 10, { pointerType: 'pen', button: 5, buttons: 32 });
    await at('pointerup', 200, 10, { pointerType: 'pen', button: 5, buttons: 0 });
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

  it.each(['pointerup', 'pointercancel', 'lostpointercapture'])(
    'goes on when a hand that rests on the screen is gone: %s',
    async (gone) => {
      const { deck, at } = await open();
      await at('pointerdown', 0, 100);
      await at('pointerdown', 300, 0, { pointerId: 2, pointerType: 'touch' });
      await at(gone, 300, 0, { pointerId: 2, pointerType: 'touch' });
      await at('pointermove', 200, 100);
      await at('pointerup', 200, 100);
      expect(deck.draw.mock.lastCall?.[0].map((point) => point.at)).toEqual([0, LOOP / 2]);
    },
  );

  it.each(['pointercancel', 'lostpointercapture'])(
    'forgets a line that the browser takes away: %s',
    async (gone) => {
      const { deck, field, at } = await open();
      await at('pointerdown', 0, 100);
      await at('pointermove', 200, 50);
      expect(field.querySelectorAll('line')).toHaveLength(1);
      await at(gone, 200, 50);
      expect(deck.play).toHaveBeenLastCalledWith(silent);
      expect(field.querySelectorAll('line')).toHaveLength(0);
      deck.play.mockClear();
      await at('pointermove', 300, 50);
      await at('pointerup', 300, 50);
      expect(deck.play).not.toHaveBeenCalled();
      expect(deck.draw).not.toHaveBeenCalled();
    },
  );

  it('keeps a pen that leaves the field, and stays at its edge', async () => {
    const { deck, capture, at } = await open();
    await at('pointerdown', 200, 50, { pointerId: 7 });
    expect(capture).toHaveBeenCalledWith(7);
    await at('pointermove', 500, -40, { pointerId: 7 });
    await at('pointerup', 500, -40, { pointerId: 7 });
    expect(deck.draw.mock.lastCall?.[0].at(-1)).toEqual({ at: LOOP, pitch: 84, volume: 0.7 });
  });

  it('finds every place between two events in something with zoom', async () => {
    const { deck, field, at } = await open();
    field.style.zoom = '0.5';
    await at('pointerdown', 0, 50);
    const between = [
      { clientX: 550, clientY: 325 },
      { clientX: 600, clientY: 300 },
    ];
    const corner = { clientX: 600, clientY: 300, getCoalescedEvents: () => between };
    await at('pointermove', 100, 0, corner);
    await at('pointerup', 100, 0);
    expect(deck.draw.mock.lastCall?.[0].map(({ at: when, pitch }) => [when, pitch])).toEqual([
      [0, 48],
      [LOOP / 4, 66],
      [LOOP / 2, 84],
    ]);
  });

  it('goes on with a line when the last change is undone', async () => {
    const { deck, session, field, at } = await open();
    await at('pointerdown', 0, 100);
    await at('pointermove', 100, 100);
    await session.tape.undo();
    await at('pointermove', 200, 100);
    expect(field.querySelectorAll('line')).toHaveLength(2);
    await at('pointerup', 200, 100);
    expect(deck.draw.mock.lastCall?.[0]).toHaveLength(3);
  });

  it('rubs out all that the eraser goes over while the line before it is still being kept', async () => {
    const { deck, session, at } = await open();
    const kept = songForLater();
    deck.draw.mockReturnValueOnce(kept.promise);
    await at('pointerdown', 0, 100);
    await at('pointerup', 0, 100);
    deck.play.mockClear();
    const back = { pointerType: 'pen', buttons: 32 };
    await at('pointerdown', 100, 50, back);
    kept.resolve(session.tape.song);
    await waitFor(() => {
      expect(session.message).toBe('Undo takes the last line away');
    });
    await at('pointermove', 200, 50, back);
    await at('pointerup', 200, 50, back);
    const range = { kind: 'erase', from: Math.round(0.24 * LOOP), to: Math.round(0.51 * LOOP) };
    expect(deck.edit.mock.calls).toEqual([[range]]);
    expect(deck.play).not.toHaveBeenCalled();
    expect(deck.draw).toHaveBeenCalledOnce();
  });

  it('keeps a new line that begins while the one before it is still being kept', async () => {
    const { deck, session, at } = await open();
    const kept = songForLater();
    deck.draw.mockReturnValueOnce(kept.promise);
    await at('pointerdown', 0, 100);
    await at('pointerup', 0, 100);
    await at('pointerdown', 100, 100);
    kept.resolve(session.tape.song);
    await waitFor(() => {
      expect(session.message).toBe('Undo takes the last line away');
    });
    await at('pointermove', 200, 100);
    await at('pointerup', 200, 100);
    expect(deck.draw.mock.lastCall?.[0].map((point) => point.at)).toEqual([LOOP / 4, LOOP / 2]);
  });

  it('does not draw with the right button of a mouse', async () => {
    const { deck, at } = await open();
    await at('pointerdown', 0, 50, { button: 2, buttons: 2 });
    await at('pointermove', 200, 50, { button: -1, buttons: 2 });
    await at('pointerup', 200, 50, { button: 2, buttons: 0 });
    expect(deck.play).not.toHaveBeenCalled();
    expect(deck.draw).not.toHaveBeenCalled();
  });

  it('does not show a line that is muted', async () => {
    const { session, field, at } = await open();
    await at('pointerdown', 0, 100);
    await at('pointermove', 200, 50);
    await at('pointerup', 200, 50);
    await waitFor(() => {
      expect(session.drawing.lines).toHaveLength(1);
    });
    await session.tape.edit({ kind: 'mute', layer: 0, muted: true });
    await waitFor(() => {
      expect(field.querySelectorAll('line')).toHaveLength(0);
    });
  });

  it('pulls a line to the notes only when asked', async () => {
    const { deck, user, at } = await open();
    await at('pointerdown', 0, 49);
    expect(deck.play.mock.lastCall?.[0]).toMatchObject({ pitch: 66.36 });
    await at('pointerup', 0, 49);
    await user.click(screen.getByRole('button', { name: 'To notes' }));
    await at('pointerdown', 0, 49);
    expect(deck.play.mock.lastCall?.[0]).toMatchObject({ pitch: pulled(66.36) });
  });
});

describe('what a pen does', () => {
  it('is known from the browser, or else from the deck', () => {
    const pen = { pointerType: 'pen', pressure: 0.3, buttons: 32 };
    expect(penIn(pen, [0.8, false])).toEqual([0.3, true]);
    expect(penIn({ ...pen, buttons: 1 }, null)).toEqual([0.3, false]);
    expect(penIn({ pointerType: 'mouse', pressure: 0.5, buttons: 1 }, [0.8, false])).toEqual([
      0.8,
      false,
    ]);
    expect(loudnessOf(null)).toBe(0.7);
    expect([-1, 0.5, 2].map((hard) => loudnessOf([hard, false]))).toEqual([0.05, 0.525, 1]);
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
    expect(rubbed([{ right: 2, up: 0 }])).toEqual({ from: 1, to: 1 });
  });

  it('is drawn in pieces between its points', () => {
    const line = [
      { at: 0, pitch: 48, volume: 0 },
      { at: 1920, pitch: 84, volume: 1 },
    ];
    expect(piecesOf(line, 3840)).toEqual([{ from: [0, 1], to: [0.5, 0], volume: 0.5 }]);
  });
});
