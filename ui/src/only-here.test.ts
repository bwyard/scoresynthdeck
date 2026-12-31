import { screen, within } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { aboutWhere, whereText } from './arranging';
import { EMPTY } from './song';
import { ALL_ON_SCREEN, button, createStore, open, inMore } from './test/app';
import type { Song } from './types/Song';

/** A part in the order, and the parts that others follow. */
const songWith = (played: readonly number[], of: readonly (number | null)[], at = 0): Song => ({
  ...EMPTY,
  sections: of.map((usual) => ({
    name: null,
    title: usual === null ? 'New part' : 'New part, only here',
    of: usual,
    bars: 2,
  })),
  order: played.map((section, id) => ({ id, section, times: 1 })),
  open: at,
});

describe('what a change is for, in words', () => {
  it.each([
    { name: 'one loop', song: EMPTY, text: 'New part' },
    { name: 'a part that is played once', song: songWith([0, 1], [null, null]), text: 'New part' },
    {
      name: 'a part that is played more often',
      song: songWith([0, 1, 0], [null, null]),
      text: 'New part, everywhere',
    },
    {
      name: 'a place that is different',
      song: songWith([0, 1, 2], [null, null, 0], 2),
      text: 'New part, only here',
    },
    {
      name: 'the usual part of it',
      song: songWith([0, 1, 2], [null, null, 0]),
      text: 'New part, everywhere',
    },
  ])('names $name', ({ song, text }) => {
    expect(whereText(song)).toBe(text);
  });

  it('says in which places it is heard, and which stay different', () => {
    expect(aboutWhere(songWith([0, 1, 0], [null, null]), 0)).toBe('Heard in all 2 places');
    const song = songWith([0, 2, 3, 0], [null, null, 0, 0]);
    expect(aboutWhere(song, 0)).toBe(
      'Heard in all 4 places. What is different in place 2, 3 stays',
    );
    expect(aboutWhere({ ...song, open: 3 }, 2)).toBe('Heard in place 3 and nowhere else');
  });
});

const what = () => screen.getByRole('group', { name: 'What a change is for' });
const chosen = () =>
  within(what())
    .getAllByRole('button', { pressed: true })
    .map((one) => one.textContent.trim());

/** One part that is played twice, with its second place chosen. */
const openTwice = async () => {
  const all = await open({}, createStore(), ALL_ON_SCREEN);
  await all.user.click(button('Build'));
  await all.user.click(button('Copy'));
  await all.user.click(button(/^New part, place 1/));
  await inMore(all.user, 'Play it again later');
  return all;
};

describe('a change for only one place', () => {
  it('is no question while every part is played once', async () => {
    const { user } = await open({}, createStore(), ALL_ON_SCREEN);
    await user.click(button('Build'));
    const isAsked = () => screen.queryByRole('group', { name: 'What a change is for' }) !== null;
    await user.click(button('More'));
    expect(isAsked()).toBe(false);
    await user.click(button('Close'));
    await user.click(button('Copy'));
    await user.click(button('More'));
    expect(isAsked()).toBe(false);
    await user.click(button('Play it again later'));
    expect(isAsked()).toBe(true);
  });

  it('is for everywhere until somebody chooses only here', async () => {
    const { deck, user } = await openTwice();
    await user.click(button('More'));
    expect(chosen()).toEqual(['Everywhere']);
    await user.click(button('Only here'));
    expect(deck.edit).toHaveBeenLastCalledWith({
      kind: 'arrange',
      how: { kind: 'here', place: 2 },
    });
    expect(chosen()).toEqual(['Only here']);
    expect(button(/^New part, only here, place 3/)).toHaveAttribute('aria-pressed', 'true');
    expect(within(what()).getByText('Heard in place 3 and nowhere else')).toBeVisible();
  });

  it('is said on every page where something can be changed', async () => {
    const { user } = await openTwice();
    await inMore(user, 'Only here');
    const says = (text: string) => screen.queryAllByText(text).length;
    await user.click(button('Main'));
    expect(says('New part, only here')).toBeGreaterThan(0);
    await user.click(button('Beat'));
    expect(says('New part, only here')).toBeGreaterThan(0);
    await user.click(button('Show one sound'));
    expect(says('New part, only here')).toBeGreaterThan(0);
    await user.click(button('Main'));
    await user.click(button('Theremin'));
    await user.click(button('Draw'));
    expect(says('New part, only here')).toBeGreaterThan(0);
    await user.click(button('Build'));
    await inMore(user, 'Layers');
    expect(says('New part, only here')).toBeGreaterThan(0);
    await user.click(button('Notes'));
    expect(says('New part, only here')).toBeGreaterThan(0);
    await inMore(user, 'All parts');
    await inMore(user, 'Everywhere');
    await user.click(button('Beat'));
    await user.click(button('Step 2'));
    expect(says('New part, everywhere')).toBeGreaterThan(0);
  });

  it('goes to the usual part and back, and becomes as elsewhere again', async () => {
    const { deck, user } = await openTwice();
    await inMore(user, 'Only here');
    await user.click(button('More'));
    await user.click(button('Everywhere'));
    expect(button(/^New part, place 1/)).toHaveAttribute('aria-pressed', 'true');
    // The first place is the last one that is as usual, so it stays that.
    expect(button('Only here')).toBeDisabled();
    expect(within(what()).getByText(/so this one stays the usual one$/)).toBeVisible();
    await user.click(button('Close'));
    await user.click(button(/^New part, only here, place 3/));
    await inMore(user, 'As elsewhere again');
    expect(deck.edit).toHaveBeenLastCalledWith({
      kind: 'arrange',
      how: { kind: 'asElsewhere' },
    });
    expect(button(/^New part, place 3/)).toHaveAttribute('aria-pressed', 'true');
    await user.click(button('More'));
    expect(chosen()).toEqual(['Everywhere']);
  });

  it('waits until a recording is finished', async () => {
    const { deck, user } = await openTwice();
    await user.click(button(/^Record/));
    const asked = deck.edit.mock.calls.length;
    await inMore(user, 'Only here');
    expect(screen.getAllByText('Finish the recording first')[0]).toBeVisible();
    expect(deck.edit).toHaveBeenCalledTimes(asked);
    await user.click(button('More'));
    expect(chosen()).toEqual(['Everywhere']);
  });

  it('marks the layers and the beat that are different here', async () => {
    const { deck, user } = await openTwice();
    deck.addLayer();
    const { song } = await deck.everything();
    deck.start({
      ...song,
      beatDifferent: true,
      layers: song.layers.map((layer) => ({ ...layer, different: false })),
    });
    await inMore(user, 'Layers');
    const row = (name: string) => screen.getByRole('group', { name });
    expect(within(row('Beat')).getByText('different here')).toBeVisible();
    expect(within(row('1 Organ')).queryByText('different here')).toBeNull();
  });
});
