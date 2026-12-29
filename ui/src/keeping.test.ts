import { screen, waitFor, within } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { aboutLoop, loopNote, loopTitle } from './keeping.svelte';
import { button, status, inMore } from './test/app';
import { openKnobs } from './test/open-knobs';
import type { KeptLoop } from './types/KeptLoop';

const LOOP: KeptLoop = {
  name: 'loop-1766000000',
  title: 'Microphone',
  bars: 2,
  tempo: 80,
  hasVoice: true,
  problem: null,
};
const DAMAGED: KeptLoop = {
  ...LOOP,
  name: 'loop-1760000000',
  title: '',
  hasVoice: false,
  problem: 'the file is damaged',
};

const openLoops = async () => {
  const opened = await openKnobs(true);
  opened.deck.addLayer();
  await opened.user.click(button('Build'));
  await inMore(opened.user, 'Layers');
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

describe('a loop that can not be used', () => {
  it('says why, and has a name anyway', () => {
    expect(aboutLoop(DAMAGED, { bars: 4, tempo: 120 })).toBe(
      "You can't use this one: the file is damaged.",
    );
    expect(loopTitle(DAMAGED)).toBe('Loop without a name');
    expect(loopTitle(LOOP)).toBe('Microphone');
    expect(loopNote(DAMAGED)).toMatch(/^can't be used, .*2025/);
    expect(loopNote(LOOP)).toMatch(/^2 bars, speed 80, .*2025/);
  });

  it('shows the name of a file that has no time in it', () => {
    expect(loopNote({ ...LOOP, name: 'loop-of mine' })).toBe('2 bars, speed 80, loop-of mine');
  });

  it('is in the list with only a way to throw it away', async () => {
    const { deck, user, session } = await openLoops();
    deck.keptLoops.mockResolvedValue([LOOP, DAMAGED]);
    await session.keeping.look();
    await user.click(await screen.findByRole('button', { name: 'Loop without a name' }));
    expect(screen.getByText("You can't use this one: the file is damaged.")).toBeVisible();
    expect(screen.queryByRole('button', { name: /^Put / })).toBeNull();
    expect(screen.queryByRole('button', { name: 'Hear it' })).toBeNull();
    await user.click(button('Throw away'));
    await user.click(button('Yes, throw away'));
    expect(deck.throwLoop).toHaveBeenCalledExactlyOnceWith(DAMAGED.name);
  });
});

describe('hearing a kept loop first', () => {
  const hearing = async () => {
    const opened = await openLoops();
    await opened.user.click(button('Hear it'));
    await waitFor(() => {
      expect(button('Hear it')).toHaveAttribute('aria-pressed', 'true');
    });
    opened.deck.stop.mockClear();
    return opened;
  };

  it('plays it by itself, leaves the song alone, and ends with the same button', async () => {
    const { deck, user, session } = await openLoops();
    const before = session.tape.song;
    await user.click(button('Hear it'));
    expect(deck.hearLoop).toHaveBeenCalledExactlyOnceWith(LOOP.name);
    await waitFor(() => {
      expect(status()).toHaveTextContent('Only Microphone plays. It is not in the song');
    });
    expect(session.tape.song).toBe(before);
    expect(session.tape.playing).toBe(false);
    deck.stop.mockClear();
    await user.click(button('Hear it'));
    expect(deck.stop).toHaveBeenCalledOnce();
    expect(status()).toHaveTextContent('The loop has stopped');
    expect(button('Hear it')).toHaveAttribute('aria-pressed', 'false');
  });

  it('stops the song first', async () => {
    const { deck, user, session } = await openLoops();
    await session.commands.play();
    await user.click(button('Hear it'));
    await waitFor(() => {
      expect(session.keeping.isHearing).toBe(true);
    });
    expect(deck.stop).toHaveBeenCalledOnce();
    expect(session.tape.playing).toBe(false);
  });

  it('ends with another page, another loop and one that is kept', async () => {
    const { deck, user, session } = await hearing();
    await user.click(button('Keep 1 Organ'));
    expect(deck.stop).toHaveBeenCalledTimes(1);
    await user.click(button('Hear it'));
    await waitFor(() => {
      expect(session.keeping.isHearing).toBe(true);
    });
    await user.click(screen.getByRole('button', { name: 'Microphone' }));
    expect(deck.stop).toHaveBeenCalledTimes(2);
    await user.click(button('Hear it'));
    await waitFor(() => {
      expect(session.keeping.isHearing).toBe(true);
    });
    await user.click(button('Main'));
    expect(deck.stop).toHaveBeenCalledTimes(3);
    expect(session.keeping.isHearing).toBe(false);
  });

  it('is over when the song changes or plays, and never stops that', async () => {
    const { deck, user, session } = await hearing();
    await user.click(button('Put Microphone in New part'));
    await waitFor(() => {
      expect(session.keeping.isHearing).toBe(false);
    });
    await user.click(button('Hear it'));
    await waitFor(() => {
      expect(session.keeping.isHearing).toBe(true);
    });
    await session.commands.play();
    expect(session.keeping.isHearing).toBe(false);
    await user.click(button('Main'));
    expect(deck.stop).not.toHaveBeenCalled();
  });

  it('waits for a recording', async () => {
    const { deck, session } = await openLoops();
    await session.commands.record();
    await session.keeping.toggleHear();
    expect(deck.hearLoop).not.toHaveBeenCalled();
    expect(status()).toHaveTextContent('Finish the recording first');
  });

  it('says why it does not play, and is off then', async () => {
    const { deck, user, session } = await openLoops();
    deck.hearLoop.mockRejectedValueOnce('its recording is gone');
    await user.click(button('Hear it'));
    await waitFor(() => {
      expect(status()).toHaveTextContent('It does not play: its recording is gone');
    });
    expect(session.keeping.isHearing).toBe(false);
  });

  it('says nothing when something else was done before it could begin', async () => {
    const { deck, session } = await openLoops();
    deck.hearLoop.mockResolvedValueOnce(false);
    const before = session.message;
    await session.keeping.toggleHear();
    expect(session.keeping.isHearing).toBe(false);
    expect(session.message).toBe(before);
  });
});

describe('throwing a kept loop away', () => {
  it('asks first, and does nothing after No', async () => {
    const { deck, user } = await openLoops();
    await user.click(button('Throw away'));
    expect(screen.getByRole('alert')).toHaveTextContent(
      'Throw Microphone away for good? Songs that have it keep it.',
    );
    expect(deck.throwLoop).not.toHaveBeenCalled();
    // Nothing else is there to press by mistake.
    expect(screen.queryByRole('button', { name: /^(Put|Keep) / })).toBeNull();
    await user.click(button('No'));
    expect(screen.queryByRole('alert')).toBeNull();
    expect(deck.throwLoop).not.toHaveBeenCalled();
    expect(button('Put Microphone in New part')).toBeEnabled();
  });

  it('is done after Yes, and the song keeps what it has', async () => {
    const { deck, user, session } = await openLoops();
    await user.click(button('Put Microphone in New part'));
    await waitFor(() => {
      expect(session.tape.song.layers).toHaveLength(2);
    });
    const before = session.tape.song;
    await user.click(button('Throw away'));
    await user.click(button('Yes, throw away'));
    expect(deck.throwLoop).toHaveBeenCalledExactlyOnceWith(LOOP.name);
    await waitFor(() => {
      expect(status()).toHaveTextContent('Microphone is thrown away. Songs that have it keep it');
    });
    expect(screen.getByText(/Nothing is kept yet/)).toBeVisible();
    expect(session.tape.song).toBe(before);
  });

  it('forgets the question with another loop or another page', async () => {
    const { deck, user, session } = await openLoops();
    await user.click(button('Keep 1 Organ'));
    await user.click(button('Throw away'));
    await user.click(screen.getByRole('button', { name: 'Microphone' }));
    expect(screen.queryByRole('alert')).toBeNull();
    await user.click(button('Throw away'));
    await user.click(button('Layers'));
    await user.click(button('Kept loops'));
    expect(screen.queryByRole('alert')).toBeNull();
    await session.keeping.throwAway();
    expect(deck.throwLoop).not.toHaveBeenCalled();
  });

  it('ends what is heard, and is not done twice', async () => {
    const { deck, user, session } = await openLoops();
    await user.click(button('Hear it'));
    await waitFor(() => {
      expect(session.keeping.isHearing).toBe(true);
    });
    await user.click(button('Throw away'));
    await Promise.all([session.keeping.throwAway(), session.keeping.throwAway()]);
    expect(deck.throwLoop).toHaveBeenCalledOnce();
    expect(deck.stop).toHaveBeenCalledOnce();
  });

  it('says why it could not, and the loop is still there', async () => {
    const { deck, user } = await openLoops();
    deck.throwLoop.mockRejectedValueOnce('the file is in use');
    await user.click(button('Throw away'));
    await user.click(button('Yes, throw away'));
    await waitFor(() => {
      expect(status()).toHaveTextContent('Not thrown away: the file is in use');
    });
    expect(button('Put Microphone in New part')).toBeEnabled();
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
    await user.click(button('Put Microphone in New part'));
    expect(deck.putLoop).toHaveBeenCalledExactlyOnceWith(LOOP.name);
    await waitFor(() => {
      expect(status()).toHaveTextContent('Microphone is in New part. Undo takes it out');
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
    await user.click(button('Put Microphone in New part'));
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
    await user.click(button('Put Microphone in New part'));
    await waitFor(() => {
      expect(status()).toHaveTextContent('Not put in: its recording is gone');
    });
    expect(button('Put Microphone in New part')).toBeEnabled();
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
