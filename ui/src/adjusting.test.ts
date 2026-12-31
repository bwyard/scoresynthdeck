import { fireEvent, screen, waitFor, within } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { SAMPLE } from './samples';
import { part, playing } from './test/choosing';
import { openKnobs } from './test/open-knobs';
import { REAL } from './test/real-sounds';
import type { Everything } from './types/Everything';
import type { Part } from './types/Part';

const RECORDING: Part = {
  ...part('Kick'),
  sound: SAMPLE,
  knobs: [0, 1, 0, 0.3],
  sample: { id: 7, root: 60, fine: 0, play: 'once', backwards: false, piece: 0 },
};
/** Claves has only one knob of its own. */
const CLAVES: Part = {
  ...part('Kick'),
  sound: REAL.sounds.findIndex(({ name }) => name === 'Claves'),
};
const [ACID, KICK, CLAVES_PAD, SAMPLE_PAD] = [0, 1, 2, 3];
const PARTS = playing(part('Acid bass'), part('Kick'), CLAVES, RECORDING);
const NAMES = {
  filter: ['Cutoff', 'Resonance'],
  envelope: ['Attack', 'Release'],
  movement: ['Moves', 'How much', 'How fast', 'How'],
};
const OWN = ['Brightness', 'Squelch', 'Falls', 'Fades out'];

const cards = () =>
  within(screen.getByRole('group', { name: 'Settings of this sound' })).getAllByRole('region');
const card = (name: string) => screen.getByRole('region', { name });
const knobsOf = (region: HTMLElement) =>
  within(region)
    .getAllByRole('slider')
    .map((it) => it.getAttribute('aria-label'));
const shown = () => cards().map((it) => [it.getAttribute('aria-label'), knobsOf(it)]);
const chosen = () => screen.getByRole('button', { pressed: true, name: /^(?!All settings)/ });

/** The page with all settings of what a part plays. */
const openAll = async (at: number = ACID, start: Partial<Everything> = {}) => {
  const all = await openKnobs(true, { ...REAL, parts: PARTS, ...start });
  const { user, session, deck, turn } = all;
  const press = async (name: string | RegExp) =>
    user.click(await screen.findByRole('button', { name }));
  session.hearPart(at);
  await press('Sounds');
  await press('All settings');
  deck.play.mockClear();
  return {
    ...all,
    press,
    now: () => session.parts[session.selected],
    /** A knob under the screen, and until the screen shows it. */
    turnUnder: async (knob: number, by: number) => {
      const before = session.dials[knob]?.value;
      turn(knob, by);
      await waitFor(() => {
        expect(session.dials[knob]?.value).not.toBe(before);
      });
    },
    /** A knob on a card, with the keyboard. */
    turnOn: async (name: string, knob: string, key = 'ArrowUp') => {
      await fireEvent.keyDown(within(card(name)).getByRole('slider', { name: knob }), { key });
    },
  };
};

describe('all settings of a sound', () => {
  it('are on cards, with the knobs that only this sound has under its name', async () => {
    const { session, names } = await openAll();
    expect(shown()).toEqual([
      ['Acid bass', OWN],
      ['Filter', NAMES.filter],
      ['Envelope', NAMES.envelope],
      ['Movement', NAMES.movement],
    ]);
    expect(chosen()).toHaveTextContent('Acid bass');
    expect(names()).toEqual([...OWN, 'This sound']);
    expect(session.side).toBe('adjust');
    expect(screen.getByRole('button', { name: 'Sounds' })).toHaveAttribute('aria-current', 'page');
  });

  it.each([
    { name: 'Acid bass', knob: 'Squelch', asks: { kind: 'knob', knob: 1, value: 0.55 } },
    { name: 'Filter', knob: 'Resonance', asks: { kind: 'shape', dial: 'resonance', value: 0.05 } },
    { name: 'Envelope', knob: 'Release', asks: { kind: 'shape', dial: 'release', value: 0.55 } },
    { name: 'Movement', knob: 'How much', asks: { kind: 'movement', dial: 'amount', value: 0.05 } },
  ])('turn on the card $name, which is the chosen one then', async ({ name, knob, asks }) => {
    const { deck, turnOn } = await openAll();
    await turnOn(name, knob);
    expect(deck.play.mock.calls).toEqual([[{ part: ACID, ...asks }]]);
    expect(chosen()).toHaveTextContent(name);
    expect(within(card(name)).getByRole('slider', { name: knob })).toHaveAttribute(
      'aria-valuetext',
      String(Math.round(asks.value * 100)),
    );
  });

  it('are turned by the knobs under the screen, for the card that is chosen', async () => {
    const { deck, names, session, press, turnUnder } = await openAll();
    await press('Filter');
    expect(names()).toEqual([...NAMES.filter, 'This sound']);
    await turnUnder(0, -10);
    expect(deck.play).toHaveBeenLastCalledWith({
      kind: 'shape',
      part: ACID,
      dial: 'cutoff',
      value: 0.7,
    });
    await press('Movement');
    await turnUnder(1, 5);
    expect(session.dials[1]?.text).toBe('15');
    // There is no third knob on this card.
    await press('Filter');
    deck.play.mockClear();
    session.turnTo(2, 0.5);
    expect(deck.play).not.toHaveBeenCalled();
  });

  it('are chosen by a finger that only touches a knob', async () => {
    await openAll();
    await fireEvent.focusIn(screen.getByRole('slider', { name: 'Attack' }));
    expect(chosen()).toHaveTextContent('Envelope');
  });

  it('say on the page that the sound was changed', async () => {
    const { turnUnder } = await openAll();
    const where = () => screen.getByRole('heading', { level: 2 }).textContent.trim();
    expect(where()).toBe('Piano');
    await turnUnder(1, 5);
    expect(where()).toBe('Piano › changed');
  });

  it('are those of another pad as soon as that is hit, on the same card', async () => {
    const { session, press } = await openAll();
    await press('Envelope');
    session.hitPad('test', KICK);
    await waitFor(() => {
      expect(shown()[0]).toEqual(['Kick', ['Punch', 'Brightness', 'Length']]);
    });
    expect(chosen()).toHaveTextContent('Envelope');
  });

  it('are those of the next sound when that is picked meanwhile', async () => {
    const { session, press, turnUnder } = await openAll();
    await turnUnder(1, 5);
    await session.commands.nextSound();
    const next = session.nameFor(ACID) ?? '';
    expect(next).not.toBe('Acid bass');
    expect(await screen.findByRole('region', { name: next })).toBeVisible();
    // Undo would give the new sound a knob of the old one.
    expect(session.canUndo).toBe(false);
    await press(/^Another sound/);
    expect(await screen.findByRole('button', { name: 'Back to Acid bass' })).toBeVisible();
  });

  it('are fewer for a sound with only one knob of its own', async () => {
    const { deck, names, session } = await openAll(CLAVES_PAD);
    expect(shown()[0]).toEqual(['Claves', ['Length']]);
    expect(names()).toEqual(['Length', 'This sound']);
    session.turnTo(3, 0.9);
    expect(deck.play).not.toHaveBeenCalled();
  });

  it('are there for a sample too', async () => {
    const { deck, turnOn } = await openAll(SAMPLE_PAD);
    expect(shown()[0]).toEqual(['Sample', ['Start', 'End', 'Comes back to', 'Fades out']]);
    await turnOn('Sample', 'Start');
    expect(deck.play).toHaveBeenLastCalledWith({
      kind: 'knob',
      part: SAMPLE_PAD,
      knob: 0,
      value: 0.05,
    });
  });
});

describe('Undo on the page with all settings', () => {
  it('takes back one knob after another, however far each was turned', async () => {
    const { session, now, press, turnUnder, turnOn } = await openAll();
    const before = now();
    await turnUnder(1, 5);
    await turnUnder(1, 5);
    await turnOn('Movement', 'How much');
    await press('Filter');
    await session.commands.undo();
    expect(now()).toMatchObject({ movement: { amount: 0 } });
    await waitFor(() => {
      expect(chosen()).toHaveTextContent('Movement');
    });
    expect(screen.getByRole('status')).toHaveTextContent('Undone');
    await session.commands.undo();
    expect(now()).toEqual(before);
    expect([session.isChanged, session.canUndo]).toEqual([false, false]);
  });

  it('goes to the pad whose knob it was', async () => {
    const { session, turnUnder } = await openAll();
    await turnUnder(1, 5);
    session.hitPad('test', KICK);
    await session.commands.undo();
    expect(session.selected).toBe(ACID);
    expect(session.parts[ACID]).toEqual(PARTS[ACID]);
  });

  it('goes on with the song after that', async () => {
    const { deck, session, turnUnder } = await openAll();
    deck.addLayer();
    await turnUnder(1, 5);
    await session.commands.undo();
    expect(session.tape.song.layers).toHaveLength(1);
    await session.commands.undo();
    expect(session.tape.song.layers).toHaveLength(0);
  });

  it('leaves it to the deck while it records, because a turn is a part of the song then', async () => {
    const { deck, session, turnUnder } = await openAll();
    await turnUnder(1, 5);
    void session.commands.record();
    await waitFor(() => {
      expect(session.tape.recording).toBe(true);
    });
    await turnUnder(1, 5);
    deck.play.mockClear();
    await session.commands.undo();
    expect(deck.undo).toHaveBeenCalledOnce();
    expect(deck.play).not.toHaveBeenCalled();
  });
});

describe('from the page with all settings', () => {
  it('is a way to the effects of the sound and back', async () => {
    const { session, press } = await openAll(KICK);
    await press('Its effects');
    expect(session.side).toBe('effects');
    expect(session.chaining.what).toEqual({ kind: 'part', part: KICK });
    await press('All settings');
    expect(card('Kick')).toBeVisible();
  });

  it('is a way back to the sounds, and the sound from before can still come back', async () => {
    const { session, press, turnUnder } = await openAll();
    await press('All settings');
    expect(session.side).toBe('sounds');
    await press('Slap bass');
    await press('All settings');
    await turnUnder(0, 3);
    await press(/^Another sound/);
    await press('Back to Acid bass');
    expect(session.parts[ACID]).toEqual(PARTS[ACID]);
  });

  it('can keep the sound under a name', async () => {
    const { deck, press, turnUnder } = await openAll();
    await turnUnder(1, 5);
    await press('Keep this sound');
    expect(screen.queryByRole('region', { name: 'Filter' })).not.toBeInTheDocument();
    await press('Keep it');
    expect(deck.keepSound).toHaveBeenCalledWith(ACID, 'Acid bass');
    expect(await screen.findByText(/^Kept as Acid bass/)).toBeVisible();
    expect(card('Filter')).toBeVisible();
  });
});
