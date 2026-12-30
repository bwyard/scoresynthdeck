import { starter } from './test/fake-deck';
import { screen } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { STILL } from './movement';
import { PLAIN } from './shape';
import { openKnobs as open } from './test/open-knobs';

describe('shaping a sound', () => {
  it('works with the sliders of the computer', async () => {
    const { deck, session, shape, user } = await open(false);
    await user.click(shape);
    expect(screen.getByRole('slider', { name: 'Cutoff' })).toHaveValue('100');
    session.turnTo(2, 0.4);
    expect(deck.play).toHaveBeenLastCalledWith({
      kind: 'shape',
      part: 0,
      dial: 'cutoff',
      value: 0.4,
    });
  });

  it('leaves the knobs of the other pages alone', async () => {
    const { session, shape, user } = await open(true);
    await user.click(shape);
    await session.show('beat');
    expect(session.dials[0]?.name).toBe('Row');
    await session.show('sounds');
    expect(session.dials[0]?.name).toBe('Group');
  });

  it('says that the sound was changed', async () => {
    const { deck, session } = await open(true);
    const parts = session.parts.map((part) => ({ ...part, shape: { ...PLAIN, cutoff: 0.5 } }));
    deck.tell('parts', parts);
    expect(session.isChanged).toBe(true);
  });

  it('picks a ready-made sound with its own shape, and does not call that changed', async () => {
    const own = { ...PLAIN, cutoff: 0.6 };
    const presets = [{ ...starter('Dark tone', 3, 0.1, 'Soft'), shape: own }];
    const groups = [{ name: 'Leads', presets }];
    const part = {
      sound: 3,
      knobs: [0.5, 0.5, 0.5, 0.5],
      note: 60,
      volume: 0.5,
      shape: PLAIN,
      movement: STILL,
    };
    const parts = Array.from({ length: 17 }, () => part);
    const { deck, session, user } = await open(false, { groups, parts });
    await user.click(screen.getByRole('button', { name: 'Next sound' }));
    expect(deck.play).toHaveBeenCalledWith(
      expect.objectContaining({ kind: 'ready', sound: 3, shape: own }),
    );
    expect(session.isChanged).toBe(false);
    deck.tell(
      'parts',
      session.parts.map((part) => ({ ...part, shape: PLAIN })),
    );
    expect(session.isChanged).toBe(true);
  });
});
