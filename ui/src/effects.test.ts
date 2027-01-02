import { screen, waitFor } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { ECHO_TIMES, effectSliders, NO_EFFECTS } from './effects';
import { openKnobs as open } from './test/open-knobs';

describe('echo and reverb', () => {
  it('shows where a knob was turned to', async () => {
    const { session, effects, user, turn } = await open(true);
    await user.click(effects);
    turn(0, 10);
    await waitFor(() => {
      expect(session.dials[0]?.text).toBe('30');
    });
  });

  it('works with the sliders and the list of the computer', async () => {
    const { deck, effects, user } = await open(false);
    await user.click(effects);
    expect(screen.getByRole('slider', { name: 'Reverb' })).toHaveValue('0');
    await user.selectOptions(screen.getByRole('combobox', { name: 'Delay time' }), 'Quarter');
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'effect', dial: 'echoTime', value: 0.75 });
  });

  it('is there instead of the shape, and never both', async () => {
    const { session, shape, effects, user, names } = await open(true);
    await user.click(shape);
    await user.click(effects);
    expect(effects).toHaveAttribute('aria-pressed', 'true');
    expect(shape).toHaveAttribute('aria-pressed', 'false');
    await user.click(shape);
    expect(names()[0]).toBe('Attack');
    await session.show('sounds');
    expect(names()[0]).toBe('Group');
  });

  it('names every echo time, from the shortest to the longest', () => {
    const named = [0, 0.2, 0.4, NO_EFFECTS.echoTime, 0.7, 1].map(
      (echoTime) => effectSliders({ ...NO_EFFECTS, echoTime })[1]?.text,
    );
    expect(named).toEqual(ECHO_TIMES);
  });
});
