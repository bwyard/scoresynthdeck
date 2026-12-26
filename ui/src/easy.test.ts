import { render, screen, waitFor, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { describe, expect, it } from 'vitest';
import App from './App.svelte';
import { easyText, NO_HELP } from './easy';
import { createSession } from './session.svelte';
import { createFakeDeck } from './test/fake-deck';
import type { Easy } from './types/Easy';

const open = async (device = true) => {
  const deck = createFakeDeck({ device });
  const session = createSession(deck, { getItem: () => null, setItem: () => undefined });
  render(App, { session });
  await waitFor(() => {
    expect(session.device).toBe(device);
    expect(session.parts).not.toHaveLength(0);
  });
  const user = userEvent.setup();
  const page = within(screen.getByRole('region', { name: 'Screen' }));
  const press = (name: string) => user.click(page.getByRole('button', { name }));
  const turn = (knob: number, by: number) => {
    deck.tell('control', { kind: 'turn', knob, by });
  };
  const edited = (easy: Partial<Easy>) => {
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'easy', easy: { ...NO_HELP, ...easy } });
  };
  return { deck, session, user, page, press, turn, edited };
};

describe('easier playing', () => {
  it('is opened in the settings, and the knobs choose there', async () => {
    const { session, press, turn, edited } = await open();
    await press('Settings');
    await press('Open easier playing');
    expect(session.dials.map(({ name, text }) => [name, text])).toEqual([
      ['Scale', 'Every note'],
      ['Home', 'C'],
      ['Chord', 'Off'],
      ['Arpeggio', 'Off'],
      ['Volume', '50'],
    ]);
    turn(0, 1);
    edited({ scale: 'majorPentatonic' });
    await waitFor(() => {
      expect(session.dials[0]?.text).toBe('Easy happy');
    });
    turn(1, 40);
    edited({ scale: 'majorPentatonic', home: 11 });
  });

  it('does nothing at the end of a list', async () => {
    const { deck, session, press, turn } = await open();
    await press('Settings');
    await press('Open easier playing');
    turn(0, -1);
    turn(3, -2);
    expect(deck.edit).not.toHaveBeenCalled();
    session.turnTo(4, 1);
    expect(deck.play).toHaveBeenLastCalledWith({ kind: 'volume', part: 0, value: 1 });
  });

  it('is chosen by touch too, and Main says what is on until it is turned off', async () => {
    const { user, page, press, edited } = await open();
    expect(page.queryByText(/^Keys:/)).toBeNull();
    await press('Settings');
    await press('Open easier playing');
    await user.selectOptions(page.getByRole('combobox', { name: 'Chord' }), 'Rich');
    await user.selectOptions(page.getByRole('combobox', { name: 'Strum' }), 'Slow');
    await user.selectOptions(page.getByRole('combobox', { name: 'Arpeggio speed' }), '4 a beat');
    edited({ chord: 'rich', strum: 'slow', pace: 'four' });
    await press('Main');
    expect(page.getByText('Keys: rich chords, strummed')).toBeVisible();
    await press('Settings');
    await press('Open easier playing');
    await press('Turn all off');
    edited({});
    await press('Main');
    expect(page.queryByText(/^Keys:/)).toBeNull();
  });

  it('keeps to the pressed key, whatever that plays', async () => {
    const { deck, session } = await open();
    deck.tell('live', { kind: 'noteOn', part: 3, note: 35, velocity: 1 });
    expect(session.selected).toBe(3);
    // An arpeggio that goes on does not take the screen away from the pad.
    deck.tell('live', { kind: 'noteOn', part: 0, note: 67, velocity: 1 });
    expect(session.selected).toBe(3);
    expect(session.lights.isLit(0, 67)).toBe(true);
    deck.tell('key', 60);
    expect(session.selected).toBe(0);
  });

  it('says in a few words what is on', () => {
    const text = (easy: Partial<Easy>) => easyText({ ...NO_HELP, ...easy });
    expect(text({ strum: 'slow', pace: 'four', home: 3 })).toBe('');
    expect(text({ scale: 'ryukyu', home: 6 })).toBe('Island happy in F#');
    expect(text({ scale: 'minor', chord: 'wide', strum: 'slow', arpeggio: 'up' })).toBe(
      'Sad in C, wide chords, one by one',
    );
  });
});
