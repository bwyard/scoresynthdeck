import { waitFor, within } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import type { Deck } from './deck';
import { PIANO } from './parts';
import { stays } from './pulling.svelte';
import { NEW_LAYER } from './test/fake-deck';
import { openKnobs } from './test/open-knobs';
import { onScreen } from './test/app';

/** A deck with two layers of the organ, which begin at these moments. */
const LAYERS = [[230, 700], [10]];
const inOrder = async <Item>(items: readonly Item[], act: (item: Item) => Promise<unknown>) => {
  await items.reduce(async (before, item) => {
    await before;
    await act(item);
  }, Promise.resolve());
};
const played = (deck: Deck) =>
  inOrder(LAYERS, async (begins) => {
    await deck.edit({ kind: 'newLayer' });
    const layer = LAYERS.indexOf(begins);
    await inOrder(begins, (at) =>
      deck.edit({
        kind: 'note',
        how: { kind: 'add', layer, at, length: 100, part: PIANO, note: 60 },
      }),
    );
  });

const open = async () => {
  const opened = await openKnobs(true);
  const { deck, user } = opened;
  const page = onScreen();
  const button = (name: string) => page.getByRole('button', { name });
  const press = (name: string) => user.click(button(name));
  await press('Build');
  await press('More');
  await press('Layers');
  await press('Quantize');
  await played(deck);
  deck.tell('song', (await deck.everything()).song);
  const group = (name: string) => within(page.getByRole('group', { name }));
  const pressIn = (name: string, choice: string) =>
    user.click(group(name).getByRole('button', { name: choice }));
  const begins = () =>
    opened.session.tape.song.layers.map(({ notes }) => notes.map(({ at }) => at));
  return { ...opened, page, button, press, group, pressIn, begins };
};
const SIXTEENTH = { length: 'sixteenth', triplet: false };

describe('Quantize while recording', () => {
  it('is off, and then the deck gets how far and to which length', async () => {
    const { deck, group, pressIn } = await open();
    const off = group('While you record').getByRole('button', { name: 'Off' });
    expect(off).toHaveAttribute('aria-pressed', 'true');
    // Another length alone turns nothing on.
    await pressIn('To the nearest', 'Eighth');
    await pressIn('To the nearest', '16th');
    expect(deck.pullRecorded).not.toHaveBeenCalled();
    await pressIn('While you record', 'A little');
    expect(deck.pullRecorded).toHaveBeenLastCalledWith({ grid: SIXTEENTH, howFar: 50 });
    await pressIn('While you record', 'Fully');
    expect(deck.pullRecorded).toHaveBeenLastCalledWith({ grid: SIXTEENTH, howFar: 100 });
    await pressIn('To the nearest', '32nd');
    await pressIn('To the nearest', 'Triplet');
    const grid = { length: 'thirtySecond', triplet: true };
    expect(deck.pullRecorded).toHaveBeenLastCalledWith({ grid, howFar: 100 });
    await pressIn('While you record', 'Off');
    expect(deck.pullRecorded).toHaveBeenLastCalledWith(null);
  });
});

describe('Quantize for a layer', () => {
  it('moves only the chosen layer, and one Undo brings it back', async () => {
    const { deck, page, press, begins } = await open();
    expect(page.getByText(/^The beat is in time already/)).toBeVisible();
    expect(page.queryByRole('button', { name: 'Quantize this layer' })).toBeNull();
    await press('Next layer');
    await press('Less far');
    await press('Less far');
    await press('Quantize this layer');
    const pull = { grid: SIXTEENTH, howFar: 50 };
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'pull', layer: 0, pull });
    expect(begins()).toEqual([[235, 710], [10]]);
    expect(page.getByRole('status')).toHaveTextContent(
      'Quantized 50% of the way to the nearest 16th. Undo brings it back',
    );
    deck.tell('control', { kind: 'press', button: 'undo' });
    await waitFor(() => {
      expect(begins()).toEqual([[230, 700], [10]]);
    });
    await press('Further');
    await press('Further');
    await press('Further');
    await press('Quantize this layer');
    expect(begins()).toEqual([[240, 720], [10]]);
    expect(page.getByRole('status')).toHaveTextContent(
      'Quantized to the nearest 16th. Undo brings it back',
    );
    await press('Quantize this layer');
    expect(page.getByRole('status')).toHaveTextContent('It is in time already');
  });

  it('counts two quick presses one after the other', async () => {
    const { session, begins } = await open();
    session.layering.choose(1);
    session.pulling.turnStrength(-2);
    await Promise.all([session.pulling.pull(), session.pulling.pull()]);
    expect(begins()[0]).toEqual([237, 715]);
  });

  it('moves the layer of the press as far as was chosen then, also when its turn comes later', async () => {
    const { session, begins } = await open();
    session.layering.choose(1);
    session.pulling.turnStrength(-2);
    const presses = [session.pulling.pull(), session.pulling.pull()];
    session.pulling.turnStrength(2);
    session.pulling.chooseLength('quarter');
    session.layering.choose(2);
    await Promise.all(presses);
    expect(begins()).toEqual([[237, 715], [10]]);
  });

  it('leaves another layer alone when its own is gone before its turn', async () => {
    const { deck, session } = await open();
    const { song } = await deck.everything();
    session.layering.choose(1);
    deck.edit.mockClear();
    const left = { ...song, layers: song.layers.slice(1) };
    deck.edit.mockImplementationOnce(() => Promise.resolve(left));
    const presses = [session.pulling.pull(), session.pulling.pull()];
    await Promise.all(presses);
    expect(deck.edit).toHaveBeenCalledOnce();
  });

  it('says what stays as it is', () => {
    const line = [{ at: 0, pitch: 60, volume: 0.5 }];
    const note = {
      at: 3,
      length: 100,
      note: 60,
      loudness: 0.8,
      sound: 'Organ',
      part: 0,
      chance: 100,
    };
    expect(stays(undefined)).toContain('The beat is in time');
    expect(stays(NEW_LAYER)).toContain('Nothing is in this layer');
    expect(stays({ ...NEW_LAYER, sounds: ['Microphone'] })).toContain('the microphone recorded');
    expect(stays({ ...NEW_LAYER, sounds: ['Theremin'], lines: [line] })).toContain('theremin');
    expect(stays({ ...NEW_LAYER, notes: [note], lines: [line] })).toBeUndefined();
  });

  it('waits for the end of a recording, and for the lock', async () => {
    const { deck, page, press, begins } = await open();
    await press('Next layer');
    await deck.lock(true);
    await press('Quantize this layer');
    expect(page.getByRole('status')).toHaveTextContent('it is locked');
    await deck.lock(false);
    deck.tell('control', { kind: 'press', button: 'record' });
    await page.findByText(/goes round in the loop/);
    deck.edit.mockClear();
    await press('Quantize this layer');
    expect(page.getByRole('status')).toHaveTextContent('Finish the recording first');
    expect(deck.edit).not.toHaveBeenCalled();
    expect(begins()[0]).toEqual([230, 700]);
  });

  it('is on the knobs too', async () => {
    const { deck, session, names, turn } = await open();
    expect(names().slice(0, 3)).toEqual(['Layer', 'Nearest', 'Record']);
    expect(names()[3]).toBe('How far');
    turn(0, 1);
    expect(session.layering.row?.layer).toBe(0);
    turn(1, -1);
    turn(1, -1);
    turn(2, 1);
    const grid = { length: 'eighth', triplet: false };
    expect(deck.pullRecorded).toHaveBeenLastCalledWith({ grid, howFar: 50 });
    session.turnTo(1, 0.99);
    session.turnTo(2, 0.99);
    const finest = { length: 'thirtySecond', triplet: true };
    expect(deck.pullRecorded).toHaveBeenLastCalledWith({ grid: finest, howFar: 100 });
    turn(3, -1);
    expect(session.dials[3]?.text).toBe('75%');
    session.turnTo(3, 0);
    expect(session.dials[3]?.text).toBe('25%');
    turn(3, -1);
    expect(session.dials[3]?.text).toBe('25%');
    // Further than the end does not count.
    turn(3, -9);
    turn(3, 1);
    expect(session.dials[3]?.text).toBe('50%');
    turn(1, 9);
    turn(2, -9);
    expect(deck.pullRecorded).toHaveBeenLastCalledWith(null);
    expect(session.dials.slice(0, 3).map(({ text }) => text)).toEqual(['1', '32nd Triplet', 'Off']);
  });
});
