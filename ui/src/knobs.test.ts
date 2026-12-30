import { describe, expect, it } from 'vitest';
import { openKnobs } from './test/open-knobs';

type Button = 'shape' | 'effects';
type Page = {
  readonly page: string;
  /** The buttons that open it, and those that lead back to the sound. */
  readonly there: readonly Button[];
  readonly back: readonly Button[];
  readonly names: readonly string[];
  /** For every knob: what it sets, how many clicks it is turned, and where that ends. */
  readonly turns: readonly (readonly [dial: string, by: number, value: number])[];
  readonly event: object;
};

const PAGES: readonly Page[] = [
  {
    page: 'shape',
    there: ['shape'],
    back: ['shape', 'shape'],
    names: ['Attack', 'Release', 'Cutoff', 'Resonance'],
    turns: [
      ['attack', 10, 0.3],
      ['release', -5, 0.35],
      ['cutoff', 5, 1],
      ['resonance', -5, 0],
    ],
    event: { kind: 'shape', part: 0 },
  },
  {
    page: 'movement',
    there: ['shape', 'shape'],
    back: ['shape'],
    names: ['Moves', 'How much', 'How fast', 'How'],
    turns: [
      ['what', -5, 0],
      ['amount', 10, 0.3],
      ['speed', 5, 3.5 / 11 + 0.15],
      ['kind', 40, 1],
    ],
    event: { kind: 'movement', part: 0 },
  },
  {
    page: 'effects',
    there: ['effects'],
    back: ['effects'],
    names: ['Delay', 'Delay time', 'Reverb', 'Room size'],
    turns: [
      ['echo', -5, 0],
      ['echoTime', 5, 7 / 12 + 0.15],
      ['reverb', 10, 0.3],
      ['room', 40, 1],
    ],
    event: { kind: 'effect' },
  },
];

describe.each(PAGES)('the knobs of the $page', ({ there, back, names, turns, event }) => {
  const openPage = async () => {
    const opened = await openKnobs(true);
    const press = (buttons: readonly Button[]) =>
      buttons.reduce(
        (before, button) => before.then(() => opened.user.click(opened[button])),
        Promise.resolve(),
      );
    await press(there);
    const { deck } = opened;
    const heard = event === PAGES[2]?.event ? deck.edit : deck.play;
    return { ...opened, press, heard };
  };

  it('have another job, and the volume stays', async () => {
    const { deck, press, turn, names: shown } = await openPage();
    expect(shown()).toEqual([...names, 'This sound']);
    turn(4, 1);
    expect(deck.play).toHaveBeenLastCalledWith({ kind: 'volume', part: 0, value: 0.53 });
    await press(back);
    turn(0, 1);
    expect(deck.play).toHaveBeenLastCalledWith({ kind: 'knob', part: 0, knob: 0, value: 0.53 });
  });

  it.each(turns.map(([dial, by, value], knob) => ({ dial, by, value, knob })))(
    'set the $dial with knob $knob, between its ends',
    async ({ dial, by, value, knob }) => {
      const { session, turn, heard } = await openPage();
      turn(knob, by);
      expect(heard).toHaveBeenLastCalledWith({
        ...event,
        dial,
        value: expect.closeTo(value) as unknown,
      });
      session.turnTo(knob, 0.4);
      expect(heard).toHaveBeenLastCalledWith({ ...event, dial, value: 0.4 });
      session.turnTo(knob, 7);
      expect(heard).toHaveBeenLastCalledWith({ ...event, dial, value: 1 });
    },
  );
});
