import { cleanup, screen, within } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { button, open, status, openFromMenu } from './test/app';
import { EMPTY } from './song';
import type { Song } from './types/Song';

afterEach(cleanup);

const openLive = async (song: Song = EMPTY) => {
  const opened = await open();
  opened.deck.start(song);
  await openFromMenu(opened.user, 'Settings');
  await opened.user.click(button('Playing live'));
  return opened;
};
const PLAY = /^Play Space/;
const live = () => screen.getByRole('region', { name: 'Playing live' });
const lock = () => screen.getByRole('region', { name: 'Lock' });
const press = (where: HTMLElement, name: string) => within(where).getByRole('button', { name });
const first = (where: HTMLElement) => within(where).getAllByRole('button')[0] ?? where;

/** Three parts, each in the order once. */
const THREE = {
  ...EMPTY,
  sections: ['Intro', 'Verse', 'Chorus'].map((title) => ({
    title,
    name: null,
    bars: 2,
    of: null,
  })),
  order: [0, 1, 2].map((section) => ({ id: section, section, times: 1, ending: null })),
};

describe('playing live', () => {
  it('saves nothing until somebody chooses, and can go back to the saved song', async () => {
    const { deck, user } = await openLive();
    await user.click(press(live(), 'Play live'));
    expect(status()).toHaveTextContent('You play live. Nothing you change is saved');
    const before = (await deck.everything()).song;
    await deck.edit({ kind: 'bars', bars: 8 });
    await user.click(press(live(), 'Stop playing live'));
    expect(deck.endLive).not.toHaveBeenCalled();
    await user.click(press(live(), 'Back to the saved song'));
    expect(deck.endLive).toHaveBeenCalledWith(false);
    expect((await deck.everything()).song).toEqual(before);
    expect(status()).toHaveTextContent('It is the saved song again');
    expect(press(live(), 'Play live')).toBeVisible();
  });

  it('keeps the changes when somebody wants that', async () => {
    const { deck, user } = await openLive();
    await user.click(press(live(), 'Play live'));
    await deck.edit({ kind: 'bars', bars: 8 });
    await user.click(press(live(), 'Stop playing live'));
    await user.click(press(live(), 'Keep the changes'));
    expect((await deck.everything()).song.bars).toBe(8);
    expect(status()).toHaveTextContent('The changes are saved');
  });

  it('is not ended by pressing the same place twice', async () => {
    const { deck, user } = await openLive();
    await user.click(press(live(), 'Play live'));
    await user.click(press(live(), 'Stop playing live'));
    // What is at that place now changes nothing.
    await user.click(first(live()));
    expect(deck.endLive).not.toHaveBeenCalled();
    expect(press(live(), 'Stop playing live')).toBeVisible();
  });

  it('says why it can not begin', async () => {
    const { deck, user } = await openLive();
    deck.playLive.mockRejectedValueOnce('finish the recording first');
    await user.click(press(live(), 'Play live'));
    expect(status()).toHaveTextContent('Not live: finish the recording first');
    expect(press(live(), 'Play live')).toBeVisible();
  });

  it('does not stop the music for another song that can not come yet', async () => {
    const { deck, user } = await openLive();
    await user.click(press(live(), 'Play live'));
    await deck.edit({ kind: 'bars', bars: 8 });
    await user.click(button(PLAY));
    deck.stop.mockClear();
    await user.click(button('Songs'));
    await user.click(button(/^New song/));
    expect(status()).toHaveTextContent('you changed the song while you played live');
    expect(deck.stop).not.toHaveBeenCalled();
    expect(deck.begin).not.toHaveBeenCalled();
  });
});

describe('the lock', () => {
  it('keeps everything that would take something away, and says why', async () => {
    const { deck, user } = await openLive(THREE);
    await user.click(press(lock(), 'Lock'));
    await user.click(button(PLAY));
    deck.stop.mockClear();
    const why = 'it is locked. Turn the lock off in Settings, Playing live';
    await user.click(button('Songs'));
    await user.click(button(/^New song/));
    expect(status()).toHaveTextContent(`No new song: Error: ${why}`);
    await user.click(button(/^Record/));
    expect(status()).toHaveTextContent(`Not recording: Error: ${why}`);
    await user.click(button('Build'));
    await user.click(button('Take out'));
    expect(status()).toHaveTextContent(`Not done: Error: ${why}`);
    expect(deck.stop).not.toHaveBeenCalled();
    expect((await deck.everything()).song.layers).toEqual([]);
  });

  it('is only turned off at two places one after the other', async () => {
    const { deck, user } = await openLive();
    await user.click(press(lock(), 'Lock'));
    await user.click(press(lock(), 'Unlock'));
    await user.click(first(lock()));
    expect(deck.lock).toHaveBeenCalledTimes(1);
    await user.click(press(lock(), 'Unlock'));
    await user.click(press(lock(), 'Turn the lock off'));
    expect(deck.lock).toHaveBeenLastCalledWith(false);
    expect(status()).toHaveTextContent('The lock is off');
  });

  it('is seen in the list of settings', async () => {
    const { user } = await openLive();
    await user.click(press(lock(), 'Lock'));
    await user.click(press(live(), 'Play live'));
    await user.click(button('All settings'));
    expect(button('Playing live')).toHaveTextContent('Live and locked');
  });
});

describe('the next part', () => {
  it.each(['stopped', 'lost'] as const)('is forgotten when the sound %s', async (what) => {
    const { deck, user } = await openLive(THREE);
    await user.click(button(PLAY));
    await user.click(button('Next part'));
    expect(status()).toHaveTextContent('Verse begins at the next bar');
    deck.tell(what, 'no speakers');
    await vi.waitFor(() => {
      expect(status()).toHaveTextContent('No sound: no speakers');
    });
    // What the deck said just before that.
    deck.tell('waiting', 1);
    expect(button('Next part')).toHaveAttribute('aria-pressed', 'false');
    expect(status()).toHaveTextContent('No sound: no speakers');
  });

  it('waits for the bar, says so, and can be taken back', async () => {
    const { deck, user } = await openLive(THREE);
    await user.click(button(PLAY));
    await user.click(button('Next part'));
    expect(deck.next).toHaveBeenLastCalledWith(1);
    expect(status()).toHaveTextContent(
      'Verse begins at the next bar. Next part again takes it back',
    );
    expect(button('Next part')).toHaveAttribute('aria-pressed', 'true');
    await user.click(button('Build'));
    expect(button(/^Verse, place 2/)).toHaveTextContent('at the next bar');
    deck.tell('control', { kind: 'do', command: 'nextPart' });
    await vi.waitFor(() => {
      expect(deck.next).toHaveBeenLastCalledWith(null);
    });
    expect(button(/^Verse, place 2/)).not.toHaveTextContent('at the next bar');
    deck.tell('control', { kind: 'do', command: 'nextPart' });
    await vi.waitFor(() => {
      expect(deck.next).toHaveBeenLastCalledWith(1);
    });
    deck.nextBar();
    await vi.waitFor(() => {
      expect(button(/^Verse, place 2/)).toHaveAttribute('aria-pressed', 'true');
    });
    // The one after that is the next one now.
    deck.tell('control', { kind: 'do', command: 'nextPart' });
    await vi.waitFor(() => {
      expect(deck.next).toHaveBeenLastCalledWith(2);
    });
  });

  it('says why it can not come', async () => {
    const { deck, user } = await openLive(THREE);
    await user.click(button(PLAY));
    deck.next.mockRejectedValueOnce('finish the recording first');
    await user.click(button('Next part'));
    expect(status()).toHaveTextContent('Not now: finish the recording first');
  });
});

describe('Panic and Stop', () => {
  it('ask the deck from the screen and from the key F2', async () => {
    const { deck, user } = await openLive();
    await user.click(button('Panic'));
    expect(status()).toHaveTextContent('Quiet. The beat goes on');
    await user.keyboard('[F2]');
    expect(deck.panic).toHaveBeenCalledTimes(2);
  });

  it('are not done again when a real button did them already', async () => {
    const { deck } = await openLive();
    deck.tell('control', { kind: 'do', command: 'panic', at: Date.now() });
    await vi.waitFor(() => {
      expect(status()).toHaveTextContent('Quiet. The beat goes on');
    });
    expect(deck.panic).not.toHaveBeenCalled();
  });

  it('tells the deck what its buttons do, at the start and after a change', async () => {
    const { deck, user } = await open();
    expect(deck.buttonsDo).toHaveBeenLastCalledWith(expect.arrayContaining([['play', 'play']]));
    await openFromMenu(user, 'Settings');
    await user.click(button('Buttons'));
    await user.click(button('Button 3 Click'));
    await user.click(press(screen.getByLabelText('What it does'), 'Panic'));
    expect(deck.buttonsDo).toHaveBeenLastCalledWith(expect.arrayContaining([['click', 'panic']]));
  });

  it('does not begin to play for a press that waited while the window hung', async () => {
    const { deck, user } = await openLive();
    const late = { kind: 'press', button: 'play', at: Date.now() - 5000 } as const;
    deck.tell('control', late);
    expect(deck.run).not.toHaveBeenCalled();
    await vi.waitFor(() => {
      expect(status()).toHaveTextContent('Press it again');
    });
    // One that stops is never too late.
    await user.click(button(PLAY));
    deck.tell('control', late);
    await vi.waitFor(() => {
      expect(deck.stop).toHaveBeenCalled();
    });
    await vi.waitFor(() => {
      expect(button(PLAY)).toBeVisible();
    });
  });
});
