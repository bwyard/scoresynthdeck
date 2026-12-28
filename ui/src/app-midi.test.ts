import { screen, waitFor, within } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { handleName } from './midi.svelte';
import { button, open } from './test/app';
import type { Handle } from './types/Handle';

const KNOB: Handle = { device: 'Launchkey', kind: 'control', channel: 0, number: 21 };
const PEDAL: Handle = { ...KNOB, number: 66 };
const KEY: Handle = { device: 'Pads', kind: 'note', channel: 9, number: 36 };

const openPage = async () => {
  const all = await open();
  await all.user.click(button('Settings'));
  await all.user.click(button('MIDI knobs and pedals'));
  await screen.findByRole('group', { name: 'Volume' });
  return all;
};
const job = (name: string) => within(screen.getByRole('group', { name }));

describe('the knobs and pedals of a MIDI device', () => {
  it('have a name that says where they are', () => {
    expect(handleName(KNOB)).toBe('Launchkey, number 21');
    expect(handleName(KEY)).toBe('Pads, channel 10, key C2');
  });

  it('get a job by touching them', async () => {
    const { deck, user } = await openPage();
    expect(job('Volume').getByText('Nothing yet')).toBeVisible();
    await user.click(button('Learn: Volume'));
    expect(deck.learn).toHaveBeenLastCalledWith('volume');
    expect(await screen.findByText('Now move a knob or a slider for Volume')).toBeVisible();
    deck.touch(KNOB);
    expect(await job('Volume').findByText('Launchkey, number 21')).toBeVisible();
    expect(button('Learn: Volume')).toHaveAttribute('aria-pressed', 'false');
    await user.click(button('Learn: Play'));
    expect(await screen.findByText('Now press a button, a key or a pedal for Play')).toBeVisible();
    await user.click(button('Learn: Play'));
    expect(deck.learn).toHaveBeenLastCalledWith(null);
    deck.touch(KEY);
    expect(job('Play').getByText('Nothing yet')).toBeVisible();
    await user.click(button('Settings'));
    expect(await screen.findByText('1 with a job')).toBeVisible();
  });

  it('lose one job or all of them', async () => {
    const { deck, user } = await openPage();
    expect(button('Remove all')).toBeDisabled();
    await user.click(button('Learn: Volume'));
    deck.touch(KNOB);
    await user.click(button('Learn: Play'));
    deck.touch(KEY);
    await user.click(await screen.findByRole('button', { name: 'Remove: Launchkey, number 21' }));
    expect(deck.forget).toHaveBeenLastCalledWith(KNOB);
    expect(await job('Volume').findByText('Nothing yet')).toBeVisible();
    await user.click(button('Remove all'));
    expect(deck.forget).toHaveBeenLastCalledWith(null);
    expect(await job('Play').findByText('Nothing yet')).toBeVisible();
  });

  it('can be a pedal that is wired the other way round, but a key can not', async () => {
    const { deck, user } = await openPage();
    await user.click(button('Learn: Hold notes'));
    deck.touch(PEDAL);
    await user.click(button('Learn: Play'));
    deck.touch(KEY);
    const turnRound = await screen.findByRole('button', { name: /^Other way round/ });
    await user.click(turnRound);
    expect(deck.turnRound).toHaveBeenCalledWith(PEDAL);
    await waitFor(() => {
      expect(turnRound).toHaveAttribute('aria-pressed', 'true');
    });
  });

  it('are still in the list after they were pulled out', async () => {
    const { deck, user } = await openPage();
    await user.click(button('Learn: Volume'));
    deck.touch(KNOB);
    deck.unplug();
    expect(await screen.findByText('Launchkey, number 21 (not plugged in)')).toBeVisible();
  });

  it('bend the pitch as far as somebody says', async () => {
    const { deck, user } = await openPage();
    const howFar = job('Pitch bend').getByRole('combobox', { name: 'How far the pitch goes' });
    expect(howFar).toHaveDisplayValue('2 half steps up and down');
    await user.selectOptions(howFar, '12 half steps up and down');
    expect(deck.bend).toHaveBeenCalledExactlyOnceWith(12);
    await waitFor(() => {
      expect(howFar).toHaveDisplayValue('12 half steps up and down');
    });
  });

  it('learn nothing more after the page is left', async () => {
    const { deck, user } = await openPage();
    await user.click(button('Learn: Volume'));
    await user.click(button('Main'));
    expect(deck.learn).toHaveBeenLastCalledWith(null);
  });
});

describe('what a MIDI device does', () => {
  it('is seen on the slider for the volume', async () => {
    const { deck } = await open();
    deck.tell('volume', 0.25);
    await waitFor(() => {
      expect(screen.getByRole('slider', { name: 'Volume' })).toHaveValue('25');
    });
    expect(deck.volume).not.toHaveBeenCalled();
  });

  it('presses what is on the screen', async () => {
    const { deck } = await open();
    deck.tell('control', { kind: 'do', command: 'undo' });
    expect(deck.undo).toHaveBeenCalledTimes(1);
    deck.tell('control', { kind: 'do', command: 'play' });
    await waitFor(() => {
      expect(deck.run).toHaveBeenCalled();
    });
    deck.tell('control', { kind: 'do', command: 'makeCoffee' });
  });

  it('opens the next part, and the first one after the last', async () => {
    const { deck, user } = await open();
    await user.click(button('Build'));
    await user.click(button('Copy this part and go on'));
    const nextPart = async (section: number) => {
      deck.tell('control', { kind: 'do', command: 'nextPart' });
      await waitFor(() => {
        const how = { kind: 'open', section };
        expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'arrange', how });
      });
    };
    await nextPart(0);
    await nextPart(1);
  });

  it('is for the sound that is chosen', async () => {
    const { deck } = await open();
    expect(deck.knobsTurn).toHaveBeenLastCalledWith(0);
    deck.tell('live', { kind: 'noteOn', part: 4, note: 36, velocity: 1 });
    await waitFor(() => {
      expect(deck.knobsTurn).toHaveBeenLastCalledWith(4);
    });
  });
});
