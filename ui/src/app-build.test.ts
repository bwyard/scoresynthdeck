import { screen, within } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { button, open } from './test/app';

const places = () =>
  screen
    .getAllByRole('button', { name: /, place \d/ })
    .map((place) => place.getAttribute('aria-label'));

const openBuild = async () => {
  const all = await open();
  await all.user.click(button('Build'));
  return all;
};
const withTwoParts = async () => {
  const all = await openBuild();
  await all.user.click(button('Copy this part and go on'));
  return all;
};

describe('the parts of a song', () => {
  it('begins with one loop and one thing to do', async () => {
    const { user } = await openBuild();
    expect(places()).toEqual(['Part 1, place 1, once']);
    expect(screen.queryByRole('button', { name: 'Whole song' })).toBeNull();
    await user.click(button('Copy this part and go on'));
    expect(places()).toEqual(['Part 1, place 1, once', 'Part 2, place 2, once']);
    expect(button(/^Part 2, place 2/)).toHaveAttribute('aria-pressed', 'true');
  });

  it('names, repeats, moves and takes out the chosen part', async () => {
    const { user } = await withTwoParts();
    await user.selectOptions(screen.getByLabelText('Name of this part'), 'Chorus');
    await user.click(button('More often'));
    await user.click(button('Play it again later'));
    await user.click(button(/^Chorus, place 2/));
    await user.click(button('◀ Earlier'));
    expect(places()).toEqual([
      'Chorus, place 1, 2 times',
      'Part 1, place 2, once',
      'Chorus, place 3, once',
    ]);
    expect(button('◀ Earlier')).toBeDisabled();
    await user.click(button('Take it out'));
    expect(places()).toEqual(['Part 1, place 1, once', 'Chorus, place 2, once']);
  });

  it('plays the whole song, shows where it is, and stops by itself', async () => {
    const { deck, user } = await withTwoParts();
    await user.click(button('Whole song'));
    await user.click(button(/^Play/));
    expect(deck.run).toHaveBeenLastCalledWith(false, true);
    expect(button(/^Stop/)).toHaveAttribute('title', 'Plays the whole song once');
    deck.tell('place', 0);
    deck.tell('step', 17);
    await user.click(button('Main'));
    expect(await screen.findByText(/Part 1 Bar 2 of 2/)).toBeVisible();
    deck.tell('end', null);
    expect(await screen.findByText('Stopped')).toBeVisible();
  });

  it('does not show the step of a part that is not open', async () => {
    const { deck, user } = await withTwoParts();
    await user.click(button('Whole song'));
    await user.click(button(/^Play/));
    await user.click(button('Beat'));
    const now = () => document.querySelectorAll('.now').length;
    deck.tell('place', 1);
    deck.tell('step', 0);
    await expect.poll(now).toBeGreaterThan(0);
    deck.tell('place', 0);
    await expect.poll(now).toBe(0);
  });

  it('records into the part that is open, also when the whole song was playing', async () => {
    const { deck, user } = await withTwoParts();
    await user.click(button('Whole song'));
    await user.click(button(/^Play/));
    await user.click(button(/^Record/));
    expect(deck.run).toHaveBeenLastCalledWith(true, false);
    expect(button('This part')).toHaveAttribute('aria-pressed', 'true');
    await user.click(button(/^Part 1, place 1/));
    expect(screen.getAllByRole('status')[0]).toHaveTextContent('Finish the recording first');
    expect(button(/^Part 2, place 2/)).toHaveAttribute('aria-pressed', 'true');
  });

  it('can be done with the knobs', async () => {
    const { deck } = await withTwoParts();
    deck.tell('control', { kind: 'turn', knob: 2, by: 3 });
    await expect.poll(places).toEqual(['Part 1, place 1, once', 'Part 2, place 2, 4 times']);
    deck.tell('control', { kind: 'turn', knob: 1, by: -1 });
    await expect.poll(places).toEqual(['Part 2, place 1, 4 times', 'Part 1, place 2, once']);
    deck.tell('control', { kind: 'turn', knob: 0, by: 1 });
    const page = within(screen.getByLabelText('Screen'));
    const chosen = () => page.getByRole('button', { name: /^Part 1, place 2/ });
    await expect.poll(() => chosen().getAttribute('aria-pressed')).toBe('true');
  });
});
