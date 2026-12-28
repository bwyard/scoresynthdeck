import { screen, waitFor, within } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { EMPTY } from './song';
import { STILL } from './movement';
import { SAMPLE } from './samples';
import { PLAIN } from './shape';
import type { Part } from './types/Part';
import { button, open, status } from './test/app';
import type { FakeDeck } from './test/fake-deck';

const page = () => within(screen.getByRole('region', { name: 'Screen' }));
const press = (name: string | RegExp) => page().getByRole('button', { name });

/** Comes to the own samples, with this pad chosen. */
const openOwn = async (start = {}) => {
  const { deck, user } = await open(start);
  await user.click(button('Sounds'));
  await user.click(press('My samples'));
  const pick = async (pad: number) => {
    await user.pointer([
      { keys: '[MouseLeft>]', target: button(new RegExp(`^Pad ${String(pad)}\\b`)) },
      { keys: '[/MouseLeft]' },
    ]);
  };
  return { deck, user, pick };
};
const lastDressed = (deck: FakeDeck) => deck.dress.mock.calls.at(-1)?.[0] ?? [];
/** Puts a finger on a waveform. Nothing has a size here, so a place is said in another way. */
const touch = (name: string | RegExp, right: number, kind = 'pointerdown') => {
  const target = page().getByRole('button', { name });
  Object.defineProperty(target, 'offsetWidth', { value: 100, configurable: true });
  Object.defineProperty(target, 'offsetHeight', { value: 100, configurable: true });
  target.setPointerCapture = () => undefined;
  const event = new MouseEvent(kind, { bubbles: true });
  Object.defineProperties(event, {
    offsetX: { value: right * 100 },
    offsetY: { value: 50 },
    pointerId: { value: 1 },
  });
  target.dispatchEvent(event);
};

describe('own samples', () => {
  it('opens a file for a pad: heard first, then kept, then ready to change', async () => {
    const { deck, user, pick } = await openOwn();
    await pick(3);
    await user.click(press('Open a sample'));
    await user.click(await page().findByRole('button', { name: 'Music' }));
    const others = await page().findByText(/2 other sound files can't be opened/);
    await user.click(press(/^Rain drop/));
    await page().findByRole('button', { name: 'Use it for pad 3' });
    // In the list, the picture of the file would hide a part of it.
    expect(others).toBeVisible();
    expect(others.closest('[data-scrolls]')).toBeNull();
    expect(deck.tryFile).toHaveBeenCalledWith('/music/rain');
    expect(deck.useFile).not.toHaveBeenCalled();
    await user.click(await page().findByRole('button', { name: 'Use it for pad 3' }));
    expect(deck.useFile).toHaveBeenCalledWith('/music/rain', 'Rain drop', 3);
    expect(await page().findByRole('button', { name: 'Plays once', pressed: true })).toBeVisible();
    await user.click(press('All sounds'));
    expect(press('Rain drop')).toHaveAttribute('aria-pressed', 'true');
  });

  it('calls any kind of file by its name without the ending', async () => {
    const { deck, user } = await openOwn();
    await user.click(press('Open a sample'));
    await user.click(await page().findByRole('button', { name: 'Music' }));
    await user.click(await page().findByRole('button', { name: /^Bell.mp3/ }));
    await user.click(await page().findByRole('button', { name: 'Use it for the piano' }));
    expect(deck.useFile).toHaveBeenCalledWith('/music/bell', 'Bell', 0);
  });

  it('says what is wrong with a file, and calls recordings by their time', async () => {
    const { user } = await openOwn();
    await user.click(press('Open a sample'));
    expect(await page().findByRole('button', { name: /^Microphone .*2025/ })).toBeVisible();
    await user.click(press('Music'));
    await user.click(await page().findByRole('button', { name: /^broken/ }));
    await waitFor(() => {
      expect(status()).toHaveTextContent('no WAV, MP3, FLAC or AIFF file');
    });
    expect(page().queryByRole('button', { name: /^Use it/ })).not.toBeInTheDocument();
  });

  it('plays the file that was touched last, also while another one is read', async () => {
    const { deck, user } = await openOwn();
    await user.click(press('Open a sample'));
    await user.click(await page().findByRole('button', { name: 'Music' }));
    await page().findByRole('button', { name: /^Rain drop/ });
    let read: (tried: { seconds: number; outline: [number, number][] }) => void = () => undefined;
    deck.tryFile.mockReturnValueOnce(
      new Promise((resolve) => {
        read = resolve;
      }),
    );
    await user.click(press(/^Rain drop/));
    await user.click(press(/^Bell/));
    read({ seconds: 60, outline: [] });
    await user.click(await page().findByRole('button', { name: 'Use it for the piano' }));
    expect(deck.useFile).toHaveBeenCalledWith('/music/bell', 'Bell', 0);
  });

  it('is one group of the list, which can be found and be a favourite too', async () => {
    const { deck, user } = await openOwn();
    await user.click(press('Door'));
    expect(deck.useSample).toHaveBeenCalledWith(7, 0);
    await waitFor(() => {
      expect(deck.play).toHaveBeenCalledWith(expect.objectContaining({ kind: 'noteOn', part: 0 }));
    });
    await user.click(press('Favourite'));
    await user.click(press('Favourites'));
    expect(press('Door, My samples')).toBeVisible();
    await user.click(press('Main'));
    expect(page().getByText('Door')).toBeVisible();
    expect(page().getByText(/Comes back to/)).toBeInTheDocument();
  });

  it('changes how it plays', async () => {
    const { deck, user, pick } = await openOwn();
    await pick(2);
    await user.click(press('Door'));
    await user.click(await page().findByRole('button', { name: 'Change this sample' }));
    await user.click(press('Goes round'));
    expect(lastDressed(deck)[0]?.[1].sample?.play).toBe('round');
    await user.click(press('Backwards'));
    expect(lastDressed(deck)[0]?.[1].sample).toMatchObject({ play: 'round', backwards: true });
    await user.click(press('Fine: higher'));
    expect(lastDressed(deck)[0]?.[1].sample?.fine).toBeCloseTo(0.05);
    await user.click(press('Pitch: lower'));
    expect(deck.play).toHaveBeenCalledWith({ kind: 'tune', part: 2, note: 59 });
    await user.click(press('More'));
    await user.click(press('Always begin like this'));
    expect(deck.keepSettings).toHaveBeenCalledWith(2);
    await user.click(press('Give it a name'));
    await user.click(press('Clear'));
    await user.click(press('B'));
    await user.click(press('O'));
    await user.click(press('Space'));
    await user.click(press('2'));
    await user.click(press('Take this name'));
    expect(deck.nameSample).toHaveBeenCalledWith(7, 'Bo 2');
    await user.click(await page().findByRole('button', { name: 'More' }));
    await user.click(press('Take off the list'));
    expect(deck.hideSample).toHaveBeenCalledWith(7);
  });

  it('moves Start and End with a finger, and never past each other', async () => {
    const { deck, user } = await openOwn();
    await user.click(press('Door'));
    await user.click(await page().findByRole('button', { name: 'Change this sample' }));
    const knob = (at: number) =>
      deck.play.mock.calls
        .map(([event]) => event)
        .filter((event) => event.kind === 'knob')
        .filter((event) => event.knob === at)
        .at(-1);
    touch(/^Drag Start/, 0.2);
    expect(knob(0)).toMatchObject({ part: 0, value: 0.2 });
    touch(/^Drag Start/, 1, 'pointermove');
    expect(knob(0)?.value).toBeLessThan(1);
    touch(/^Drag Start/, 1, 'pointerup');
    touch(/^Drag Start/, 0.7);
    expect(knob(1)).toMatchObject({ value: 0.7 });
  });

  it('chooses which pads a pad stops', async () => {
    const { deck, user, pick } = await openOwn();
    await pick(2);
    await user.click(press('Door'));
    await user.click(await page().findByRole('button', { name: 'Change this sample' }));
    await user.click(press('Pads it stops'));
    const pads = within(page().getByRole('group', { name: 'Pads it stops' }));
    expect(pads.getByRole('button', { name: '2 Itself' })).toHaveAttribute('aria-pressed', 'true');
    await user.click(pads.getByRole('button', { name: /^4 / }));
    expect(lastDressed(deck)[0]).toEqual([2, expect.objectContaining({ stops: 0b1010 })]);
  });

  it('says which sample is missing, and how to get it back', async () => {
    const part: Part = {
      sound: SAMPLE,
      knobs: [0, 1, 0, 0.2],
      note: 60,
      volume: 0.5,
      shape: PLAIN,
      movement: STILL,
      sample: { id: 7, root: 60, fine: 0, play: 'once', backwards: false, piece: 0 },
    };
    const gone = { id: 7, name: 'Door', seconds: 0, isMissing: true, isChanged: false };
    const { user } = await openOwn({
      parts: Array.from({ length: 17 }, () => part),
      song: { ...EMPTY, steps: Array.from({ length: 17 }, () => []), samples: [gone] },
    });
    await user.click(press('Change this sample'));
    expect(page().getByText(/The file of Door is gone/)).toBeVisible();
    expect(page().getByText(/Door \(missing\)/)).toBeVisible();
    await user.click(press('Open a sample'));
    expect(await page().findByRole('button', { name: 'Music' })).toBeVisible();
  });
});

describe('drum kits', () => {
  it('keeps the pads under a name, opens them again, and asks before it replaces', async () => {
    const { deck, user } = await openOwn();
    await user.click(press('Drum kits'));
    const type = async (letters: string) => {
      await user.click(await page().findByRole('button', { name: 'Keep these pads as a kit' }));
      await user.click(press('Clear'));
      await letters.split('').reduce(async (before, letter) => {
        await before;
        await user.click(press(letter));
      }, Promise.resolve());
      await user.click(press('Keep it'));
    };
    await type('ONE');
    expect(deck.keepKit).toHaveBeenLastCalledWith('One', false);
    await type('ONE');
    expect(deck.keepKit).toHaveBeenCalledTimes(1);
    await user.click(press('Replace it'));
    expect(deck.keepKit).toHaveBeenLastCalledWith('One', true);
    await user.click(await page().findByRole('button', { name: 'First kit' }));
    expect(deck.openKit).toHaveBeenCalledWith('First kit');
    expect(press('Take off the list')).toBeDisabled();
    await user.click(press('One'));
    await waitFor(() => {
      expect(press('Take off the list')).toBeEnabled();
    });
    await user.click(press('Take off the list'));
    expect(deck.hideKit).toHaveBeenCalledWith('One');
  });
});

describe('cutting a sample up', () => {
  const openChop = async () => {
    const opened = await openOwn();
    await opened.user.click(press('Door'));
    await opened.user.click(await page().findByRole('button', { name: 'Change this sample' }));
    await opened.user.click(press('Cut it up'));
    await page().findByText('1 of 3');
    return opened;
  };
  const WAVE = /^Touch a piece/;

  it('puts the pieces at its hits on the pads, in one step', async () => {
    const { deck, user } = await openChop();
    await user.click(press('Put on the pads'));
    const changes = lastDressed(deck);
    expect(changes.map(([pad]) => pad)).toEqual([1, 2, 3]);
    expect(changes.map(([, part]) => part.knobs.slice(0, 2))).toEqual([
      [0, 0.25],
      [0.25, 0.5],
      [0.5, 1],
    ]);
    expect(changes.map(([, part]) => part.sample?.piece)).toEqual([1, 2, 3]);
    expect(changes.every(([, part]) => part.stops === 0b111 && part.note === 60)).toBe(true);
    await waitFor(() => {
      expect(button(/^Pad 2, Door 2/)).toBeVisible();
    });
  });

  it('lets each piece ring when that is wanted', async () => {
    const { deck, user } = await openChop();
    await user.click(press('One at a time'));
    await user.click(press('Put on the pads'));
    expect(lastDressed(deck).map(([, part]) => part.stops)).toEqual([0b1, 0b10, 0b100]);
  });

  it('cuts in equal parts, sixteen at a time for the pads', async () => {
    const { deck, user } = await openChop();
    await user.click(press('Equal parts'));
    expect(await page().findByText('1 of 8')).toBeVisible();
    await ['12', '16', '24'].reduce(async (before, count) => {
      await before;
      await user.click(press('Pieces: more'));
      await page().findByText(`1 of ${count}`);
    }, Promise.resolve());
    touch(WAVE, 0.99);
    expect(deck.hearAs).toHaveBeenLastCalledWith(0, expect.objectContaining({ sound: SAMPLE }));
    await user.click(await page().findByRole('button', { name: 'Put 17 to 24 on pads' }));
    expect(lastDressed(deck).map(([pad, part]) => [pad, part.sample?.piece])).toEqual(
      Array.from({ length: 8 }, (_, at) => [at + 1, at + 17]),
    );
  });

  it('cuts by hand, moves and removes a line, and takes everything back', async () => {
    const { deck, user } = await openChop();
    await user.click(press('By hand'));
    touch(WAVE, 0.8);
    touch(WAVE, 0.8, 'pointerup');
    expect(await page().findByText('4 of 4')).toBeVisible();
    touch(WAVE, 0.8);
    touch(WAVE, 0.9, 'pointermove');
    touch(WAVE, 0.9, 'pointerup');
    expect(deck.hearAs.mock.lastCall?.[1].knobs[0]).toBeCloseTo(0.9);
    await user.click(press('Take line away'));
    expect(page().getByText('3 of 3')).toBeVisible();
    // The Undo beside the screen takes back lines too, before anything of the song.
    await user.click(button('Undo'));
    await user.click(press('Undo line'));
    await user.click(press('Undo line'));
    expect(page().getByText('1 of 3')).toBeVisible();
    expect(press('Undo line')).toBeDisabled();
    expect(deck.undo).not.toHaveBeenCalled();
    await user.click(button('Undo'));
    expect(deck.undo).toHaveBeenCalled();
  });

  /** The keys play one sample, and pad 2 another one that is cut now. */
  const openTwo = async () => {
    const opened = await openChop();
    await opened.user.click(press('Sounds'));
    await opened.user.click(press('Open a sample'));
    await opened.user.click(await page().findByRole('button', { name: 'Music' }));
    await opened.pick(2);
    await opened.user.click(await page().findByRole('button', { name: /^Rain drop/ }));
    await opened.user.click(await page().findByRole('button', { name: 'Use it for pad 2' }));
    await opened.user.click(await page().findByRole('button', { name: 'Cut it up' }));
    await page().findByText('1 of 3');
    return opened;
  };

  it('keeps the lines and the steps back of every sample', async () => {
    const { deck, user, pick } = await openTwo();
    await user.click(press('By hand'));
    touch(WAVE, 0.8);
    touch(WAVE, 0.8, 'pointerup');
    await page().findByText('4 of 4');
    deck.tell('key', 60);
    await user.click(await page().findByRole('button', { name: 'Equal parts' }));
    await page().findByText('1 of 8');
    await pick(2);
    expect(await page().findByText('4 of 4')).toBeVisible();
    expect(press('By hand')).toHaveAttribute('aria-pressed', 'true');
    await user.click(press('Undo line'));
    expect(page().getByText('1 of 3')).toBeVisible();
    expect(press('Undo line')).toBeDisabled();
  });

  it('leaves the lines alone when hits are found too late', async () => {
    const { deck, user } = await openChop();
    let answer: (hits: readonly number[]) => void = () => undefined;
    const slow = new Promise<readonly number[]>((resolve) => {
      answer = resolve;
    });
    deck.hits.mockReturnValueOnce(slow);
    await user.click(press('Hits: more'));
    await user.click(press('Equal parts'));
    answer([0, 0.5]);
    await slow;
    await user.click(press('Next piece'));
    expect(page().getByText('2 of 8')).toBeVisible();
  });

  it('says why no hits are found, and tries again when the page opens again', async () => {
    const { deck, user } = await openOwn();
    await user.click(press('Door'));
    await user.click(await page().findByRole('button', { name: 'Change this sample' }));
    deck.hits.mockRejectedValueOnce('it is gone');
    await user.click(press('Cut it up'));
    await waitFor(() => {
      expect(status()).toHaveTextContent("Its hits can't be found: it is gone");
    });
    expect(page().getByText('1 of 1')).toBeVisible();
    await user.click(press('Back to it'));
    await user.click(press('Cut it up'));
    expect(await page().findByText('1 of 3')).toBeVisible();
  });

  it('finds more or fewer hits, and looks closer', async () => {
    const { deck, user } = await openChop();
    const sensitivity = () => deck.hits.mock.lastCall?.[3] ?? 0;
    const first = sensitivity();
    await user.click(press('Hits: more'));
    expect(sensitivity()).toBeGreaterThan(first);
    await user.click(press('Closer'));
    await user.click(press('Later'));
    expect(deck.outline).toHaveBeenLastCalledWith(7, 0.25, 0.75, expect.any(Number));
    await user.click(press('Further away'));
    expect(deck.outline).toHaveBeenLastCalledWith(7, 0, 1, expect.any(Number));
    await user.click(press('Closer'));
    await user.click(press('Closer'));
    // The next piece is beside what is seen now.
    await user.click(press('Next piece'));
    expect(deck.outline).toHaveBeenLastCalledWith(7, 0.225, 0.475, expect.any(Number));
  });
});
