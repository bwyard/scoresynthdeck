import { fireEvent, screen, waitFor, within } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import { createMixing, NO_MIX } from './mixing';
import { EMPTY } from './song';
import { button, open } from './test/app';
import { openKnobs } from './test/open-knobs';
import type { Change } from './types/Change';

const slide = (name: string, value: number) =>
  fireEvent.input(screen.getByRole('slider', { name }), { target: { value: String(value) } });

describe('the sliders of the drawn deck', () => {
  const openRealDeck = async () => {
    const opened = await open();
    await opened.user.click(button('See the real deck'));
    return opened;
  };

  it('begin where nothing sounds different', async () => {
    await openRealDeck();
    expect(screen.getByRole('slider', { name: 'Fade' })).toHaveValue('50');
    expect(screen.getByRole('slider', { name: 'Group 1' })).toHaveValue('100');
    expect(screen.getByRole('slider', { name: 'Group 2' })).toHaveValue('100');
  });

  it.each([
    { name: 'Fade', dial: 'fade' },
    { name: 'Group 1', dial: 'one' },
    { name: 'Group 2', dial: 'two' },
  ])('$name does what it says, and stays there', async ({ name, dial }) => {
    const { deck } = await openRealDeck();
    await slide(name, 20);
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'mix', dial, value: 0.2 });
    await waitFor(() => {
      expect(screen.getByRole('slider', { name })).toHaveAttribute('aria-valuetext', '20');
    });
    expect(screen.getByRole('slider', { name })).toHaveValue('20');
  });
});

describe('the page Groups', () => {
  const openGroups = async () => {
    const opened = await openKnobs(true);
    opened.deck.addLayer();
    await opened.user.click(await screen.findByRole('button', { name: 'Groups' }));
    return opened;
  };
  const choice = (row: string, name: string) =>
    within(screen.getByRole('group', { name: row })).getByRole('button', { name });

  it.each([
    { row: 'Pads and beat', source: { kind: 'beat' }, now: 'Group 1', next: 'Group 2', to: 'two' },
    { row: 'Piano keys', source: { kind: 'keys' }, now: 'Group 2', next: 'Group 1', to: 'one' },
    { row: 'Theremin', source: { kind: 'theremin' }, now: 'Group 2', next: 'Group 1', to: 'one' },
    {
      row: 'Layer 1: Organ',
      source: { kind: 'layer', layer: 0 },
      now: 'Group 2',
      next: 'Group 1',
      to: 'one',
    },
  ])('puts $row in the other group', async ({ row, source, now, next, to }) => {
    const { deck, user } = await openGroups();
    expect(choice(row, now)).toHaveAttribute('aria-pressed', 'true');
    await user.click(choice(row, next));
    const output = { group: to, speakers: 'both' };
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'output', source, output });
    expect(choice(row, next)).toHaveAttribute('aria-pressed', 'true');
    expect(choice(row, now)).toHaveAttribute('aria-pressed', 'false');
  });

  it('lets a layer come from one side, and keeps its group', async () => {
    const { deck, user } = await openGroups();
    await user.click(button('Speakers'));
    expect(choice('Layer 1: Organ', 'Both')).toHaveAttribute('aria-pressed', 'true');
    await user.click(choice('Layer 1: Organ', 'Left'));
    expect(deck.edit).toHaveBeenLastCalledWith({
      kind: 'output',
      source: { kind: 'layer', layer: 0 },
      output: { group: 'two', speakers: 'left' },
    });
    expect(choice('Layer 1: Organ', 'Left')).toHaveAttribute('aria-pressed', 'true');
    expect(choice('Piano keys', 'Both')).toHaveAttribute('aria-pressed', 'true');
  });

  it('has a new layer that was made on Notes, where the piano keys go', async () => {
    const { user, deck } = await openGroups();
    await user.click(choice('Piano keys', 'Group 1'));
    await user.click(button('Build'));
    await user.click(button('Notes'));
    await user.click(button('New layer'));
    await user.click(button('Main'));
    await user.click(button('Groups'));
    expect(choice('Layer 2: Empty', 'Group 1')).toHaveAttribute('aria-pressed', 'true');
    await user.click(choice('Layer 2: Empty', 'Group 2'));
    expect(deck.edit).toHaveBeenLastCalledWith({
      kind: 'output',
      source: { kind: 'layer', layer: 1 },
      output: { group: 'two', speakers: 'both' },
    });
    expect(choice('Layer 1: Organ', 'Group 2')).toHaveAttribute('aria-pressed', 'true');
  });

  it('gives the sliders to the first three knobs', async () => {
    const { session, deck, turn, names } = await openGroups();
    expect(names()).toEqual(['Fade', 'Group 1', 'Group 2', 'This sound']);
    turn(1, -10);
    await waitFor(() => {
      expect(session.dials[1]?.text).toBe('70');
    });
    turn(3, 1);
    turn(4, 1);
    expect(deck.edit).toHaveBeenCalledTimes(1);
    expect(deck.play).toHaveBeenLastCalledWith({ kind: 'volume', part: 0, value: 0.53 });
  });

  it('is left with the buttons at the top', async () => {
    const { session, user } = await openGroups();
    await user.click(button('Main'));
    expect(session.side).toBe('pads');
  });
});

describe('the fade', () => {
  const fadeAt = (fade: number) => {
    const levels = { ...NO_MIX.levels, fade };
    const song = { ...EMPTY, mix: { ...NO_MIX, levels } };
    const edit = vi.fn<(change: Change) => void>();
    return { mixing: createMixing({ song: () => song, edit }), edit };
  };

  it.each([
    [0, 'Only group 1'],
    [0.25, '25'],
    [0.5, 'Both'],
    [1, 'Only group 2'],
  ])('at %d says %s', (fade, text) => {
    expect(fadeAt(fade).mixing.dials[0]?.text).toBe(text);
  });

  it.each([
    { from: 0.48, by: 1, to: 0.5 },
    { from: 0.5, by: 1, to: 0.53 },
    { from: 0.99, by: 1, to: 1 },
    { from: 0.01, by: -1, to: 0 },
  ])('goes from $from to $to', ({ from, by, to }) => {
    const { mixing, edit } = fadeAt(from);
    mixing.turnBy(0, by);
    expect(edit.mock.calls).toEqual([[{ kind: 'mix', dial: 'fade', value: to }]]);
  });
});
