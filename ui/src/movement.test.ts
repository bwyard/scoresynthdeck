import { screen } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { KINDS, movementSliders, SPEEDS, STILL, targetsOf } from './movement';
import { PLAIN } from './shape';
import { openKnobs } from './test/open-knobs';
import type { Dial } from './types/Dial';
import type { Sound } from './types/Sound';

const open = async (device: boolean) => {
  const opened = await openKnobs(device);
  await opened.user.click(opened.shape);
  await opened.user.click(opened.shape);
  return opened;
};
const PART = { sound: 0, knobs: [], note: 60, volume: 0.5, shape: PLAIN, movement: STILL };

describe('a sound that moves by itself', () => {
  it('is behind the button of the shape, which says so', async () => {
    const { shape, user, names } = await open(true);
    expect(shape).toHaveTextContent('Move');
    expect(shape).toHaveAttribute('aria-pressed', 'true');
    expect(names()).toEqual(['Moves', 'How much', 'How fast', 'How', 'This sound']);
    await user.click(shape);
    expect(shape).toHaveTextContent('Shape');
    expect(shape).toHaveAttribute('aria-pressed', 'false');
    expect(names()[0]).toBe('Says');
  });

  it('leaves the knobs of the other pages alone', async () => {
    const { session, names } = await open(true);
    await session.show('beat');
    expect(names()[0]).toBe('Row');
  });

  it('works with the slider and the lists of the computer', async () => {
    const { deck, user } = await open(false);
    expect(screen.getByRole('slider', { name: 'How much' })).toHaveValue('0');
    await user.selectOptions(screen.getByRole('combobox', { name: 'How fast' }), 'Quarter');
    expect(deck.play).toHaveBeenLastCalledWith({
      kind: 'movement',
      part: 0,
      dial: 'speed',
      value: 8.5 / 11,
    });
  });

  it('goes away for the effects, and begins with the shape again', async () => {
    const { effects, shape, user, names } = await open(true);
    await user.click(effects);
    expect(shape).toHaveTextContent('Shape');
    await user.click(shape);
    expect(names()[0]).toBe('Attack');
  });

  it('says that the sound was changed', async () => {
    const { deck, session } = await open(true);
    expect(session.isChanged).toBe(false);
    const movement = { ...STILL, amount: 0.5 };
    deck.tell(
      'parts',
      session.parts.map((part) => ({ ...part, movement })),
    );
    expect(session.isChanged).toBe(true);
  });

  it('moves the dials of a sound that are not a list', async () => {
    const { session } = await open(true);
    expect(session.dials[0]?.text).toBe('Pitch');
    const list: Dial = {
      name: 'Preset',
      ends: ['', ''],
      choices: [{ name: 'One', from: 0, words: [] }],
    };
    const dial = (name: string): Dial => ({ name, ends: ['', ''], choices: [] });
    const dials = [list, dial('Bright'), dial('Long'), dial('Fades out')];
    const sound: Sound = { name: 'FM', about: '', dials, switchId: null };
    expect(targetsOf(sound)).toEqual(['Pitch', 'Filter', 'Loudness', 'Bright', 'Long']);
    const at = (what: number) =>
      movementSliders({ ...PART, movement: { ...STILL, what } }, sound)[0]?.text;
    expect([0, 0.3, 0.5, 0.7, 1].map(at)).toEqual(targetsOf(sound));
  });

  it('leaves the names out of the row on the deck that say nothing more', async () => {
    await open(true);
    const row = [...document.querySelectorAll('.knobs span')].map((each) =>
      each.textContent.trim(),
    );
    expect(row).toEqual(['Pitch', 'How much 0', 'How fast Fast', 'Smooth', 'This sound 50']);
  });

  it('begins as a smooth and fast wobble that is off', () => {
    const [, amount, speed, kind] = movementSliders(PART, undefined);
    expect([amount?.value, speed?.text, kind?.text]).toEqual([0, SPEEDS[3], KINDS[0]]);
  });
});
