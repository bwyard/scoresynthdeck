import { cleanup, fireEvent, screen, within } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { button, open, status } from './test/app';
import { EMPTY, savedAt } from './song';

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

const NAMES = [1, 2, 3].map((day) => `song-${String(1766000000 + day * 86_400)}`);
const [FIRST = '', SECOND = '', THIRD = ''] = NAMES;
const PLAY = /^Play Space/;
const tools = () => screen.getByRole('region', { name: 'The show' });
const list = () => screen.getByRole('region', { name: 'Songs of the show' });
const tool = (name: string) => within(tools()).getByRole('button', { name });
const song = (name: string) =>
  within(list()).getByRole('button', { name: new RegExp(savedAt(name).replace(/[()+]/g, '.')) });
const order = () =>
  within(list())
    .getAllByRole('button')
    .map((it) => NAMES.findIndex((name) => it.textContent.includes(savedAt(name))));

const openShow = async (names: readonly string[] = NAMES) => {
  const opened = await open();
  opened.deck.songs.mockResolvedValue(NAMES);
  await opened.deck.arrangeShow(names, true);
  await opened.user.click(button('Settings'));
  await opened.user.click(button('Songs for a show'));
  return opened;
};
const begin = async () => {
  const opened = await openShow();
  await opened.user.click(tool('Start with this song'));
  return opened;
};

describe('the list of a show', () => {
  it('is made by touching the songs in their order', async () => {
    const { deck, user } = await openShow([]);
    expect(tool('Start with this song')).toBeDisabled();
    await user.click(tool('Add songs'));
    const all = screen.getByRole('region', { name: 'All songs' });
    await user.click(within(all).getByRole('button', { name: savedAt(THIRD) }));
    await user.click(within(all).getByRole('button', { name: savedAt(FIRST) }));
    expect(status()).toHaveTextContent('2 songs in the show');
    await user.click(tool('That is all'));
    expect(order()).toEqual([2, 0]);
    expect(deck.arrangeShow).toHaveBeenLastCalledWith([THIRD, FIRST], true);
  });

  it('can be put in another order, and a song can be taken out', async () => {
    const { deck, user } = await openShow();
    expect(tool('Earlier')).toBeDisabled();
    await user.click(song(SECOND));
    await user.click(tool('Later'));
    expect(order()).toEqual([0, 2, 1]);
    expect(song(SECOND)).toHaveAttribute('aria-pressed', 'true');
    expect(tool('Later')).toBeDisabled();
    await user.click(tool('Earlier'));
    await user.click(tool('Earlier'));
    expect(order()).toEqual([1, 0, 2]);
    await user.click(tool('Take it out'));
    expect(order()).toEqual([0, 2]);
    await user.click(tool('Go on by itself'));
    expect(deck.arrangeShow).toHaveBeenLastCalledWith([FIRST, THIRD], false);
  });

  it('loses no press when they come quickly, and says when there is no room', async () => {
    const { deck, user } = await openShow([]);
    await user.click(tool('Add songs'));
    const all = screen.getByRole('region', { name: 'All songs' });
    within(all)
      .getAllByRole('button')
      .forEach((it) => {
        it.click();
      });
    await vi.waitFor(() => {
      expect(status()).toHaveTextContent('3 songs in the show');
    });
    deck.arrangeShow.mockRejectedValueOnce('a show has at most 100 songs');
    await user.click(within(all).getByRole('button', { name: savedAt(FIRST) }));
    expect(status()).toHaveTextContent('Not changed: a show has at most 100 songs');
    await user.click(tool('That is all'));
    const [earlier, later] = [tool('Earlier'), tool('Later')];
    earlier.click();
    earlier.click();
    await vi.waitFor(() => {
      expect(order()).toEqual([2, 0, 1]);
    });
    later.click();
    later.click();
    await vi.waitFor(() => {
      expect(order()).toEqual([0, 1, 2]);
    });
  });

  it('says before the show which song can not be played', async () => {
    const { deck, user } = await openShow();
    const wrong = (await deck.show()).songs.map((one) =>
      one.name === SECOND ? { ...one, wrong: 'its file is gone', isOut: true } : one,
    );
    deck.show.mockResolvedValue({ ...(await deck.show()), songs: wrong });
    await user.click(button('All settings'));
    await user.click(button('Songs for a show'));
    expect(song(SECOND)).toHaveTextContent('is left out: its file is gone');
    expect(song(FIRST)).not.toHaveTextContent('left out');
  });

  it('says why it can not be changed', async () => {
    const { deck, user } = await openShow();
    await deck.lock(true);
    await user.click(tool('Take it out'));
    expect(status()).toHaveTextContent('Not changed: Error: it is locked');
    expect(order()).toEqual([0, 1, 2]);
  });
});

describe('a show', () => {
  it('opens the song, saves nothing from then on, and waits for Play', async () => {
    const { deck, user } = await openShow();
    await user.click(song(SECOND));
    await user.click(tool('Start with this song'));
    expect(deck.beginShow).toHaveBeenLastCalledWith(1);
    expect(status()).toHaveTextContent('Play begins it');
    expect(song(SECOND)).toHaveTextContent('is open now');
    expect(song(THIRD)).toHaveTextContent('is next, and ready');
    expect(deck.run).not.toHaveBeenCalled();
    await user.click(button('All settings'));
    expect(button('Songs for a show')).toHaveTextContent('Song 2 of 3');
    expect(button('Playing live')).toHaveTextContent('Live');
    await user.click(button('Main'));
    expect(status()).toHaveTextContent('Live.');
  });

  it('does not stop the music when it can not begin', async () => {
    const { deck, user } = await openShow();
    await user.click(button(PLAY));
    deck.stop.mockClear();
    deck.checkLeaving.mockRejectedValueOnce('it is locked');
    await user.click(tool('Start with this song'));
    expect(status()).toHaveTextContent('No show: it is locked');
    expect(deck.stop).not.toHaveBeenCalled();
    expect(deck.beginShow).not.toHaveBeenCalled();
  });

  it('follows the deck to the next song', async () => {
    const { deck, user } = await begin();
    await user.click(button(PLAY));
    expect(deck.run).toHaveBeenCalledTimes(1);
    deck.nextSongBegins();
    await vi.waitFor(() => {
      expect(status()).toHaveTextContent(`The song of ${savedAt(SECOND)} plays`);
    });
    expect(song(SECOND)).toHaveTextContent('is open now');
    // It plays already, so Play is Stop now.
    expect(deck.run).toHaveBeenCalledTimes(1);
    await user.click(button(/^Stop Space/));
    expect(deck.stop).toHaveBeenCalled();
  });

  it('shows that a song plays that began by itself after the one before was over', async () => {
    const { deck, user } = await begin();
    await user.click(button(PLAY));
    deck.tell('end', null);
    deck.nextSongBegins();
    await vi.waitFor(() => {
      expect(button(/^Stop Space/)).toBeVisible();
    });
  });

  it('goes on at the next bar when it is told, also by a pedal, and that can be taken back', async () => {
    const { deck, user } = await begin();
    await user.click(tool('Next song'));
    expect(deck.nextSong).toHaveBeenLastCalledWith(true);
    expect(status()).toHaveTextContent('The next song begins at the next bar');
    expect(tool('Next song')).toHaveAttribute('aria-pressed', 'true');
    deck.tell('control', { kind: 'do', command: 'nextSong' });
    await vi.waitFor(() => {
      expect(deck.nextSong).toHaveBeenLastCalledWith(false);
    });
    expect(status()).not.toHaveTextContent('The next song begins');
  });

  it('takes another song as the next one when somebody touches it', async () => {
    const { deck, user } = await begin();
    await user.click(song(THIRD));
    expect(deck.showNext).toHaveBeenLastCalledWith(2);
    expect(song(THIRD)).toHaveTextContent('is next, and is being read');
    deck.showNext.mockClear();
    await user.click(song(FIRST));
    expect(deck.showNext).not.toHaveBeenCalled();
  });

  it('says which song is left out, and why', async () => {
    const { deck } = await begin();
    deck.tell('skipped', [SECOND, 'its file is gone']);
    await vi.waitFor(() => {
      expect(status()).toHaveTextContent(
        `The song of ${savedAt(SECOND)} is left out: its file is gone`,
      );
    });
  });

  it.each([
    ['Keep the changed ones too', true, 'The changed songs are in Songs'],
    ['End it, all as saved', false, 'The show is over'],
  ])('asks before it ends: %s', async (name, keeps, message) => {
    const { deck, user } = await begin();
    await deck.edit({ kind: 'bars', bars: 8 });
    await user.click(tool('End the show'));
    expect(tools()).toHaveTextContent('You changed 1 of them');
    expect(deck.endShow).not.toHaveBeenCalled();
    await user.click(tool(name));
    expect(deck.endShow).toHaveBeenLastCalledWith(keeps);
    expect(status()).toHaveTextContent(message);
    await user.click(button('Main'));
    expect(status()).not.toHaveTextContent('Live');
  });

  it('is not ended by pressing the same place twice', async () => {
    const { deck, user } = await begin();
    await user.click(tool('End the show'));
    expect(within(tools()).queryByRole('button', { name: /^Keep/ })).toBeNull();
    // The last button of three is at the same place before and after the question.
    const last = within(tools()).getAllByRole('button').at(-1);
    await user.click(last ?? tools());
    expect(deck.endShow).not.toHaveBeenCalled();
    expect(tool('End the show')).toBeVisible();
  });

  it('is not left by "Stop playing live"', async () => {
    const { deck, user } = await begin();
    deck.endLive.mockRejectedValueOnce('a show is on');
    await user.click(button('All settings'));
    await user.click(button('Playing live'));
    await user.click(button('Stop playing live'));
    await user.click(button('Back to the saved song'));
    expect(status()).toHaveTextContent('Still live: a show is on');
  });
});

describe('the speed by hand', () => {
  const openSpeed = async () => {
    const opened = await open();
    await opened.user.click(button('Settings'));
    await opened.user.click(button('Speed by hand'));
    return opened;
  };

  it('is tapped, and counts a finger when it comes down', async () => {
    const { deck, user } = await openSpeed();
    const tap = button('Tap the speed');
    await fireEvent.pointerDown(tap);
    expect(deck.tap).toHaveBeenCalledTimes(1);
    expect(status()).toHaveTextContent('3 more taps');
    // One touch is one tap, and Enter is one too.
    await user.click(tap);
    expect(deck.tap).toHaveBeenCalledTimes(2);
    tap.focus();
    await user.keyboard('[Enter]');
    expect(deck.tap).toHaveBeenCalledTimes(3);
    expect(status()).toHaveTextContent('1 more tap');
    deck.tell('tapped', { count: 4, tempo: 121.5 });
    await vi.waitFor(() => {
      expect(status()).toHaveTextContent('Speed 121.5. More taps make it more exact');
    });
  });

  it('is pushed only while the button is held, and says so again and again', async () => {
    const { deck } = await openSpeed();
    vi.useFakeTimers();
    const faster = button('Hold for faster');
    await fireEvent.pointerDown(faster);
    expect(deck.pushSpeed.mock.calls).toEqual([[1]]);
    vi.advanceTimersByTime(1100);
    expect(deck.pushSpeed.mock.calls).toEqual([[1], [1], [1]]);
    await fireEvent.pointerUp(window);
    expect(deck.pushSpeed).toHaveBeenLastCalledWith(0);
    deck.pushSpeed.mockClear();
    vi.advanceTimersByTime(5000);
    expect(deck.pushSpeed).not.toHaveBeenCalled();
  });

  it('stays pushed while another finger taps', async () => {
    const { deck } = await openSpeed();
    await fireEvent.pointerDown(button('Hold for faster'), { pointerId: 1 });
    await fireEvent.pointerDown(button('Tap the speed'), { pointerId: 2 });
    await fireEvent.pointerUp(window, { pointerId: 2 });
    expect(deck.tap).toHaveBeenCalledTimes(1);
    expect(deck.pushSpeed.mock.calls).toEqual([[1]]);
    await fireEvent.pointerUp(window, { pointerId: 1 });
    expect(deck.pushSpeed).toHaveBeenLastCalledWith(0);
  });

  it('is let go when the key comes up', async () => {
    const { deck } = await openSpeed();
    await fireEvent.keyDown(button('Hold for faster'), { key: 'Enter' });
    expect(deck.pushSpeed).toHaveBeenLastCalledWith(1);
    await fireEvent.keyUp(window, { key: 'Enter' });
    expect(deck.pushSpeed).toHaveBeenLastCalledWith(0);
  });

  it.each([
    ['another window comes', () => fireEvent.blur(window)],
    ['the finger is lost', () => fireEvent.pointerCancel(window)],
    ['another page opens', () => fireEvent.click(button('All settings'))],
  ])('is let go when %s', async (_, happens) => {
    const { deck } = await openSpeed();
    expect(button('Hold for slower')).toHaveTextContent('Let go and the speed goes back');
    await fireEvent.pointerDown(button('Hold for slower'));
    expect(deck.pushSpeed).toHaveBeenLastCalledWith(-1);
    await happens();
    expect(deck.pushSpeed).toHaveBeenLastCalledWith(0);
  });
});

it('says on Main that it is live or locked, before anything else', async () => {
  const { deck, user } = await open({ stage: { isLive: false, isLocked: true }, song: EMPTY });
  await vi.waitFor(() => {
    expect(status()).toHaveTextContent('Locked. Play something!');
  });
  await deck.lock(false);
  await user.click(button('Settings'));
  await user.click(button('Playing live'));
  await user.click(button('Play live'));
  await user.click(button('Main'));
  expect(status()).toHaveTextContent(/^Live and locked\. Nothing you change is saved$/);
});

it('says only once on Main that it is locked', async () => {
  const { user } = await open({ song: EMPTY });
  await user.click(button('Settings'));
  await user.click(button('Playing live'));
  await user.click(button('Lock'));
  expect(status()).toHaveTextContent(/^Locked\. You can play, and nothing can be lost$/);
  await user.click(button('Songs'));
  await user.click(button(/^New song/));
  await user.click(button('Main'));
  expect(status()).toHaveTextContent(
    /^Locked\. No new song: Error: turn the lock off in Settings, Playing live$/,
  );
});
