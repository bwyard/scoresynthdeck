import { screen, waitFor, within } from '@testing-library/svelte';
import type { UserEvent } from '@testing-library/user-event';
import { describe, expect, it } from 'vitest';
import { linesIn } from './drawing';
import { aboutRow, rowsOf } from './layering.svelte';
import { EMPTY, roundOf, stepInRound, TICKS_IN_BAR } from './song';
import { button } from './test/app';
import { NEW_LAYER } from './test/fake-deck';
import { openKnobs } from './test/open-knobs';
import type { Layer } from './types/Layer';

const point = (at: number) => ({ at, pitch: 60, volume: 0.5 });
const ORGAN: Layer = {
  ...NEW_LAYER,
  sounds: ['Organ'],
  notes: [
    { at: 0, length: 240, note: 60, loudness: 0.8, sound: 'Organ', part: 0, chance: 100 },
    {
      at: 2 * TICKS_IN_BAR,
      length: 240,
      note: 64,
      loudness: 0.8,
      sound: 'Organ',
      part: 0,
      chance: 100,
    },
  ],
};

describe('how long a layer is', () => {
  it.each([
    { own: null, part: 4, is: 4 },
    { own: 1, part: 4, is: 1 },
    { own: 3, part: 4, is: 3 },
    { own: 8, part: 2, is: 2 },
  ])('is $is with $own of its own in a part of $part', ({ own, part, is }) => {
    expect(roundOf({ bars: own }, { bars: part })).toBe(is);
  });

  it('begins again after its bars', () => {
    expect([0, 15, 16, 40, null, -3].map((step) => stepInRound(step, 1))).toEqual([
      0,
      15,
      0,
      8,
      null,
      null,
    ]);
    expect(stepInRound(40, 2)).toBe(8);
  });

  it('is said beside the name only when it is not that of the part', () => {
    const layers = [1, 2, 4, null].map((bars) => ({ ...NEW_LAYER, bars }));
    const rows = rowsOf({ ...EMPTY, bars: 4, layers });
    expect(rows.map(aboutRow)).toEqual(['', 'every bar', 'every 2 bars', '', '']);
    const fill = { ...NEW_LAYER, bars: 1, when: 'lastBar' as const };
    expect(rowsOf({ ...EMPTY, bars: 4, layers: [fill] }).map(aboutRow)).toEqual([
      '',
      'last bar only',
    ]);
    const here = { ...NEW_LAYER, bars: 1, different: true };
    expect(rowsOf({ ...EMPTY, layers: [here] }).map(aboutRow)).toEqual([
      '',
      'every bar, different here',
    ]);
  });

  it('shows a line of the theremin in every round, without what is after its end', () => {
    const lines = [
      [point(0), point(960)],
      [point(TICKS_IN_BAR + 5), point(TICKS_IN_BAR + 9)],
    ];
    const song = { bars: 3 };
    expect(linesIn({ bars: null, lines }, song)).toBe(lines);
    const begins = linesIn({ bars: 1, lines }, song).map(([first]) => first?.at);
    expect(begins).toEqual([0, TICKS_IN_BAR, 2 * TICKS_IN_BAR]);
  });
});

const openLong = async (bars = 4) => {
  const opened = await openKnobs(true);
  const { song } = await opened.deck.everything();
  opened.deck.start({ ...song, bars, layers: [ORGAN] });
  await opened.user.click(button('Layers'));
  const pick = () =>
    opened.user.click(
      within(screen.getByRole('group', { name: '1 Organ' })).getByRole('button', {
        name: / 100$/,
      }),
    );
  return { ...opened, pick };
};
/** The box with the length opens, a number is touched, and it closes. */
const setLoop = async (user: UserEvent, bars: number) => {
  await user.click(button(/^Loop /));
  await user.click(button(new RegExp(`^${String(bars)}, `)));
  await user.click(button('Close'));
};
const round = (bars: number | null) => ({ kind: 'round', layer: 0, bars });

describe('the length of a layer on the page Layers', () => {
  it('gets shorter and longer by touch, and as long as the part is no length of its own', async () => {
    const { deck, user, pick } = await openLong();
    expect(screen.queryByRole('button', { name: /^Loop / })).toBeNull();
    await pick();
    await setLoop(user, 3);
    expect(deck.edit).toHaveBeenLastCalledWith(round(3));
    await setLoop(user, 1);
    expect(deck.edit).toHaveBeenLastCalledWith(round(1));
    expect(screen.getByText('every bar')).toBeVisible();
    await user.click(button(/^Loop /));
    expect(button(/^5, /)).toBeDisabled();
    await user.click(button('Close'));
    await setLoop(user, 4);
    expect(deck.edit).toHaveBeenLastCalledWith(round(null));
    expect(screen.queryByText(/^every/)).toBeNull();
  });

  it('closes its box when a knob goes to the beat, and it stays closed', async () => {
    const { deck, session, user, pick, turn } = await openLong();
    await pick();
    await user.click(button(/^Loop /));
    const asked = deck.edit.mock.calls.length;
    turn(0, -1);
    await waitFor(() => {
      expect(screen.queryByRole('region', { name: 'Loop' })).toBeNull();
    });
    await session.looping.choose(1);
    turn(0, 1);
    expect(await screen.findByRole('button', { name: /^Loop / })).toBeVisible();
    expect(screen.queryByRole('region', { name: 'Loop' })).toBeNull();
    expect(deck.edit).toHaveBeenCalledTimes(asked);
  });

  it('is on the third knob, and every quick turn counts', async () => {
    const { deck, turn, names } = await openLong();
    expect(names().slice(0, 3)).toEqual(['Layer', 'How loud', 'Heard']);
    turn(0, 1);
    await waitFor(() => {
      expect(names().slice(0, 4)).toEqual(['Layer', 'How loud', 'Length', 'Heard']);
    });
    turn(2, -1);
    turn(2, -1);
    await waitFor(() => {
      expect(deck.edit).toHaveBeenLastCalledWith(round(2));
    });
  });

  it('is no question for the beat or in a part of one bar', async () => {
    const { deck, pick, turn } = await openLong(1);
    await pick();
    expect(screen.queryByRole('button', { name: /^Loop / })).toBeNull();
    const asked = deck.edit.mock.calls.length;
    turn(2, -1);
    expect(deck.edit).toHaveBeenCalledTimes(asked);
  });

  it('waits until a recording is finished', async () => {
    const { deck, session, user, pick } = await openLong();
    await pick();
    await session.tape.toggleRecord();
    const asked = deck.edit.mock.calls.length;
    await setLoop(user, 3);
    expect(session.message).toBe('Finish the recording first');
    expect(deck.edit).toHaveBeenCalledTimes(asked);
  });

  it('is how many bars the list of notes has, and what is after them is named', async () => {
    const { deck, user, pick } = await openLong();
    await pick();
    await setLoop(user, 2);
    await user.click(screen.getByRole('button', { name: 'Notes' }));
    const lines = () =>
      within(screen.getByRole('group', { name: 'Steps' })).getAllByRole('button').length;
    expect(lines()).toBe(32);
    expect(screen.getByText('1 more after the end')).toBeVisible();
    await deck.edit({ kind: 'round', layer: 0, bars: null });
  });

  it('lets the line that plays light up in every round', async () => {
    const { deck, session, user, pick } = await openLong();
    await pick();
    await setLoop(user, 1);
    await user.click(screen.getByRole('button', { name: 'Notes' }));
    await session.tape.togglePlay();
    deck.tell('step', 2 * 16 + 5);
    await waitFor(() => {
      expect(session.listing.rows.filter(session.listing.isNow).map(({ step }) => step)).toEqual([
        5,
      ]);
    });
  });
});
