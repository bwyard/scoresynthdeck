import { screen, waitFor, within } from '@testing-library/svelte';
import type { UserEvent } from '@testing-library/user-event';
import axe from 'axe-core';
import { describe, expect, it } from 'vitest';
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
const VOICE: Layer = { ...NEW_LAYER, sounds: ['Microphone'] };

const openSteps = async (layers: Layer[] = [TUNE]) => {
  const all = await openKnobs(true);
  all.session.calm.toggle('every line');
  const { song } = await all.deck.everything();
  all.deck.start({ ...song, layers });
  await all.user.click(screen.getByRole('button', { name: 'Build' }));
  await all.user.click(screen.getByRole('button', { name: 'Notes' }));
  await screen.findByRole('group', { name: 'Change it' });
  return {
    ...all,
    press: (arrow: Arrow) => {
      all.deck.tapButton(arrow);
    },
  };
};
const line = (name: RegExp | string) => screen.getByRole('button', { name });
const shownNow = () => screen.getByRole('button', { name: /^What to show/ });
const pickShown = async (user: UserEvent, name: string) => {
  await user.click(shownNow());
  await user.click(line(name));
};
const chosen = () =>
  within(screen.getByRole('group', { name: 'Steps' })).getByRole('button', { pressed: true });

describe('two quick presses of Later', () => {
  it('move the same note twice, and leave the others of its chord alone', async () => {
    const chord = [60, 64].map((note) => ({
      at: 0,
      length: 240,
      note,
      loudness: 0.8,
      sound: 'Organ',
      part: 0,
      chance: 100,
    }));
    const { session } = await openSteps([{ ...TUNE, notes: chord }]);
    const { listing, tape } = session;
    listing.goTo(1);
    await Promise.all([listing.move(1), listing.move(1), listing.nudge('note', 1)]);
    expect(tape.song.layers[0]?.notes.map(({ at, note }) => [at, note])).toEqual([
      [0, 60],
      [480, 65],
    ]);
    expect([listing.row.step, listing.row.played?.note]).toEqual([2, 65]);
  });

  it('move a note of the beat twice', async () => {
    const { session } = await openSteps();
    const { listing, tape } = session;
    await tape.edit({ kind: 'step', part: 3, step: 0, note: 35 });
    listing.show({ kind: 'beat', part: 3 });
    await Promise.all([listing.move(1), listing.move(1)]);
    expect(tape.song.steps[3]?.indexOf(35)).toBe(2);
    expect(listing.row.step).toBe(2);
  });
});

describe('the list of steps', () => {
  it('shows every step of a layer, with its notes', async () => {
    await openSteps();
    expect(
      within(screen.getByRole('group', { name: 'Steps' })).getAllByRole('button'),
    ).toHaveLength(32);
    expect(line('Bar 1, step 1, C4, loudness 80, length 1')).toHaveTextContent('Bar 1');
    expect(line('Bar 1, step 3, E4, loudness 50, length 1.7, a bit late')).toBeVisible();
    expect(line('Bar 2, step 1, empty')).toHaveTextContent('Bar 2');
  });

  it('has a word above the loudness and the length, but not for the beat', async () => {
    const { session } = await openSteps();
    const words = () =>
      [...document.querySelectorAll('.headings small')].map((word) => word.textContent);
    expect(words()).toEqual(['Note', 'Loud', 'Long']);
    session.listing.show({ kind: 'beat', part: 3 });
    await waitFor(() => {
      expect(words()).toEqual(['Note']);
    });
  });

  it('is a page of Build, and goes back to the parts', async () => {
    const { user } = await openSteps();
    expect(line('Build')).toHaveAttribute('aria-current', 'page');
    await inMore(user, 'All parts');
    expect(line('Copy')).toBeVisible();
  });

  it('has lines that are thinner than the buttons, so that more of them fit', async () => {
    await openSteps();
    expect(getComputedStyle(line('Bar 2, step 1, empty')).minHeight).toMatch(/^0(px)?$/);
    expect(getComputedStyle(line('Next line')).minHeight).toBe('44px');
  });

  it('has no accessibility mistakes', async () => {
    await openSteps();
    const { violations } = await axe.run(document.body, {
      rules: { 'color-contrast': { enabled: false }, region: { enabled: false } },
    });
    expect(violations.map(({ id }) => id)).toEqual([]);
  });

  it('changes a note with the knobs, and leaves the volume where it is', async () => {
    const { deck, turn, names } = await openSteps();
    expect(names()).toEqual(['Line', 'Note', 'Loudness', 'Length', 'This sound']);
    turn(0, 2);
    await waitFor(() => {
      expect(chosen()).toHaveAccessibleName(/step 3, E4/);
    });
    turn(1, 1);
    turn(1, 1);
    turn(2, 1);
    turn(3, 1);
    const wanted = 'Bar 1, step 3, F#4, loudness 55, length 2, a bit late';
    expect(await screen.findByRole('button', { name: wanted })).toBeVisible();
    const place = { layer: 0, index: 1 };
    expect(deck.edit.mock.calls.map(([change]) => change)).toEqual([
      { kind: 'note', how: { kind: 'pitch', ...place, note: 65 } },
      { kind: 'note', how: { kind: 'pitch', ...place, note: 66 } },
      { kind: 'note', how: { kind: 'loudness', ...place, loudness: 0.55 } },
      { kind: 'note', how: { kind: 'length', ...place, length: 480 } },
    ]);
    turn(4, 1);
    expect(deck.play).toHaveBeenLastCalledWith(expect.objectContaining({ kind: 'volume' }));
  });

  it('has only the knob for the line where there is no note', async () => {
    const { turn, names } = await openSteps();
    turn(0, 1);
    await waitFor(() => {
      expect(names()).toEqual(['Line', 'This sound']);
    });
    expect(screen.getByRole('button', { name: 'Higher note' })).toBeDisabled();
  });

  it('adds and takes away by touch, with the sound that is chosen', async () => {
    const { deck, user } = await openSteps();
    deck.tell('live', { kind: 'noteOn', part: 3, note: 35, velocity: 1 });
    await user.click(line('Bar 1, step 2, empty'));
    expect(deck.edit).not.toHaveBeenCalled();
    await user.click(line('Add B1'));
    expect(deck.edit).toHaveBeenLastCalledWith({
      kind: 'note',
      how: { kind: 'add', layer: 0, at: 240, length: 240, part: 3, note: 35 },
    });
    expect(screen.getByRole('status')).toHaveTextContent('Added B1. Undo takes it away');
    await user.click(line('Lower note'));
    expect(chosen()).toHaveAccessibleName(/step 2, A#1/);
    await user.click(line('Take out'));
    expect(deck.edit).toHaveBeenLastCalledWith({
      kind: 'note',
      how: { kind: 'remove', layer: 0, index: 2 },
    });
    expect(chosen()).toHaveAccessibleName('Bar 1, step 2, empty');
    await user.click(line('Next line'));
    expect(chosen()).toHaveAccessibleName(/step 3/);
    await user.click(line('Line before'));
    expect(chosen()).toHaveAccessibleName(/step 2/);
  });

  it('puts more notes on one step, for a chord', async () => {
    const { deck, user } = await openSteps();
    const play = (note: number) => {
      deck.tell('live', { kind: 'noteOn', part: 3, note, velocity: 1 });
    };
    play(64);
    await user.click(await screen.findByRole('button', { name: 'Add E4' }));
    expect(deck.edit).toHaveBeenLastCalledWith({
      kind: 'note',
      how: { kind: 'add', layer: 0, at: 0, length: 240, part: 3, note: 64 },
    });
    expect(chosen()).toHaveAccessibleName(/step 1, E4/);
    play(67);
    await user.click(await screen.findByRole('button', { name: 'Add G4' }));
    expect(chosen()).toHaveAccessibleName(/step 1, G4/);
    expect(screen.getAllByRole('button', { name: /^Bar 1, step 1, / })).toHaveLength(3);
    await user.click(line('Add G4'));
    expect(deck.edit).toHaveBeenCalledTimes(2);
    expect(screen.getByRole('status')).toHaveTextContent('G4 is here. Play another key');
    await user.click(line('Take out'));
    expect(chosen()).toHaveAccessibleName(/step 1, E4/);
  });

  it('lets a note be heard when somebody goes to it, but not in between what plays', async () => {
    const { deck, user, session } = await openSteps();
    await user.click(line('Bar 1, step 2, empty'));
    expect(deck.hear).not.toHaveBeenCalled();
    await user.click(line(/step 3, E4/));
    expect(deck.hear.mock.calls).toEqual([[{ kind: 'pitch', layer: 0, index: 1, note: 64 }]]);
    await user.click(line(/step 3, E4/));
    expect(deck.hear).toHaveBeenCalledTimes(1);
    expect(deck.edit).not.toHaveBeenCalled();
    await session.commands.play();
    await user.click(line(/step 1, C4/));
    await session.commands.play();
    await session.commands.record();
    await user.click(line(/step 3, E4/));
    expect(deck.hear).toHaveBeenCalledTimes(1);
  });

  it('goes to the first and the last step, and no further', async () => {
    const { turn, user } = await openSteps();
    await user.click(line('Line before'));
    expect(chosen()).toHaveAccessibleName(/^Bar 1, step 1, C4/);
    turn(0, 99);
    await waitFor(() => {
      expect(chosen()).toHaveAccessibleName('Bar 2, step 16, empty');
    });
    await user.click(line('Next line'));
    expect(chosen()).toHaveAccessibleName('Bar 2, step 16, empty');
    await user.click(line('Add C4'));
    expect(chosen()).toHaveAccessibleName(/^Bar 2, step 16, C4/);
  });

  it('jumps to the same step of the next bar and back, and stays in the loop', async () => {
    const later: Note = {
      at: 4320,
      length: 240,
      note: 67,
      loudness: 0.8,
      sound: 'Organ',
      part: 0,
      chance: 100,
    };
    const { deck, user } = await openSteps([{ ...TUNE, notes: [...NOTES, later] }]);
    await user.click(line(/^Bar 1, step 3/));
    deck.hear.mockClear();
    await user.click(line('Next bar'));
    expect(chosen()).toHaveAccessibleName(/^Bar 2, step 3, G4/);
    expect(deck.hear).toHaveBeenCalledOnce();
    await user.click(line('Next bar'));
    expect(chosen()).toHaveAccessibleName(/^Bar 2, step 3/);
    await user.click(line('Bar before'));
    expect(chosen()).toHaveAccessibleName(/^Bar 1, step 3/);
    await user.click(line('Bar before'));
    expect(chosen()).toHaveAccessibleName(/^Bar 1, step 3/);
    expect(deck.edit).not.toHaveBeenCalled();
  });

  it('has no other bar to jump to in the beat', async () => {
    const { session } = await openSteps();
    session.listing.show({ kind: 'beat', part: 3 });
    await waitFor(() => {
      expect(line('Next bar')).toBeDisabled();
    });
    expect(line('Bar before')).toBeDisabled();
  });

  it('shows what Undo brings back', async () => {
    const { deck, user, session } = await openSteps();
    const { song } = session.tape;
    await user.click(line('Take out'));
    expect(chosen()).toHaveAccessibleName('Bar 1, step 1, empty');
    deck.undo.mockResolvedValueOnce({ parts: [], song });
    await session.commands.undo();
    await waitFor(() => {
      expect(chosen()).toHaveAccessibleName(/^Bar 1, step 1, C4/);
    });
    expect(screen.getAllByRole('status')[0]).toHaveTextContent('Undone');
  });

  it('moves a note to another step, one at a time, and not out of the loop', async () => {
    const { deck, user } = await openSteps();
    await user.click(line('Earlier'));
    expect(deck.edit).not.toHaveBeenCalled();
    await user.click(line('Later'));
    await user.click(line('Later'));
    expect(deck.edit.mock.calls).toEqual([
      [{ kind: 'note', how: { kind: 'move', layer: 0, index: 0, at: 240 } }],
      [{ kind: 'note', how: { kind: 'move', layer: 0, index: 0, at: 480 } }],
    ]);
    expect(chosen()).toHaveAccessibleName(/^Bar 1, step 3, C4/);
    await user.click(line('Bar 1, step 1, empty'));
    expect(line('Later')).toBeDisabled();
  });

  it('puts a late note right on its step', async () => {
    const { deck, user } = await openSteps();
    expect(screen.queryByRole('button', { name: /^Put on step/ })).toBeNull();
    await user.click(line(/step 3, E4/));
    await user.click(line('Put on step 3'));
    expect(deck.edit).toHaveBeenLastCalledWith({
      kind: 'note',
      how: { kind: 'move', layer: 0, index: 1, at: 480 },
    });
    expect(chosen()).toHaveAccessibleName('Bar 1, step 3, E4, loudness 50, length 1.7');
    expect(screen.queryByRole('button', { name: /^Put on step/ })).toBeNull();
  });

  it('puts a note that is early for the first step on it, over the end of the loop', async () => {
    const early: Note = {
      at: 7600,
      length: 240,
      note: 60,
      loudness: 0.8,
      sound: 'Organ',
      part: 0,
      chance: 100,
    };
    const { user } = await openSteps([{ ...TUNE, notes: [early] }]);
    await user.click(line(/^Bar 2, step 16, C4/));
    await user.click(line('Put on step 1'));
    expect(chosen()).toHaveAccessibleName('Bar 1, step 1, C4, loudness 80, length 1');
  });

  it('moves a note of the beat, but not over another one', async () => {
    const { deck, user } = await openSteps([]);
    await user.click(line('Add C4'));
    await user.click(line('Later'));
    const part = 0;
    expect(deck.edit).toHaveBeenLastCalledWith({
      kind: 'note',
      how: { kind: 'moveStep', part, from: 0, to: 1 },
    });
    expect(chosen()).toHaveAccessibleName('Bar 1, step 2, C4');
    await user.click(line('Bar 1, step 1, empty'));
    await user.click(line('Add C4'));
    await user.click(line('Later'));
    expect(screen.getByRole('status')).toHaveTextContent('Step 2 has a note already');
    expect(deck.edit).toHaveBeenCalledTimes(3);
  });

  it('writes a tune from nothing, in a new layer', async () => {
    const { deck, session, user } = await openSteps([]);
    await inMore(user, 'New layer');
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'newLayer' });
    expect(shownNow()).toHaveTextContent('1 Empty');
    expect(screen.getByRole('status')).toHaveTextContent('Play a key, then press Add');
    expect(chosen()).toHaveAccessibleName('Bar 1, step 1, empty');
    deck.tell('live', { kind: 'noteOn', part: 3, note: 35, velocity: 1 });
    await user.click(await screen.findByRole('button', { name: 'Add B1' }));
    expect(deck.edit).toHaveBeenLastCalledWith({
      kind: 'note',
      how: { kind: 'add', layer: 0, at: 0, length: 240, part: 3, note: 35 },
    });
    // The note goes first, and then the layer.
    await session.commands.undo();
    await waitFor(() => {
      expect(chosen()).toHaveAccessibleName('Bar 1, step 1, empty');
    });
    expect(shownNow()).toHaveTextContent('1 Empty');
    await session.commands.undo();
    await waitFor(() => {
      expect(shownNow()).toHaveTextContent('Beat of pad 3, Kick B1');
    });
  });

  it('opens the new layer when there are others, and none while it records', async () => {
    const { deck, session, user } = await openSteps([TUNE, VOICE]);
    await inMore(user, 'New layer');
    expect(shownNow()).toHaveTextContent('3 Empty');
    await session.commands.record();
    await inMore(user, 'New layer');
    expect(deck.edit).toHaveBeenCalledTimes(1);
    expect(screen.getByRole('status')).toHaveTextContent('Finish the recording first');
  });

  it('says which sound the first note of an empty layer gets', async () => {
    await openSteps([{ ...TUNE, sounds: [], notes: [] }]);
    expect(screen.getByText('A note here gets Classic synth')).toBeVisible();
  });

  it('adds the first note to an empty layer', async () => {
    const { user } = await openSteps([{ ...TUNE, sounds: [], notes: [] }]);
    expect(shownNow()).toHaveTextContent('1 Empty');
    await user.click(line('Add C4'));
    expect(chosen()).toHaveAccessibleName(/^Bar 1, step 1, C4/);
  });

  it('adds and takes away with OK, and twice quickly is on and off', async () => {
    const { deck, press } = await openSteps();
    line('Bar 1, step 2, empty').focus();
    press('ok');
    await waitFor(() => {
      expect(chosen()).toHaveAccessibleName(/step 2, C4/);
    });
    press('ok');
    press('ok');
    await waitFor(() => {
      expect(deck.edit).toHaveBeenCalledTimes(3);
    });
    expect(deck.edit.mock.calls.map(([change]) => 'how' in change && change.how.kind)).toEqual([
      'add',
      'remove',
      'add',
    ]);
    expect(chosen()).toHaveFocus();
  });

  it('changes the line it was turned on, also when the first knob is quicker', async () => {
    const { turn } = await openSteps();
    turn(1, 1);
    turn(1, 1);
    turn(0, 2);
    expect(await screen.findByRole('button', { name: /step 1, D4/ })).toBeVisible();
    expect(chosen()).toHaveAccessibleName(/step 3, E4/);
  });

  it('changes nothing while it records, and says why', async () => {
    const { deck, turn, session, user } = await openSteps();
    await session.commands.record();
    turn(1, 1);
    expect(await screen.findByText('Finish the recording first')).toBeVisible();
    await user.click(line('Take out'));
    expect(deck.edit).not.toHaveBeenCalled();
    turn(0, 1);
    await waitFor(() => {
      expect(chosen()).toHaveAccessibleName(/step 2/);
    });
  });

  it('says so when a layer has no notes to change', async () => {
    const { user, names } = await openSteps([TUNE, VOICE]);
    await pickShown(user, '2 Microphone');
    expect(screen.getByText(/It has no notes to change/)).toBeVisible();
    expect(screen.queryByRole('group', { name: 'Steps' })).toBeNull();
    expect(names()).toEqual(['This sound']);
  });

  it('shows the beat of a sound, where only the note can be changed', async () => {
    const { deck, turn, names, user } = await openSteps([]);
    deck.tell('live', { kind: 'noteOn', part: 3, note: 35, velocity: 1 });
    await waitFor(() => {
      expect(shownNow()).toHaveTextContent('Beat of pad 3, Kick B1');
    });
    await user.click(line('Add B1'));
    expect(deck.edit).toHaveBeenLastCalledWith({
      kind: 'note',
      how: { kind: 'step', part: 3, step: 0, note: 35 },
    });
    expect(names()).toEqual(['Line', 'Note', 'This sound']);
    turn(1, 2);
    expect(await screen.findByRole('button', { name: 'Bar 1, step 1, C#2' })).toBeVisible();
    expect(screen.queryByRole('button', { name: /^Add/ })).toBeNull();
    await user.click(line('Take out'));
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'step', part: 3, step: 0, note: null });
  });

  it('marks what plays, and follows it until somebody chooses a line', async () => {
    const { deck, session, turn } = await openSteps();
    expect(session.listing.isFollowing).toBe(false);
    await session.commands.play();
    deck.tell('step', 2);
    await waitFor(() => {
      expect(line(/step 3, E4/)).toHaveClass('now');
    });
    expect(session.listing.isFollowing).toBe(true);
    turn(0, 1);
    expect(session.listing.isFollowing).toBe(false);
    await session.commands.play();
    await session.commands.play();
    expect(session.listing.isFollowing).toBe(true);
  });
});
