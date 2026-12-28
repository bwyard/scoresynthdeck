import { screen } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import { endingList, endingText } from './ending';
import { button } from './test/app';
import { openKnobs } from './test/open-knobs';
import type { Ending } from './types/Ending';

const rise = (beats: number): Ending => ({ kind: 'rise', beats });
const listFor = (bars: number, now: Ending | null = null) =>
  endingList({ bars, now, choose: () => undefined });

describe('how a place ends', () => {
  it.each([
    [{ kind: 'silence', beats: 1 }, 'Silence 1 beat'],
    [{ kind: 'silence', beats: 6 }, 'Silence 6 beats'],
    [rise(4), 'Rise 1 bar'],
    [{ kind: 'fade', beats: 32 }, 'Fade out 8 bars'],
  ] as const)('is said in words', (ending, text) => {
    expect(endingText(ending)).toBe(text);
  });

  it('can only be as long as the place is', () => {
    expect(listFor(1).choices).toEqual([
      'None',
      'Silence 1 beat',
      'Silence 2 beats',
      'Silence 1 bar',
      'Rise 1 bar',
      'Fade out 1 bar',
    ]);
    expect(listFor(8).choices).toHaveLength(11);
  });

  it('is still shown when its part got shorter, or when another version made it', () => {
    [rise(16), rise(3)].forEach((now) => {
      const { choices, at } = listFor(1, now);
      expect(choices[at]).toBe(endingText(now));
    });
  });

  it('is at what it has now, and lets go of it at the first choice', async () => {
    const chosen = vi.fn();
    const { at, choices, choose } = endingList({ bars: 4, now: rise(8), choose: chosen });
    expect(choices[at]).toBe('Rise 2 bars');
    await choose(0);
    expect(chosen).toHaveBeenLastCalledWith(null);
    await choose(choices.indexOf('Silence 1 bar'));
    expect(chosen).toHaveBeenLastCalledWith({ kind: 'silence', beats: 4 });
  });
});

const notes = () =>
  screen.getAllByRole('button', { name: /, place \d/ }).map((it) => it.getAttribute('aria-label'));

describe.each([true, false])('Ending on Build, with only the screen of the deck: %s', (device) => {
  it('is chosen with the fourth knob, and is for one place', async () => {
    const { session, turn, user } = await openKnobs(device);
    await user.click(button('Build'));
    await user.click(button('Copy this part and go on'));
    expect(session.dials.map(({ name, text }) => `${name} ${text}`)[3]).toBe('Ending None');
    turn(3, 1);
    await expect
      .poll(notes)
      .toEqual(['Part 1, place 1, once', 'Part 2, place 2, once, silence 1 beat']);
    turn(3, 100);
    await expect.poll(() => notes()[1]).toMatch(/once, fade out \d bars?$/);
    await user.click(button(/^Part 1, place 1/));
    expect(session.dials[3]?.text).toBe('None');
  });

  it('makes a song of one loop, until it is taken away', async () => {
    const { turn, user } = await openKnobs(device);
    await user.click(button('Build'));
    turn(3, 1);
    await expect.poll(() => screen.queryByRole('button', { name: 'Whole song' })).toBeVisible();
    turn(3, -5);
    await expect.poll(() => screen.queryByRole('button', { name: 'Whole song' })).toBeNull();
  });
});
