import { screen, waitFor, within } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { button, open } from './test/app';

describe('making a beat', () => {
  it.each([
    { device: true, text: /it. Knob 1 picks another/ },
    { device: false, text: /it. Knob 1 or the list Pad picks another/ },
  ])('says how to pick another pad, with device $device', async ({ device, text }) => {
    const { user } = await open({ device });
    await user.click(button('Beat'));
    expect(screen.getByText(text)).toBeVisible();
  });

  it('puts the chosen pad on the steps that are tapped, and takes it off again', async () => {
    const { deck, user } = await open();
    await user.keyboard('1');
    await user.click(button('Beat'));
    await user.click(button('Step 5'));
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'step', part: 1, step: 4, note: 33 });
    expect(button('Step 5')).toHaveAttribute('aria-pressed', 'true');
    await user.click(button('Step 5'));
    expect(button('Step 5')).toHaveAttribute('aria-pressed', 'false');
  });

  it('makes every pad a step, without a sound, until the page is left', async () => {
    const { deck, user } = await open();
    await user.keyboard('3');
    await user.click(button('Beat'));
    expect(deck.padsMakeBeat).toHaveBeenLastCalledWith(true);
    deck.play.mockClear();
    await user.click(button(/^Pad 5,/));
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'step', part: 3, step: 4, note: 35 });
    expect(button(/^Pad 5,/)).toHaveAttribute('aria-pressed', 'true');
    deck.tell('control', { kind: 'pad', pad: 16 });
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'step', part: 3, step: 15, note: 35 });
    expect(deck.play).not.toHaveBeenCalled();
    await user.keyboard('{Escape}');
    expect(deck.padsMakeBeat).toHaveBeenLastCalledWith(false);
    await user.click(button(/^Pad 5,/));
    expect(deck.play).toHaveBeenCalledWith(expect.objectContaining({ kind: 'noteOn', part: 5 }));
  });

  it('begins with a pad, and picks another with the first knob', async () => {
    const { deck, user } = await open();
    await user.click(button('Beat'));
    const pads = screen.getByRole('combobox', { name: 'Pad' });
    expect(pads).toHaveDisplayValue('1 Kick');
    expect(within(pads).queryByRole('option', { name: 'Piano' })).not.toBeInTheDocument();
    deck.tell('control', { kind: 'turn', knob: 0, by: 2 });
    await waitFor(() => {
      expect(pads).toHaveDisplayValue('3 Kick');
    });
    expect(deck.play).toHaveBeenCalledWith(expect.objectContaining({ kind: 'noteOn', part: 3 }));
    await user.keyboard('a');
    expect(pads).toHaveDisplayValue('3 Kick');
  });

  it('can still take away steps of the piano from an older song', async () => {
    const { deck, user } = await open();
    const { song } = await deck.everything();
    const steps = song.steps.with(0, song.steps[0]?.with(0, 52) ?? []);
    deck.tell('song', { ...song, steps });
    await user.click(button('Beat'));
    await user.selectOptions(screen.getByRole('combobox', { name: 'Pad' }), 'Piano');
    expect(button('Step 1')).toHaveTextContent('E3');
    await user.click(button('Step 1'));
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'step', part: 0, step: 0, note: null });
  });
});
