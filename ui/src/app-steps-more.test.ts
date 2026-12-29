import { screen, waitFor, within } from '@testing-library/svelte';
import type { UserEvent } from '@testing-library/user-event';
import axe from 'axe-core';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { Arrow } from './steer';
import { NEW_LAYER } from './test/fake-deck';
import { inMore } from './test/app';
import { openKnobs } from './test/open-knobs';
import type { Layer } from './types/Layer';
import type { Note } from './types/Note';

const NOTES: Note[] = [
  { at: 0, length: 240, note: 60, loudness: 0.8, sound: 'Organ', part: 0, chance: 100 },
  { at: 540, length: 400, note: 64, loudness: 0.5, sound: 'Organ', part: 0, chance: 100 },
];
const TUNE: Layer = { ...NEW_LAYER, sounds: ['Organ'], notes: NOTES };
const EMPTY: Layer = NEW_LAYER;
const VOICE: Layer = { ...NEW_LAYER, sounds: ['Microphone'] };
const FIRST = { kind: 'layer', layer: 0 } as const;

const line = (name: RegExp | string) => screen.getByRole('button', { name });
const shownNow = () => screen.getByRole('button', { name: /^What to show/ });
const pickShown = async (user: UserEvent, name: string) => {
  await user.click(shownNow());
  await user.click(line(name));
};
const chosen = () =>
  within(screen.getByRole('group', { name: 'Steps' }))
    .getAllByRole('button')
    .find((one) => one.getAttribute('aria-pressed') === 'true');

const openMore = async (layers: Layer[] = [TUNE], isDeck = true) => {
  const all = await openKnobs(isDeck);
  all.session.calm.toggle('every line');
  const { song } = await all.deck.everything();
  all.deck.start({ ...song, layers });
  await all.user.click(line('Build'));
  await all.user.click(line('Notes'));
  await all.user.click(line('More'));
  let now = 1000;
  vi.spyOn(performance, 'now').mockImplementation(() => now);
  const { deck, session, user } = all;
  return {
    ...all,
    status: () => screen.getAllByRole('status')[0],
    press: (arrow: Arrow) => {
      deck.tapButton(arrow);
    },
    /** Presses a key or a pad, some time after the last one. */
    play: async (note: number, { part = 0, after = 500, velocity = 0.7 } = {}) => {
      now += after;
      deck.tell('live', { kind: 'noteOn', part, note, velocity });
      deck.tell('live', { kind: 'noteOff', part, note });
      await new Promise((resolve) => setTimeout(resolve));
    },
    notes: (layer = 0) =>
      session.tape.song.layers[layer]?.notes.map(({ at, note }) => [at, note]) ?? [],
    pickTo: async (from: RegExp, to: RegExp) => {
      await user.click(line(from));
      await user.click(line('Pick lines'));
      await user.click(line(to));
    },
  };
};

afterEach(() => {
  vi.restoreAllMocks();
});

describe('writing with the keys', () => {
  it('writes every key on the next step, with how hard it was pressed', async () => {
    const { deck, user, play, notes, status } = await openMore([EMPTY]);
    await play(60);
    expect(deck.edit).not.toHaveBeenCalled();
    await user.click(line('Keys write'));
    await play(60);
    await play(35, { part: 3, velocity: 0.3 });
    expect(deck.edit.mock.calls.map(([change]) => change)).toEqual([
      {
        kind: 'note',
        how: { kind: 'write', layer: 0, at: 0, length: 240, part: 0, note: 60, loudness: 0.7 },
      },
      {
        kind: 'note',
        how: { kind: 'write', layer: 0, at: 240, length: 240, part: 3, note: 35, loudness: 0.3 },
      },
    ]);
    expect(notes()).toHaveLength(2);
    expect(status()).toHaveTextContent('Wrote B1. Undo takes it away');
    expect(chosen()).toHaveAccessibleName('Bar 1, step 3, empty');
    expect(shownNow()).toHaveTextContent('1 Organ');
  });

  it('puts keys that are pressed together on one step', async () => {
    const { user, play, notes } = await openMore([EMPTY]);
    await user.click(line('Keys write'));
    await play(60);
    await play(64, { after: 20 });
    await play(67, { after: 20 });
    await play(72);
    expect(notes()).toEqual([
      [0, 60],
      [0, 64],
      [0, 67],
      [240, 72],
    ]);
  });

  it('goes on by as many steps as somebody chose, or stays', async () => {
    const { user, play, notes, turn } = await openMore([EMPTY]);
    await user.click(line('Keys write'));
    await user.click(line('Go on by more'));
    await play(60);
    await play(62);
    turn(1, -9);
    await play(64);
    await play(65);
    expect(notes()).toEqual([
      [0, 60],
      [480, 62],
      [960, 64],
      [960, 65],
    ]);
    expect(chosen()).toHaveAccessibleName(/^Bar 1, step 5\b/);
  });

  it('begins again after the last step, and does not write the same note twice', async () => {
    const { user, play, notes, turn, status } = await openMore();
    await user.click(line('Keys write'));
    turn(0, 99);
    await play(72);
    expect(status()).toHaveTextContent('Now the list begins again');
    await play(60);
    expect(status()).toHaveTextContent('C4 is here already');
    expect(notes()).toEqual([
      [0, 60],
      [540, 64],
      [7440, 72],
    ]);
  });

  it('goes back to the step of a note that Undo takes away', async () => {
    const { deck, user, play, session } = await openMore([EMPTY]);
    const before = session.tape.song;
    await user.click(line('Keys write'));
    await play(60);
    const one = session.tape.song;
    await play(62);
    deck.undo.mockImplementationOnce(() => Promise.resolve({ parts: [], song: { ...one } }));
    await session.commands.undo();
    await waitFor(() => {
      expect(chosen()).toHaveAccessibleName('Bar 1, step 2, empty');
    });
    deck.undo.mockImplementationOnce(() => Promise.resolve({ parts: [], song: { ...before } }));
    await session.commands.undo();
    await waitFor(() => {
      expect(chosen()).toHaveAccessibleName('Bar 1, step 1, empty');
    });
  });

  it('stays where it is when Undo takes back something else', async () => {
    const { user, play, session } = await openMore();
    await user.click(line('Keys write'));
    await play(72);
    await session.tape.edit({ kind: 'newLayer' });
    await session.commands.undo();
    expect(session.listing.row.step).toBe(1);
  });

  it('writes into the beat with the sound that is shown, and a pad opens its own', async () => {
    const { deck, user, session, play } = await openMore([]);
    session.listing.show({ kind: 'beat', part: 3 });
    await user.click(await screen.findByRole('button', { name: 'Keys write' }));
    await waitFor(() => {
      expect(deck.keysPlay).toHaveBeenLastCalledWith(3);
    });
    await play(40, { part: 3 });
    await play(36, { part: 5 });
    expect(deck.edit.mock.calls.map(([change]) => change)).toEqual([
      { kind: 'step', part: 3, step: 0, note: 40 },
      { kind: 'step', part: 5, step: 1, note: 36 },
    ]);
    expect(shownNow()).toHaveTextContent(/^Beat of pad 5/);
    await user.click(line('Keys write'));
    await waitFor(() => {
      expect(deck.keysPlay).toHaveBeenLastCalledWith(0);
    });
  });

  it('ends when another page opens', async () => {
    const { deck, user, play, session } = await openMore();
    await user.click(line('Keys write'));
    await user.click(line('Main'));
    await play(72);
    expect(deck.edit).not.toHaveBeenCalled();
    expect(session.listing.writing.isOn).toBe(false);
  });

  it('writes nothing while it records, and no sound that is only tried', async () => {
    const { deck, user, session, play, status } = await openMore();
    await user.click(line('Keys write'));
    await session.commands.nextSound();
    expect(deck.play).toHaveBeenCalledWith(expect.objectContaining({ kind: 'noteOn' }));
    expect(deck.edit).not.toHaveBeenCalled();
    await session.commands.record();
    await play(72);
    expect(deck.edit).not.toHaveBeenCalled();
    expect(status()).toHaveTextContent('Finish the recording first');
  });

  it('does not write an arpeggio, and says so', async () => {
    const { deck, user, session, play, status } = await openMore();
    await user.click(line('Keys write'));
    const { song } = session.tape;
    deck.start({ ...song, easy: { ...song.easy, arpeggio: 'up' } });
    await play(72);
    expect(deck.edit).not.toHaveBeenCalled();
    expect(status()).toHaveTextContent('Turn off the arpeggio first');
    await user.click(line('Keys write'));
    await user.click(line('Keys write'));
    expect(line('Keys write')).toHaveAttribute('aria-pressed', 'false');
  });

  it('writes nothing into a voice', async () => {
    const { deck, user, session, play } = await openMore([TUNE, VOICE]);
    await user.click(line('Keys write'));
    session.listing.show({ kind: 'layer', layer: 1 });
    await play(72);
    expect(deck.edit).not.toHaveBeenCalled();
  });
});

describe('playing from the list', () => {
  it('begins at the line somebody is at, and follows again', async () => {
    const { deck, user, session } = await openMore();
    await user.click(line('Bar 2, step 2, empty'));
    await user.click(line('Play from here'));
    expect(deck.runFrom).toHaveBeenLastCalledWith(4080, null);
    expect(session.tape.playing).toBe(true);
    expect(session.listing.isFollowing).toBe(true);
    await session.commands.play();
    expect(deck.stop).toHaveBeenCalled();
  });

  it('plays the part or the whole song, from this step in this place', async () => {
    const { deck, user, session } = await openMore();
    expect(screen.queryByRole('button', { name: 'This part' })).toBeNull();
    await session.tape.arrange({ kind: 'copy' });
    await user.click(await screen.findByRole('button', { name: 'This part' }));
    expect(line('This part')).toHaveAttribute('aria-pressed', 'false');
    await user.click(line('Bar 1, step 5, empty'));
    await user.click(line('Play from here'));
    expect(deck.runFrom).toHaveBeenLastCalledWith(960, 1);
    await user.click(line('This part'));
    await user.click(line('Play from here'));
    expect(deck.runFrom).toHaveBeenLastCalledWith(960, null);
  });

  it('lets only this layer be heard, and goes along to another one', async () => {
    const { deck, user, session } = await openMore([TUNE, EMPTY]);
    await user.click(line('Only this layer'));
    await waitFor(() => {
      expect(deck.playOnly).toHaveBeenLastCalledWith(FIRST);
    });
    session.listing.show({ kind: 'beat', part: 3 });
    await waitFor(() => {
      expect(deck.playOnly).toHaveBeenLastCalledWith({ kind: 'beat', part: 3 });
    });
    await user.click(line('Only this beat'));
    await waitFor(() => {
      expect(deck.playOnly).toHaveBeenLastCalledWith(null);
    });
    expect(deck.playOnly).toHaveBeenCalledTimes(3);
  });

  it.each([
    ['another page opens', 'back'],
    ['something is recorded', 'record'],
  ] as const)('lets everything be heard again when %s', async (_, command) => {
    const { deck, user, session } = await openMore();
    await user.click(line('Only this layer'));
    await session.commands[command]();
    await waitFor(() => {
      expect(deck.playOnly).toHaveBeenLastCalledWith(null);
    });
  });

  it.each([
    ['Record', /^Record/],
    ['Microphone', /^Microphone/],
  ])('lets everything be heard again when %s below the screen is clicked', async (_, name) => {
    const { deck, user } = await openMore([TUNE], false);
    await user.click(line('Only this layer'));
    await user.click(line(name));
    await waitFor(() => {
      expect(deck.playOnly).toHaveBeenLastCalledWith(null);
    });
  });

  it('plays only the part when only one layer of it is heard', async () => {
    const { user, session } = await openMore();
    await session.tape.arrange({ kind: 'copy' });
    await session.tape.play('whole');
    await user.click(line('Only this layer'));
    expect(session.tape.isWhole).toBe(false);
    expect(line('Only this layer')).toHaveAttribute('aria-pressed', 'true');
    await user.click(line('This part'));
    expect(line('Only this layer')).toHaveAttribute('aria-pressed', 'false');
  });

  it('does not begin while it records', async () => {
    const { deck, user, session } = await openMore();
    await session.commands.record();
    await user.click(line('Play from here'));
    await user.click(line('Only this layer'));
    expect(deck.runFrom).not.toHaveBeenCalled();
    expect(deck.playOnly).not.toHaveBeenCalled();
  });
});

describe('picking lines', () => {
  it('copies them to another layer, and a late note stays late', async () => {
    const { deck, user, pickTo, notes, status, session } = await openMore([TUNE, EMPTY]);
    await pickTo(/^Bar 1, step 3\b/, /^Bar 1, step 1, C4/);
    expect(screen.getAllByRole('button', { name: /, picked$/ })).toHaveLength(3);
    await user.click(line('Copy'));
    expect(deck.copy).toHaveBeenLastCalledWith({ track: FIRST, from: 0, to: 720 });
    expect(status()).toHaveTextContent('Copied 2 notes. Paste puts them in');
    await user.click(line('Close'));
    await pickShown(user, '2 Empty');
    await user.click(line('Bar 1, step 5, empty'));
    await user.click(line('More'));
    await user.click(line('Paste'));
    await user.click(line('Paste'));
    expect(notes(1)).toEqual([
      [960, 60],
      [1500, 64],
      [1680, 60],
      [2220, 64],
    ]);
    expect(notes(0)).toHaveLength(2);
    expect(session.listing.row.step).toBe(10);
  });

  /** Something that is over only when `go` is called. */
  const wait = () => {
    let go: () => void = () => undefined;
    const isOver = new Promise<void>((done) => {
      go = done;
    });
    return {
      isOver,
      go: () => {
        go();
      },
    };
  };

  it.each(['Copy', 'Cut'])('stays where somebody went while the deck did %s', async (name) => {
    const { deck, user, pickTo, notes, session, status } = await openMore();
    await pickTo(/^Bar 1, step 1\b/, /^Bar 1, step 3\b/);
    const { isOver, go } = wait();
    const copy = deck.copy.getMockImplementation();
    deck.copy.mockImplementationOnce(async (span) => {
      await isOver;
      return copy?.(span) ?? 0;
    });
    await user.click(line(name));
    await user.click(line(/^Bar 1, step 11\b/));
    go();
    await user.click(await screen.findByRole('button', { name: 'Paste' }));
    expect(deck.copy).toHaveBeenLastCalledWith({ track: FIRST, from: 0, to: 720 });
    await waitFor(() => {
      expect(status()).toHaveTextContent('Pasted 2 notes');
    });
    expect(notes()).toEqual([
      ...(name === 'Copy'
        ? [
            [0, 60],
            [540, 64],
          ]
        : []),
      [2400, 60],
      [2940, 64],
    ]);
    expect(session.listing.row.step).toBe(13);
  });

  it('stays where somebody went while the deck pasted', async () => {
    const { deck, user, pickTo, session, status } = await openMore();
    await pickTo(/^Bar 1, step 1\b/, /^Bar 1, step 3\b/);
    await user.click(line('Copy'));
    await user.click(line(/^Bar 1, step 11\b/));
    const { isOver, go } = wait();
    const paste = deck.paste.getMockImplementation();
    deck.paste.mockImplementationOnce(async (track, at) => {
      await isOver;
      return paste?.(track, at) ?? session.tape.song;
    });
    await user.click(line('Paste'));
    await user.click(line(/^Bar 1, step 6\b/));
    go();
    await waitFor(() => {
      expect(status()).toHaveTextContent('Pasted 2 notes');
    });
    expect(session.listing.row.step).toBe(5);
  });

  it('cuts them, and keeps them for another part', async () => {
    const { user, session, notes, status } = await openMore();
    await user.click(line('Pick lines'));
    await user.click(line('Pick all'));
    await user.click(line('Cut'));
    expect(notes()).toEqual([]);
    expect(status()).toHaveTextContent('Cut 2 notes');
    await inMore(user, 'All parts');
    await user.click(line('Copy'));
    await user.click(line('Notes'));
    await user.click(line('More'));
    await user.click(line('Paste'));
    expect(session.tape.song.open).toBe(1);
    expect(notes()).toHaveLength(2);
  });

  it('says what did not fit, and when there is nothing to copy or paste', async () => {
    const { deck, user, pickTo, status } = await openMore();
    await user.click(line('Paste'));
    expect(status()).toHaveTextContent('Copy some lines first');
    await pickTo(/^Bar 1, step 5\b/, /^Bar 1, step 6\b/);
    await user.click(line('Copy'));
    expect(status()).toHaveTextContent('There are no notes in these lines');
    await user.click(line('Cut'));
    expect(deck.edit).not.toHaveBeenCalled();
    await user.click(line('Close'));
    await user.click(line('More'));
    await pickTo(/^Bar 1, step 1\b/, /^Bar 1, step 3\b/);
    await user.click(line('Copy'));
    await user.click(line('Paste'));
    expect(status()).toHaveTextContent('Nothing new fits here');
    await user.click(line('Bar 2, step 15, empty'));
    await user.click(line('Paste'));
    expect(status()).toHaveTextContent('Pasted 1 of 2. The rest does not fit');
  });

  it('turns all of them together, by touch and with the knobs', async () => {
    const { deck, user, pickTo, turn, names, notes, session } = await openMore();
    await pickTo(/^Bar 1, step 1\b/, /^Bar 1, step 3\b/);
    expect(names()).toEqual(['Line', 'Lowest', 'Loudest', 'Every', 'This sound']);
    await user.click(line('All higher'));
    turn(1, 11);
    turn(2, -1);
    await user.click(line('All louder'));
    const span = { track: FIRST, from: 0, to: 720 };
    await waitFor(() => {
      expect(deck.edit).toHaveBeenCalledTimes(4);
    });
    const by = deck.edit.mock.calls.map(([change]) => {
      if (change.kind !== 'notes' || !('by' in change.how)) return undefined;
      expect(change.how.span).toEqual(span);
      return [change.how.kind, Math.round(change.how.by * 100)];
    });
    expect(by).toEqual([
      ['higher', 100],
      ['higher', 1100],
      ['louder', -5],
      ['louder', 5],
    ]);
    expect(notes()).toEqual([
      [0, 72],
      [540, 76],
    ]);
    session.turnTo(1, 60.5 / 128);
    await waitFor(() => {
      expect(notes()[0]).toEqual([0, 60]);
    });
  });

  it('says when a note can go no further', async () => {
    const { deck, user, pickTo, status, session } = await openMore();
    await pickTo(/^Bar 1, step 1\b/, /^Bar 1, step 3\b/);
    deck.edit.mockImplementationOnce(() => Promise.resolve({ ...session.tape.song }));
    await user.click(line('All higher'));
    expect(status()).toHaveTextContent('One of these notes can go no further');
  });

  it('fills every so many steps with the last key', async () => {
    const { user, pickTo, turn, notes, status } = await openMore([EMPTY]);
    await pickTo(/^Bar 1, step 1\b/, /^Bar 1, step 16\b/);
    await user.click(line('Fill with C4'));
    expect(notes().map(([at]) => at)).toEqual([0, 960, 1920, 2880]);
    expect(status()).toHaveTextContent('Added C4 4 times');
    await user.click(line('Fill with C4'));
    expect(status()).toHaveTextContent('Nothing new fits here');
    await user.click(line('Fill more often'));
    turn(3, -9);
    expect(await screen.findByText('step')).toBeVisible();
    await user.click(line('Fill with C4'));
    expect(notes()).toHaveLength(16);
    turn(3, 99);
    expect(await screen.findByText('16 steps')).toBeVisible();
  });

  it('has notes without loudness in the beat', async () => {
    const { deck, user, session, names } = await openMore([]);
    session.listing.show({ kind: 'beat', part: 3 });
    await user.click(await screen.findByRole('button', { name: 'Pick lines' }));
    await user.click(line('Bar 1, step 9, empty'));
    expect(names()).toEqual(['Line', 'Every', 'This sound']);
    await user.click(line('Fill with B1'));
    expect(names()).toEqual(['Line', 'Lowest', 'Every', 'This sound']);
    expect(line('All louder')).toBeDisabled();
    expect(deck.edit).toHaveBeenLastCalledWith({
      kind: 'notes',
      how: {
        kind: 'fill',
        span: { track: { kind: 'beat', part: 3 }, from: 0, to: 2160 },
        every: 960,
        length: 240,
        part: 3,
        note: 35,
      },
    });
  });

  it('works with the arrows and OK, and OK takes no line away', async () => {
    const { deck, press, session } = await openMore();
    line('Pick lines').focus();
    press('ok');
    await waitFor(() => {
      expect(chosen()).toHaveFocus();
    });
    line('Bar 1, step 2, empty').focus();
    press('ok');
    expect(deck.edit).not.toHaveBeenCalled();
    expect(session.listing.picking.has(0) && session.listing.picking.has(1)).toBe(true);
    await waitFor(() => {
      expect(line('Copy')).toBeVisible();
    });
    line('Copy').focus();
    press('ok');
    await waitFor(() => {
      expect(line('Paste')).toBeVisible();
    });
    await waitFor(() => {
      expect(line('Close')).toHaveFocus();
    });
  });

  it('changes nothing while it records', async () => {
    const { deck, user, session, pickTo, status } = await openMore();
    await pickTo(/^Bar 1, step 1\b/, /^Bar 1, step 3\b/);
    await session.commands.record();
    await user.click(line('Cut'));
    await user.click(line('Fill with C4'));
    await user.click(line('All higher'));
    expect(deck.copy).not.toHaveBeenCalled();
    expect(deck.edit).not.toHaveBeenCalled();
    expect(status()).toHaveTextContent('Finish the recording first');
  });

  it('has no accessibility mistakes, in any of its panels', async () => {
    const { user } = await openMore();
    const mistakes = async () => {
      const { violations } = await axe.run(document.body, {
        rules: { 'color-contrast': { enabled: false }, region: { enabled: false } },
      });
      return violations.map(({ id }) => id);
    };
    expect(await mistakes()).toEqual([]);
    await user.click(line('Pick lines'));
    expect(await mistakes()).toEqual([]);
  });
});

describe('finer and coarser steps', () => {
  it('shows more or fewer of them and changes no note', async () => {
    const { deck, user, status, session } = await openMore();
    const { song } = session.tape;
    await user.click(line(/^Bar 1, step 3, E4/));
    await user.click(line('Longer steps'));
    expect(chosen()).toHaveAccessibleName('Bar 1, step 2, E4, loudness 50, length 1.3, very late');
    expect(status()).toHaveTextContent('Every note stays where it is');
    expect(
      within(screen.getByRole('group', { name: 'Steps' })).getAllByRole('button'),
    ).toHaveLength(24);
    await user.click(line('Longer steps'));
    await user.click(line('Longer steps'));
    await user.click(line('Longer steps'));
    expect(chosen()).toHaveAccessibleName(/^Bar 1, step 1, E4, .*very late$/);
    expect(screen.getAllByRole('button', { name: /^Bar \d, step/ })).toHaveLength(9);
    expect(deck.edit).not.toHaveBeenCalled();
    expect(session.tape.song).toBe(song);
  });

  it('writes, moves and stretches by the steps that are shown', async () => {
    const { user, turn, play, session } = await openMore([EMPTY]);
    turn(2, -1);
    await user.click(line('Keys write'));
    await play(60);
    await play(62);
    await play(64);
    await user.click(line('Close'));
    await user.click(line(/^Bar 1, step 2, D4/));
    await user.click(line('Later'));
    await user.click(line('Longer'));
    const notes = session.tape.song.layers[0]?.notes.map(({ at, length }) => [at, length]);
    expect(notes).toEqual([
      [0, 320],
      [640, 640],
      [640, 320],
    ]);
    await user.click(line('Next bar'));
    expect(chosen()).toHaveAccessibleName('Bar 2, step 3, empty');
  });

  it('goes with the knob too, as far as there are steps', async () => {
    const { turn, session, names } = await openMore();
    expect(names()).toEqual(['Line', 'Go on by', 'Steps', 'This sound']);
    turn(2, 99);
    expect(session.listing.gridText).toBe('64th');
    expect(session.listing.rows).toHaveLength(128);
    session.turnTo(2, 0);
    session.turnTo(1, 1);
    expect(session.listing.gridText).toBe('Quarter');
    expect(session.listing.writing.by).toBe(16);
  });

  it('is the same in the beat, which has one bar', async () => {
    const { user, session, names } = await openMore([]);
    session.listing.show({ kind: 'beat', part: 3 });
    await user.click(await screen.findByRole('button', { name: 'Shorter steps' }));
    expect(session.listing.gridText).toBe('16th Triplet');
    expect(session.listing.rows).toHaveLength(24);
    expect(names()).toEqual(['Line', 'Go on by', 'Steps', 'This sound']);
  });
});
