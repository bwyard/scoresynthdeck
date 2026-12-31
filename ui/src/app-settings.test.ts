import { screen, waitFor, within } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { createSession } from './session.svelte';
import { PAGES } from './settings';
import { button, createStore, open, status, openFromMenu } from './test/app';
import { createFakeDeck } from './test/fake-deck';

const openPage = async (name: string, start = {}, store = createStore()) => {
  const all = await open(start, store);
  await openFromMenu(all.user, 'Settings');
  await all.user.click(button(name));
  return all;
};
const list = (name: string) => screen.getByRole('combobox', { name });
const says = (words: string) =>
  waitFor(() => {
    expect(status()).toHaveTextContent(words);
  });

describe('the speaker and the microphone', () => {
  it('can be chosen, and the page Settings says which they are', async () => {
    const { deck, user } = await openPage('Speaker and microphone');
    await screen.findByRole('option', { name: 'Headphones' });
    await user.selectOptions(list('Speaker to use'), 'Headphones');
    expect(deck.useSpeaker).toHaveBeenLastCalledWith('headphones');
    await says('The sound comes from here now');
    await user.selectOptions(list('Microphone to use'), 'Webcam');
    expect(deck.useMicrophone).toHaveBeenLastCalledWith('webcam');
    await openFromMenu(user, 'Settings');
    expect(await screen.findByText('Chosen by you')).toBeVisible();
    await user.click(button('Speaker and microphone'));
    await user.selectOptions(list('Speaker to use'), 'Automatic');
    expect(deck.useSpeaker).toHaveBeenLastCalledWith(null);
  });

  it('stops the song for another speaker, and tells it what the old one knew', async () => {
    const { deck, user } = await openPage('Speaker and microphone');
    await user.click(button('Click'));
    await user.click(button(/^Play Space/));
    await user.selectOptions(list('Speaker to use'), 'Headphones');
    await says('The sound comes from here now');
    expect(deck.stop).toHaveBeenCalled();
    expect(button(/^Play Space/)).toBeVisible();
    expect(deck.click).toHaveBeenLastCalledWith(false);
    expect(deck.click).toHaveBeenCalledTimes(2);
    expect(deck.keysPlay).toHaveBeenLastCalledWith(0);
  });

  it('says so when a speaker does not work, and shows the one that is used', async () => {
    const { deck, user } = await openPage('Speaker and microphone');
    await screen.findByRole('option', { name: 'Headphones' });
    deck.useSpeaker.mockRejectedValueOnce('it is not plugged in');
    await user.selectOptions(list('Speaker to use'), 'Headphones');
    await says('That did not work: it is not plugged in');
    expect(list('Speaker to use')).toHaveDisplayValue('Automatic');
  });

  it('keeps a chosen one in the list while it is unplugged', async () => {
    const all = await open();
    await all.deck.useMicrophone('old');
    await openFromMenu(all.user, 'Settings');
    await all.user.click(button('Speaker and microphone'));
    await waitFor(() => {
      expect(list('Microphone to use')).toHaveDisplayValue('Not plugged in');
    });
  });

  it('shows how loud the microphone is, and closes it when the page is left', async () => {
    const { deck, user } = await openPage('Speaker and microphone');
    const bar = screen.getByRole('meter');
    deck.tell('loudness', 0.5);
    expect(bar).toHaveAttribute('aria-valuenow', '0');
    await user.click(button('Try it'));
    expect(deck.tryMicrophone).toHaveBeenLastCalledWith(true);
    expect(screen.getByText('Say something')).toBeVisible();
    deck.tell('loudness', 0.5);
    expect(await screen.findByText('It hears you')).toBeVisible();
    expect(bar).toHaveAttribute('aria-valuenow', '0.5');
    await user.click(button('Main'));
    expect(deck.tryMicrophone).toHaveBeenLastCalledWith(false);
  });

  it('says so when the microphone can not be opened, or goes away', async () => {
    const { deck, user } = await openPage('Speaker and microphone');
    deck.tryMicrophone.mockRejectedValueOnce('no microphone found');
    await user.click(button('Try it'));
    await says('No microphone: no microphone found');
    expect(button('Try it')).toHaveAttribute('aria-pressed', 'false');
    await user.click(button('Try it'));
    deck.tell('loudness', null);
    await says('The microphone is gone');
    expect(button('Try it')).toHaveAttribute('aria-pressed', 'false');
  });
});

describe('the way through the settings', () => {
  it('goes from every page to the next one, and back to the list', async () => {
    const { user } = await openPage('Speaker and microphone');
    const title = () =>
      screen.getByRole('heading', { level: 2, name: /^Menu › Settings/ }).textContent;
    const seen = await PAGES.reduce<Promise<readonly string[]>>(async (before, { name }) => {
      const names = await before;
      expect(title()).toContain(name);
      await user.click(button('Next'));
      return [...names, name];
    }, Promise.resolve([]));
    expect(seen).toHaveLength(PAGES.length);
    expect(title()).toContain('Speaker and microphone');
    await user.click(button('All settings'));
    expect(screen.getByText('What do you want to change?')).toBeVisible();
  });
});

describe('the colours and the size', () => {
  const colour = (name: string) => document.documentElement.style.getPropertyValue(name);

  it('change right away, and are remembered', async () => {
    const store = createStore();
    const { user } = await openPage('Screen and colours', {}, store);
    await user.click(button('Pink'));
    await user.click(button('Night blue'));
    await user.click(button('Small'));
    expect([colour('--accent'), colour('--ground')]).toEqual(['#ff9ecb', '#101a2c']);
    const later = createSession(createFakeDeck(), store).looks;
    expect([later.colour, later.ground, later.zoom]).toEqual(['Pink', 'Night blue', 0.8]);
    await user.click(button('Back to how it was'));
    expect(colour('--accent')).toBe('#ff9d5c');
  });

  it('has no size on the deck, where everything is as large as fits', async () => {
    await openPage('Screen and colours', { device: true });
    expect(screen.getByRole('group', { name: 'Background' })).toBeVisible();
    expect(screen.queryByRole('group', { name: 'Size' })).toBeNull();
  });

  it.each(['{', '7', 'null', '{"colour":"Mud","size":7,"nothing":"Pink"}'])(
    'are the usual ones when what was kept is damaged: %s',
    (looks) => {
      const session = createSession(createFakeDeck(), createStore({ looks }));
      const { colour: lights, ground, size } = session.looks;
      expect([lights, ground, size]).toEqual(['Orange', 'Grey', 'Normal']);
    },
  );
});

describe('what a pad plays', () => {
  const pads = () => within(screen.getByRole('group', { name: 'Which pad' }));

  it('is changed for the chosen pad only, and heard', async () => {
    const { deck, user } = await openPage('Pads');
    await user.click(pads().getByRole('button', { name: /^3 / }));
    expect(screen.getByRole('group', { name: 'Pad 3' })).toBeVisible();
    await user.click(button('Higher note'));
    expect(deck.play).toHaveBeenCalledWith({ kind: 'tune', part: 3, note: 36 });
    expect(deck.play).toHaveBeenLastCalledWith(
      expect.objectContaining({ kind: 'noteOn', part: 3, note: 36 }),
    );
    expect(screen.getByText('C2', { selector: 'strong' })).toBeVisible();
    await user.click(button('Pick another sound'));
    expect(button('Find a sound')).toBeVisible();
  });

  it('begins with the first pad when the piano was played last', async () => {
    const { deck, user } = await openPage('Pads');
    await user.click(button('Lower note'));
    expect(deck.play).toHaveBeenCalledWith({ kind: 'tune', part: 1, note: 32 });
  });
});
