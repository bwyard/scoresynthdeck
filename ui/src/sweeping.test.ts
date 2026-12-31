import { fireEvent, screen, waitFor, within } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { aboutRow, rowsOf } from './layering.svelte';
import { isWaiting, layerName } from './layers';
import { closedText } from './listing-text';
import { HIDDEN } from './off-screen';
import { EMPTY, TICKS_IN_BAR } from './song';
import { sizesUpTo } from './sweeping.svelte';
import { slopeOf, straightMove } from './slope';
import { sweepName } from './sweep';
import { ALL_ON_SCREEN, button, status, openNotes } from './test/app';
import { NEW_LAYER } from './test/fake-deck';
import { openKnobs } from './test/open-knobs';
import type { Layer } from './types/Layer';
import type { Song } from './types/Song';
import type { Sweep } from './types/Sweep';

const FILTER: Sweep = {
  dial: { kind: 'shape', dial: 'cutoff' },
  knob: null,
  sound: 'Organ',
  ticks: 4 * TICKS_IN_BAR,
  points: straightMove({ from: 0.2, to: 1, over: 2 }, 4),
};
const MOVE: Layer = { ...NEW_LAYER, bars: 4, sweep: FILTER };
const NOTE = { at: 0, length: 240, note: 60, loudness: 0.8, sound: 'Organ', part: 0, chance: 100 };
const ORGAN: Layer = {
  ...NEW_LAYER,
  sounds: ['Organ'],
  notes: [NOTE],
  knobs: [{ knob: 1, name: 'Brightness' }],
};

const openPage = async (song: Partial<Song> = {}, layer = 'Beat') => {
  const opened = await openKnobs(
    true,
    { song: { ...EMPTY, layers: [ORGAN], ...song } },
    ALL_ON_SCREEN,
  );
  await opened.user.click(button('Build'));
  await opened.user.click(button('More'));
  await opened.user.click(button('Layers'));
  const row = screen.getByRole('group', { name: layer });
  await opened.user.click(within(row).getByRole('button', { name: / [0-9]+$/ }));
  await opened.user.click(button('Slow move'));
  const texts = () => opened.session.dials.slice(0, 4).map(({ text }) => text);
  return { ...opened, texts, page: screen.getByRole('region', { name: 'Slow move' }) };
};

describe('what a slow move is called and how it looks', () => {
  it.each([
    { sweep: FILTER, name: 'Cutoff move: Organ' },
    { sweep: { ...FILTER, dial: { kind: 'effect', dial: 'echo' } }, name: 'Delay move: Organ' },
    {
      sweep: { ...FILTER, dial: { kind: 'effect', dial: 'room' }, sound: null },
      name: 'Room size move',
    },
    {
      sweep: { ...FILTER, dial: { kind: 'knob', knob: 1 }, knob: 'Color' },
      name: 'Color move: Organ',
    },
  ] as const)('is $name', ({ sweep, name }) => {
    expect(sweepName(sweep)).toBe(name);
    expect(layerName({ sounds: [], sweep })).toBe(name);
  });

  it('is level before its first point and after its last one', () => {
    expect(slopeOf(FILTER)).toBe('0,80 50,80 100,0 100,0');
    expect(slopeOf({ ticks: 100, points: [{ at: 25, value: 0.5 }] })).toBe('0,50 25,50 100,50');
    expect(slopeOf({ ticks: 100, points: [] })).toBe('');
  });

  it('can take as many bars as the part plays in a row', () => {
    expect(sizesUpTo(1)).toEqual([1]);
    expect(sizesUpTo(16)).toEqual([1, 2, 4, 8, 16]);
    expect(sizesUpTo(12)).toEqual([1, 2, 4, 8, 12]);
  });
});

describe('a slow move between the other layers', () => {
  it('says how long it is, also when that is longer than its part', () => {
    const [, whole, short] = rowsOf({
      ...EMPTY,
      bars: 2,
      longestMove: 8,
      layers: [
        { ...MOVE, bars: 8 },
        { ...MOVE, bars: 3, different: true },
      ],
    });
    expect(whole).toMatchObject({ bars: 8, most: 8, isWhole: true, isMove: true });
    expect([whole, short].map((row) => row && aboutRow(row))).toEqual([
      '8 bars',
      '3 bars, different here',
    ]);
  });

  it('has no notes to change, and is no layer that waits for notes', () => {
    expect(closedText(MOVE)).toBe('This turns a knob. It has no notes to change.');
    expect(isWaiting(MOVE)).toBe(false);
    expect(isWaiting(NEW_LAYER)).toBe(true);
  });

  it.each([
    { hidden: ALL_ON_SCREEN, says: 'make it again: pick Organ, then Slow move.' },
    { hidden: HIDDEN, says: 'turn the same knob again while you record.' },
  ])('can be off, shorter or gone, but it is not loud or soft: $says', async ({ hidden, says }) => {
    const song = { ...EMPTY, longestMove: 16, layers: [ORGAN, { ...MOVE, bars: 16 }] };
    const { deck, session, user, names } = await openKnobs(true, { song }, hidden);
    await user.click(button('Build'));
    await user.click(button('More'));
    await user.click(button('Layers'));
    const row = screen.getByRole('group', { name: '2 Cutoff move: Organ' });
    await user.click(within(row).getByRole('button', { name: /16 bars/ }));
    expect(screen.getByText(`To change it, ${says}`)).toBeVisible();
    expect(names().slice(0, 3)).toEqual(['Layer', 'Length', 'Heard']);
    expect(screen.queryByRole('button', { name: 'Louder' })).toBeNull();
    expect(screen.queryByRole('button', { name: 'Slow move' })).toBeNull();
    expect(screen.queryByRole('button', { name: 'Quantize' })).toBeNull();
    session.turnTo(1, 0.3);
    await user.click(button('Shorter'));
    await waitFor(() => {
      expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'round', layer: 1, bars: 15 });
    });
    await user.click(within(row).getByRole('button', { name: '2 Cutoff move: Organ is on' }));
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'mute', layer: 1, muted: true });
    await user.click(button('Take this layer out'));
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'removeLayer', layer: 1 });
    expect(deck.edit).not.toHaveBeenCalledWith(expect.objectContaining({ kind: 'loudness' }));
  });

  it('is not in the list of notes, not in the groups or the mixer and not among the loops to keep', async () => {
    const { session, user } = await openKnobs(true, {
      song: { ...EMPTY, layers: [MOVE, ORGAN] },
    });
    await user.click(button('Build'));
    await openNotes(user);
    await user.click(button(/^What to show/));
    const choices = within(screen.getByRole('group', { name: 'What to show' }));
    expect(choices.queryByRole('button', { name: /move/ })).toBeNull();
    expect(choices.getByRole('button', { name: '2 Organ' })).toBeVisible();
    expect(session.mixing.sounding.map(({ name }) => name)).toEqual([
      'Pads and beat',
      'Piano keys',
      'Theremin',
      'Layer 2: Organ',
    ]);
    const mixed = session.mixer.lines.map(({ name }) => name);
    expect(mixed.filter((name) => name.startsWith('Layer'))).toEqual(['Layer 2: Organ']);
    session.layering.choose(1);
    await session.show('pull');
    expect(
      await screen.findByText('This turns a knob. It has no notes to quantize.'),
    ).toBeVisible();
    await session.show('loops');
    expect(await screen.findByText(/A slow move stays in its song/)).toBeVisible();
    expect(screen.queryByRole('button', { name: /^Keep / })).toBeNull();
  });
});

describe('the page Slow move', () => {
  it('opens the filter of the beat over the whole part, with nothing but one press', async () => {
    const { deck, session, user, texts, page } = await openPage();
    expect(texts()).toEqual(['Cutoff', '20', '100', '2 bars']);
    expect(
      within(page).getByText('Cutoff goes from 20 to 100 in 2 bars, for the whole beat.'),
    ).toBeVisible();
    await user.click(button('Make it'));
    expect(deck.edit).toHaveBeenLastCalledWith({
      kind: 'sweep',
      layer: null,
      dial: { kind: 'shape', dial: 'cutoff' },
      from: 0.2,
      to: 1,
      bars: 2,
    });
    expect(session.side).toBe('layers');
    expect(session.layering.row?.name).toBe('2 Cutoff move: Beat');
    expect(status()).toHaveTextContent('Press Play to hear it. Undo takes it away');
    await session.commands.undo();
    await waitFor(() => {
      expect(session.layering.rows).toHaveLength(2);
    });
  });

  it('is set by touch, and says what will happen', async () => {
    const order = [{ id: 0, section: 0, times: 2 }];
    const { deck, user, page } = await openPage({ bars: 8, longestMove: 16, order }, '1 Organ');
    const knob = within(page).getByRole('combobox', { name: 'What moves' });
    await fireEvent.change(knob, { target: { value: '4' } });
    await user.click(button('From: less'));
    await user.click(button('To: less'));
    await user.click(button('To: more'));
    await user.click(button('To: more'));
    await user.click(button('Over: less'));
    expect(
      within(page).getByText(
        'Brightness stays at 15 for 8 bars, and then goes to 100 in 8 bars, for Organ everywhere in this part.',
      ),
    ).toBeVisible();
    await user.click(button('Make it'));
    expect(deck.edit).toHaveBeenLastCalledWith({
      kind: 'sweep',
      layer: 0,
      dial: { kind: 'knob', knob: 1 },
      from: 0.15,
      to: 1,
      bars: 8,
    });
  });

  it('chooses the move it changed, and not another one of the same knob', async () => {
    const bass = { ...ORGAN, sounds: ['Bass'] };
    const bassMove = { ...MOVE, sweep: { ...FILTER, sound: 'Bass' } };
    const layers = [ORGAN, bass, MOVE, bassMove];
    const { deck, session, user } = await openPage({ bars: 4, longestMove: 4, layers }, '1 Organ');
    const again = async () => {
      await user.click(button('Make it'));
      expect(session.layering.row?.name).toBe('3 Cutoff move: Organ');
    };
    await again();
    // The same once more changes nothing.
    session.layering.choose(1);
    await session.show('sweep');
    await again();
    await user.click(button('Take this layer out'));
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'removeLayer', layer: 2 });
  });

  it('chooses the move of the beat when the same one is made again', async () => {
    const beatMove = {
      ...MOVE,
      bars: 2,
      sweep: { ...FILTER, sound: 'Beat', ticks: 2 * TICKS_IN_BAR },
    };
    const sweep = { ...beatMove.sweep, points: straightMove({ from: 0.2, to: 1, over: 2 }, 2) };
    const { session, user } = await openPage({ layers: [{ ...beatMove, sweep }, MOVE] });
    await user.click(button('Make it'));
    expect(session.layering.row?.name).toBe('1 Cutoff move: Beat');
  });

  it.each([
    { order: [], text: /give the loop more bars/ },
    { order: [{ id: 0, section: 0, times: 1 }], text: /press More often on Build first/ },
  ])('says how to get a longer one with $order.length parts', async ({ order, text }) => {
    const { page } = await openPage({ order });
    expect(within(page).getByText(text)).toBeVisible();
  });

  it('is set with the four knobs too', async () => {
    const { deck, session, user, turn, names, texts } = await openPage({ bars: 4, longestMove: 4 });
    expect(names().slice(0, 4)).toEqual(['What moves', 'From', 'To', 'Over']);
    turn(0, 2);
    turn(1, -9);
    turn(2, -10);
    turn(3, -1);
    await waitFor(() => {
      expect(texts()).toEqual(['Delay', '0', '50', '2 bars']);
    });
    await user.click(button('Make it'));
    expect(deck.edit).toHaveBeenLastCalledWith(
      expect.objectContaining({ dial: { kind: 'effect', dial: 'echo' }, from: 0, to: 0.5 }),
    );
    expect(session.layering.row?.name).toBe('2 Delay move');
  });

  it('has only the knobs of the whole song for a voice, which has no sound to change', async () => {
    const voice: Layer = { ...NEW_LAYER, sounds: ['Microphone'] };
    const { page } = await openPage({ layers: [voice] }, '1 Microphone');
    const all = within(page)
      .getAllByRole('option')
      .map(({ textContent }) => textContent);
    expect(all).toEqual(['Delay', 'Delay time', 'Reverb', 'Room size']);
    expect(within(page).getByText(/for everything you hear\.$/)).toBeVisible();
  });

  it('waits until a recording is finished, and stays when it is refused', async () => {
    const { deck, session, user } = await openPage();
    await session.tape.toggleRecord();
    await user.click(button('Make it'));
    expect(session.message).toBe('Finish the recording first');
    await session.tape.toggleRecord();
    deck.edit.mockRejectedValueOnce(new Error('no room'));
    await user.click(button('Make it'));
    expect(session.message).toBe('Not done: Error: no room');
    expect(session.side).toBe('sweep');
  });
});

describe('what the screen says after a recording', () => {
  it('tells how to undo a knob that was turned again', async () => {
    const { deck, session } = await openKnobs(true, { song: { ...EMPTY, layers: [ORGAN, MOVE] } });
    const again = { ...FILTER, points: straightMove({ from: 1, to: 0, over: 1 }, 4) };
    const layers = [ORGAN, { ...MOVE, sweep: again }];
    await session.tape.toggleRecord();
    deck.record.mockResolvedValueOnce({ ...EMPTY, layers });
    await session.tape.toggleRecord();
    expect(session.message).toBe('Undo takes away what you recorded');
  });
});
