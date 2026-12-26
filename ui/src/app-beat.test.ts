import { screen, waitFor, within } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { button, open } from './test/app';

describe('the beat on the deck', () => {
  it('puts the sound of the pad that was hit on the steps that are touched', async () => {
    const { deck, user } = await open({ device: true });
    await user.click(button('Beat'));
    deck.tell('live', { kind: 'noteOn', part: 3, note: 35, velocity: 1 });
    expect(await screen.findByText('Kick B1', { selector: 'strong' })).toBeVisible();
    await user.click(button('Step 5'));
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'step', part: 3, step: 4, note: 35 });
    expect(button('Step 5')).toHaveAttribute('aria-pressed', 'true');
    await user.click(button('Step 5'));
    expect(button('Step 5')).toHaveAttribute('aria-pressed', 'false');
  });

  it('shows with dots and names what else plays, and lights the name of what is heard', async () => {
    const { deck, user } = await open({ device: true });
    await user.click(button('Beat'));
    expect(screen.getByText('No other sound has a beat yet')).toBeVisible();
    await user.click(button('Step 5'));
    deck.tell('live', { kind: 'noteOn', part: 2, note: 34, velocity: 1 });
    const other = await screen.findByText('Kick A1', { selector: 'span' });
    expect(button('Step 5')).toHaveAttribute('aria-pressed', 'false');
    expect(button('Step 5').querySelectorAll('i')).toHaveLength(1);
    expect(button('Step 6').querySelectorAll('i')).toHaveLength(0);
    expect(other).not.toHaveClass('playing');
    deck.tell('loop', [1, 33]);
    await waitFor(() => {
      expect(other).toHaveClass('playing');
    });
  });
});

describe('the beat on the computer', () => {
  it('has a row for every pad, and a step belongs to the sound of its row', async () => {
    const { deck, user } = await open();
    await user.click(button('Beat'));
    await user.click(button('Step 5 of pad 3'));
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'step', part: 3, step: 4, note: 35 });
    expect(button('Step 5 of pad 3')).toHaveAttribute('aria-pressed', 'true');
    expect(button('Step 5 of pad 1')).toHaveAttribute('aria-pressed', 'false');
    expect(button('Sounds')).toHaveTextContent('for pad 3');
    await user.click(button('Step 5 of pad 3'));
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'step', part: 3, step: 4, note: null });
  });

  it('leaves the pads as they are: they play, and pick their row', async () => {
    const { deck, user } = await open();
    await user.click(button('Beat'));
    await user.click(button('Pad 5, Kick C#2'));
    expect(deck.play).toHaveBeenCalledWith(expect.objectContaining({ kind: 'noteOn', part: 5 }));
    expect(deck.edit).not.toHaveBeenCalled();
    expect(screen.getByRole('region', { name: 'Beat of pad 5' })).toHaveClass('chosen');
    await user.click(button(/^Hear pad 6,/));
    expect(deck.play).toHaveBeenCalledWith(expect.objectContaining({ kind: 'noteOn', part: 6 }));
    expect(screen.getByRole('region', { name: 'Beat of pad 6' })).toHaveClass('chosen');
  });

  it('begins with a pad, and picks another with the first knob', async () => {
    const { deck, user } = await open();
    await user.click(button('Beat'));
    const pads = screen.getByRole('combobox', { name: 'Pad' });
    expect(pads).toHaveDisplayValue('1 Kick A1');
    expect(within(pads).queryByRole('option', { name: 'Piano' })).not.toBeInTheDocument();
    deck.tell('control', { kind: 'turn', knob: 0, by: 2 });
    await waitFor(() => {
      expect(pads).toHaveDisplayValue('3 Kick B1');
    });
    expect(deck.play).toHaveBeenCalledWith(expect.objectContaining({ kind: 'noteOn', part: 3 }));
    await user.keyboard('a');
    expect(pads).toHaveDisplayValue('3 Kick B1');
  });

  it('can still take away steps of the piano from an older song', async () => {
    const { deck, user } = await open();
    const { song } = await deck.everything();
    const steps = song.steps.with(0, song.steps[0]?.with(0, 52) ?? []);
    deck.tell('song', { ...song, steps });
    await user.click(button('Beat'));
    expect(button('Step 1 of piano')).toHaveTextContent('E3');
    await user.click(button('Step 1 of piano'));
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'step', part: 0, step: 0, note: null });
  });
});
