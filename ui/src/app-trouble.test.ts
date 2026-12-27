import { waitFor } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { isCommand } from './commands';
import { createSession, type Side } from './session.svelte';
import { button, createStore, open, status } from './test/app';
import { createFakeDeck } from './test/fake-deck';

const says = (words: string) =>
  waitFor(() => {
    expect(status()).toHaveTextContent(words);
  });
const FULL = 'Not saved: the disk is full';

describe('a song that can not be kept', () => {
  it('is said until it is over, whatever else happens', async () => {
    const { deck, user } = await open();
    deck.tell('trouble', FULL);
    await says(FULL);
    await user.click(button('Click'));
    expect(status()).toHaveTextContent(FULL);
    deck.tell('trouble', null);
    await says('The click is off');
  });

  it('is said at the start too', async () => {
    await open({ trouble: 'The last song could not be opened' });
    await says('The last song could not be opened');
  });
});

describe('a speaker that is gone', () => {
  it('stops the song and says why', async () => {
    const { deck, user } = await open();
    await user.click(button(/^Play Space/));
    await user.click(button(/^Stop Space/));
    await user.click(button(/^Play Space/));
    deck.stop.mockClear();
    deck.tell('lost', 'the speaker is gone');
    await says('No sound: the speaker is gone');
    expect(deck.stop).toHaveBeenCalledTimes(1);
    expect(button(/^Play Space/)).toBeVisible();
  });

  it('is said to be back, and gets everything again that only this window knows', async () => {
    const { deck, user } = await open();
    await user.click(button('Click'));
    deck.tell('lost', 'the speaker is gone');
    await says('No sound: the speaker is gone');
    deck.click.mockClear();
    deck.keysPlay.mockClear();
    deck.tell('lost', null);
    await says('The sound is back');
    expect(deck.click.mock.calls).toEqual([[false]]);
    expect(deck.keysPlay).toHaveBeenCalledTimes(1);
  });

  it('does not say that something plays when the deck says that nothing does', async () => {
    const { deck, user } = await open();
    const screen = () => document.querySelector('.screen');
    await user.click(button(/^Record/));
    deck.tell('step', -8);
    await waitFor(() => {
      expect(screen()).toHaveTextContent('Get ready 3');
    });
    deck.tell('stopped', null);
    await says('The song has stopped');
    expect(screen()).not.toHaveTextContent('Get ready');
    expect(screen()).not.toHaveTextContent('REC');
    expect(deck.record).toHaveBeenLastCalledWith(false);
    expect(button(/^Play Space/)).toBeVisible();

    await user.click(button(/^Play Space/));
    expect(button(/^Stop Space/)).toBeVisible();
    deck.tell('stopped', 'no speakers');
    await says('No sound: no speakers');
    expect(button(/^Play Space/)).toBeVisible();
  });

  it('does not say either that a kept loop plays by itself', async () => {
    const deck = createFakeDeck();
    const session = createSession(deck, createStore());
    const end = session.start();
    await waitFor(() => {
      expect(session.front).toBeDefined();
    });
    await session.keeping.keep();
    await session.keeping.toggleHear();
    expect(session.keeping.isHearing).toBe(true);
    deck.tell('stopped', null);
    await waitFor(() => {
      expect(session.keeping.isHearing).toBe(false);
    });
    end();
  });

  it('keeps what was recorded until then', async () => {
    const { deck, user } = await open();
    await user.click(button(/^Record/));
    deck.tell('lost', 'the speaker is gone');
    await says('No sound: the speaker is gone');
    expect(deck.record).toHaveBeenLastCalledWith(false);
  });
});

describe('the microphone', () => {
  it('stays closed on every page and for every button that is not for it', async () => {
    const deck = createFakeDeck();
    const session = createSession(deck, createStore());
    const end = session.start();
    await waitFor(() => {
      expect(session.front).toBeDefined();
    });
    const pages: readonly Side[] = [
      'pads',
      'beat',
      'steps',
      'sounds',
      'songs',
      'build',
      'settings',
      'help',
      'theremin',
      'easy',
      'groups',
      'gear',
      'looks',
      'pad',
      'buttons',
      'news',
      'midi',
    ];
    await Promise.all(pages.map(session.show));
    const others = Object.keys(session.commands)
      .filter(isCommand)
      .filter((command) => command !== 'microphone');
    expect(others.length).toBeGreaterThan(15);
    await others.reduce<Promise<unknown>>(
      (before, command) => before.then(() => session.commands[command]()),
      Promise.resolve(),
    );
    expect(deck.microphone).not.toHaveBeenCalledWith(true);
    expect(deck.tryMicrophone).not.toHaveBeenCalledWith(true);
    await session.commands.microphone();
    expect(deck.microphone).toHaveBeenCalledWith(true);
    end();
  });
});
