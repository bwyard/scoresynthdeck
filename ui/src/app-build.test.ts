import { screen, within } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import type { Unclear } from './off-screen';
import { ALL_ON_SCREEN, button, createStore, open, inMore } from './test/app';

const places = () =>
  screen
    .getAllByRole('button', { name: /, place \d/ })
    .map((place) => place.getAttribute('aria-label'));

const openBuild = async (hidden?: readonly Unclear[]) => {
  const all = await open({}, createStore(), hidden);
  await all.user.click(button('Build'));
  return all;
};
const withTwoParts = async (hidden?: readonly Unclear[]) => {
  const all = await openBuild(hidden);
  await all.user.click(button('Copy'));
  return all;
};

describe('the parts of a song', () => {
  it('begins with one loop and one thing to do', async () => {
    const { user } = await openBuild();
    expect(places()).toEqual(['New part, place 1, once']);
    expect(screen.queryByRole('button', { name: 'Whole song' })).toBeNull();
    await user.click(button('Copy'));
    expect(places()).toEqual(['New part, place 1, once', 'New part, place 2, once']);
    expect(button(/^New part, place 2/)).toHaveAttribute('aria-pressed', 'true');
  });

  it('says again that it is saved, also on a page that was opened after the last time', async () => {
    const { user } = await openBuild();
    const said = () => screen.getAllByRole('status')[0];
    await user.click(button(/^Save/));
    await expect.poll(() => said()?.textContent).toMatch(/^Saved in Music: song-/);
    await inMore(user, 'Layers');
    expect(said()).toHaveTextContent('100 is as loud as it was made');
    await user.click(button(/^Save/));
    await expect.poll(() => said()?.textContent).toMatch(/^Saved in Music: song-/);
  });

  it('names, repeats, moves and takes out the chosen part', async () => {
    const { user } = await withTwoParts(ALL_ON_SCREEN);
    await user.click(button('Name of this part, New part'));
    await user.click(button('Chorus'));
    expect(screen.queryByRole('button', { name: 'Verse' })).toBeNull();
    await inMore(user, 'More often');
    await inMore(user, 'Play it again later');
    await user.click(button(/^Chorus, place 2/));
    await inMore(user, '◀ Earlier');
    expect(places()).toEqual([
      'Chorus, place 1, 2 times',
      'New part, place 2, once',
      'Chorus, place 3, once',
    ]);
    await user.click(button('More'));
    expect(button('◀ Earlier')).toBeDisabled();
    await user.click(button('Close'));
    await user.click(button('Take out'));
    expect(places()).toEqual(['New part, place 1, once', 'Chorus, place 2, once']);
  });

  it('has all names behind the name, for a touch and for the first knob', async () => {
    const { deck, user } = await openBuild();
    await user.click(button('Name of this part, New part'));
    expect(button('No name')).toHaveAttribute('aria-pressed', 'true');
    deck.tell('control', { kind: 'turn', knob: 0, by: 2 });
    await screen.findByRole('button', { name: 'Name of this part, Verse' });
    expect(button('Verse')).toHaveAttribute('aria-pressed', 'true');
    await user.click(button('No name'));
    expect(places()).toEqual(['New part, place 1, once']);
  });

  it('lets somebody type a name, while the parts stay in view', async () => {
    const { deck, user } = await openBuild();
    await user.click(button('Name of this part, New part'));
    await user.click(button('Own name'));
    expect(button('Take this name')).toBeDisabled();
    expect(places()).toEqual(['New part, place 1, once']);
    expect(screen.queryByRole('button', { name: 'Copy' })).toBeNull();
    const letters = within(screen.getByRole('group', { name: 'Letters' }));
    const tap = (name: string) => user.click(letters.getByRole('button', { name }));
    await tap('H');
    await tap('O');
    await tap('O');
    await tap('K');
    await tap('Space');
    await tap('2');
    await user.click(button('Take this name'));
    const how = { kind: 'name', name: { Own: 'Hook 2' } };
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'arrange', how });
    expect(places()).toEqual(['Hook 2, place 1, once']);
    expect(button('Copy')).toBeEnabled();

    // It is there again to change, and has no more letters than fit.
    await user.click(button('Name of this part, Hook 2'));
    expect(button('No name')).toHaveAttribute('aria-pressed', 'false');
    await user.click(button(/^Own name/));
    const box = screen.getByRole('textbox', { name: 'Own name' });
    expect(box).toHaveValue('Hook 2');
    await user.type(box, ' and much more than fits');
    await user.click(screen.getByRole('button', { name: 'Z' }));
    expect(box).toHaveValue('Hook 2 and much more');
    await user.click(button('Back'));
    // The knob goes from the typed name to the ready ones.
    deck.tell('control', { kind: 'turn', knob: 0, by: -1 });
    await screen.findByRole('button', { name: 'Name of this part, End' });
  });

  it('forgets half a name when somebody touches another part', async () => {
    const { user } = await withTwoParts();
    await user.click(button(/^Name of this part/));
    await user.click(button('Own name'));
    const box = () => screen.getByRole('textbox', { name: 'Own name' });
    await user.type(box(), 'Hoo');
    expect(box()).toHaveValue('Hoo');
    await user.click(button(/^New part, place 1/));
    await vi.waitFor(() => {
      expect(box()).toHaveValue('');
    });
  });

  it('adds an empty part right after the chosen one, opens it, and Undo takes it away', async () => {
    const { deck, user } = await withTwoParts();
    await user.click(button(/^New part, place 1/));
    await user.click(button('Add'));
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'arrange', how: { kind: 'add', place: 0 } });
    expect(places()).toEqual([
      'New part, place 1, once',
      'New part, place 2, once',
      'New part, place 3, once',
    ]);
    expect(button(/^New part, place 2/)).toHaveAttribute('aria-pressed', 'true');
    await user.click(button('Undo'));
    expect(places()).toEqual(['New part, place 1, once', 'New part, place 2, once']);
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
    expect(await screen.findByText(/New part Bar 2 of 2/)).toBeVisible();
    deck.tell('end', null);
    expect(await screen.findByText('Stopped')).toBeVisible();
  });

  it('plays the end of the chosen part and the begin of the next one', async () => {
    const { deck, user } = await withTwoParts(ALL_ON_SCREEN);
    await user.click(button(/^New part, place 1/));
    await inMore(user, 'The change');
    expect(deck.runAround).not.toHaveBeenCalled();
    await user.click(button(/^Play/));
    expect(deck.runAround).toHaveBeenLastCalledWith(0);
    deck.tell('place', 1);
    deck.tell('step', 17);
    await user.click(button('More'));
    expect(button('The change')).toHaveAttribute('aria-pressed', 'true');
    await user.click(button('Close'));
    await user.click(button(/^New part, place 2/));
    await expect.poll(() => deck.runAround.mock.lastCall).toEqual([1]);
    await user.click(button(/^New part, place 2/));
    expect(deck.runAround).toHaveBeenCalledTimes(2);
    await user.click(button('Whole song'));
    expect(deck.run).toHaveBeenLastCalledWith(false, true);
  });

  it('goes on with the one loop that is left while a change was heard', async () => {
    const { deck, user } = await withTwoParts(ALL_ON_SCREEN);
    await user.click(button(/^New part, place 1/));
    await inMore(user, 'The change');
    await user.click(button(/^Play/));
    await user.click(button('Take out'));
    await expect.poll(() => deck.run.mock.lastCall).toEqual([false, false]);
    expect(button(/^Stop/)).toBeVisible();
  });

  it('records into the open part when a change was heard', async () => {
    const { deck, user } = await withTwoParts(ALL_ON_SCREEN);
    await inMore(user, 'The change');
    await user.click(button(/^Play/));
    await user.click(button(/^Record/));
    expect(deck.run).toHaveBeenLastCalledWith(true, false);
    expect(button('This part')).toHaveAttribute('aria-pressed', 'true');
    await inMore(user, 'The change');
    expect(screen.getAllByRole('status')[0]).toHaveTextContent('Finish the recording first');
    expect(deck.runAround).toHaveBeenCalledTimes(1);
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
    await user.click(button(/^New part, place 1/));
    expect(screen.getAllByRole('status')[0]).toHaveTextContent('Finish the recording first');
    expect(button(/^New part, place 2/)).toHaveAttribute('aria-pressed', 'true');
  });

  it('can be done with the knobs', async () => {
    const { deck } = await withTwoParts();
    deck.tell('control', { kind: 'turn', knob: 2, by: 3 });
    await expect.poll(places).toEqual(['New part, place 1, once', 'New part, place 2, 4 times']);
    deck.tell('control', { kind: 'turn', knob: 1, by: -1 });
    await expect.poll(places).toEqual(['New part, place 1, 4 times', 'New part, place 2, once']);
    deck.tell('control', { kind: 'turn', knob: 0, by: 1 });
    const page = within(screen.getByLabelText('Screen'));
    const chosen = () => page.getByRole('button', { name: /^New part, place 2/ });
    await expect.poll(() => chosen().getAttribute('aria-pressed')).toBe('true');
  });

  it('does every quick turn of a knob, one after the other', async () => {
    const { deck } = await withTwoParts();
    deck.tell('control', { kind: 'turn', knob: 2, by: 1 });
    deck.tell('control', { kind: 'turn', knob: 2, by: 1 });
    deck.tell('control', { kind: 'turn', knob: 1, by: -1 });
    deck.tell('control', { kind: 'turn', knob: 2, by: 1 });
    await expect.poll(places).toEqual(['New part, place 1, 4 times', 'New part, place 2, once']);
  });

  it('goes back to one loop when only one part is left', async () => {
    const { user } = await withTwoParts();
    await user.click(button('Whole song'));
    await user.click(button('Take out'));
    expect(places()).toEqual(['New part, place 1, once']);
    expect(screen.queryByRole('button', { name: 'Whole song' })).toBeNull();
  });

  it('records the open part when the whole song played and only one part is left of it', async () => {
    const { deck, user } = await withTwoParts();
    await user.click(button('Whole song'));
    await user.click(button(/^Play/));
    await user.click(button('Take out'));
    await user.click(button(/^Record/));
    expect(deck.run).toHaveBeenLastCalledWith(true, false);
    deck.tell('end', null);
    await user.click(button('Main'));
    expect(screen.queryByText('Stopped')).toBeNull();
    expect(button(/^Stop/)).toBeVisible();
  });

  it('does not begin again when what plays is chosen again', async () => {
    const { deck, user } = await withTwoParts();
    await user.click(button('Whole song'));
    await user.click(button(/^Play/));
    await user.click(button('Whole song'));
    expect(deck.run).toHaveBeenCalledTimes(1);
    await user.click(button('This part'));
    expect(deck.run).toHaveBeenLastCalledWith(false, false);
  });

  it('can have 16 parts', async () => {
    const { user } = await openBuild(ALL_ON_SCREEN);
    const copy = () => button('Copy');
    const press = async (before: Promise<void>) => {
      await before;
      await user.click(copy());
    };
    await Array.from({ length: 15 }).reduce<Promise<void>>(press, Promise.resolve());
    expect(places()).toHaveLength(16);
    expect(copy()).toBeDisabled();
    await user.click(button('More'));
    expect(button('Play it again later')).toBeEnabled();
  });

  it('undoes nothing while the microphone listens', async () => {
    const { deck, user } = await withTwoParts();
    await user.click(button(/^Microphone/));
    await user.click(button(/^Undo/));
    expect(deck.undo).not.toHaveBeenCalled();
    expect(screen.getAllByRole('status')[0]).toHaveTextContent('Finish the recording first');
  });
});
