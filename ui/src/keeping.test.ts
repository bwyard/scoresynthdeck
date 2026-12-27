import { screen, waitFor, within } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { aboutLoop } from './keeping.svelte';
import { button, status } from './test/app';
import { openKnobs } from './test/open-knobs';
import type { KeptLoop } from './types/KeptLoop';

const LOOP: KeptLoop = {
  name: 'loop-1766000000',
  title: 'Microphone',
  bars: 2,
  tempo: 80,
  hasVoice: true,
};

const openLoops = async () => {
  const opened = await openKnobs(true);
  opened.deck.addLayer();
  await opened.user.click(button('Build'));
  await opened.user.click(button('Layers'));
  await opened.user.click(
    within(screen.getByRole('group', { name: '1 Organ' })).getByRole('button', { name: /100/ }),
  );
  await opened.user.click(button('Kept loops'));
  await screen.findByRole('button', { name: /^Put / });
  return opened;
};

describe('what happens to a loop in another song', () => {
  it.each([
    { loop: LOOP, song: { bars: 2, tempo: 80 }, says: '' },
    { loop: LOOP, song: { bars: 4, tempo: 80 }, says: 'It goes round every 2 bars.' },
    {
      loop: { ...LOOP, bars: 1 },
      song: { bars: 4, tempo: 80.3 },
      says: 'It goes round every bar.',
    },
    {
      loop: LOOP,
      song: { bars: 1, tempo: 80 },
      says: 'It has 2 bars and this part only 1, so you do not hear its end until you make the part longer.',
    },
    {
      loop: LOOP,
      song: { bars: 2, tempo: 120 },
      says: 'It was recorded at speed 80. At 120 it sounds faster and higher, as on a tape.',
    },
    {
      loop: LOOP,
      song: { bars: 2, tempo: 60 },
      says: 'It was recorded at speed 80. At 60 it sounds slower and lower, as on a tape.',
    },
    {
      loop: { ...LOOP, hasVoice: false },
      song: { bars: 4, tempo: 120 },
      says: 'It goes round every 2 bars. It was made at speed 80 and plays at 120 here.',
    },
  ])('is told: $says', ({ loop, song, says }) => {
    expect(aboutLoop(loop, song)).toBe(says);
  });
});

describe('the page Kept loops', () => {
  it('keeps the layer that is chosen on Layers, and leaves the song alone', async () => {
    const { deck, user } = await openLoops();
    const before = (await deck.everything()).song;
    await user.click(button('Keep 1 Organ'));
    expect(deck.keepLoop).toHaveBeenCalledExactlyOnceWith(0);
    await waitFor(() => {
      expect(status()).toHaveTextContent('Kept Organ. It is here in every song');
    });
    expect(button(/^Organ/)).toHaveAttribute('aria-pressed', 'true');
    expect((await deck.everything()).song).toEqual(before);
  });

  it('puts the chosen one in the open part, and says what happens to a voice', async () => {
    const { deck, user, session } = await openLoops();
    expect(screen.getByText(/recorded at speed 80/)).toBeVisible();
    await user.click(button('Put Microphone in Part 1'));
    expect(deck.putLoop).toHaveBeenCalledExactlyOnceWith(LOOP.name);
    await waitFor(() => {
      expect(status()).toHaveTextContent('Microphone is in Part 1. Undo takes it out');
    });
    expect(session.tape.song.layers).toHaveLength(2);
    await session.commands.undo();
    expect(session.tape.song.layers).toHaveLength(1);
  });

  it('picks one with the first knob, and stays in the list', async () => {
    const { deck, user, session, turn } = await openLoops();
    await user.click(button('Keep 1 Organ'));
    await waitFor(() => {
      expect(session.keeping.loops).toHaveLength(2);
    });
    turn(0, 1);
    await waitFor(() => {
      expect(session.keeping.at).toBe(1);
    });
    turn(0, 5);
    await user.click(button('Put Microphone in Part 1'));
    expect(deck.putLoop).toHaveBeenCalledExactlyOnceWith(LOOP.name);
  });

  it('does nothing twice when a button is pressed twice', async () => {
    const { deck, session } = await openLoops();
    await Promise.all([session.keeping.put(), session.keeping.put()]);
    await Promise.all([session.keeping.keep(), session.keeping.keep()]);
    expect(deck.putLoop).toHaveBeenCalledOnce();
    expect(deck.keepLoop).toHaveBeenCalledOnce();
  });

  it('waits for a recording', async () => {
    const { deck, session } = await openLoops();
    await session.commands.record();
    await session.keeping.put();
    expect(deck.putLoop).not.toHaveBeenCalled();
    expect(status()).toHaveTextContent('Finish the recording first');
  });

  it('says why when it did not work, and can be tried again', async () => {
    const { deck, user } = await openLoops();
    deck.keepLoop.mockRejectedValueOnce('there is nothing in it yet');
    await user.click(button('Keep 1 Organ'));
    await waitFor(() => {
      expect(status()).toHaveTextContent('Not kept: there is nothing in it yet');
    });
    deck.putLoop.mockRejectedValueOnce('its recording is gone');
    await user.click(button('Put Microphone in Part 1'));
    await waitFor(() => {
      expect(status()).toHaveTextContent('Not put in: its recording is gone');
    });
    expect(button('Put Microphone in Part 1')).toBeEnabled();
  });

  it('says what to do when nothing is kept yet', async () => {
    const { deck, session } = await openKnobs(true);
    deck.keptLoops.mockResolvedValueOnce([]);
    await session.show('loops');
    expect(await screen.findByText(/Nothing is kept yet/)).toBeVisible();
    expect(screen.queryByRole('button', { name: /^Put / })).toBeNull();
    await session.keeping.put();
    expect(deck.putLoop).not.toHaveBeenCalled();
  });
});
