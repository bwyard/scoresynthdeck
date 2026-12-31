import { screen, within } from '@testing-library/svelte';
import axe from 'axe-core';
import { describe, expect, it, vi } from 'vitest';
import { beatOf, beatSteps, stepText } from './hits';
import { beatRows, layerRows } from './listing';
import { rowText } from './listing-text';
import { nextIn } from './note-knobs';
import type { Arrow } from './steer';
import { NEW_LAYER } from './test/fake-deck';
import { openNotes, openSteps } from './test/app';
import { openKnobs } from './test/open-knobs';
import type { Layer } from './types/Layer';
import type { Note } from './types/Note';
import type { Song } from './types/Song';

const note = (at: number, more: Partial<Note> = {}): Note => ({
  at,
  length: 240,
  note: 60,
  loudness: 0.8,
  sound: 'Organ',
  part: 0,
  chance: 100,
  ...more,
});
const TUNE: Layer = { ...NEW_LAYER, sounds: ['Organ'], notes: [note(0), note(480)] };
const hit = (how: object) => ({ kind: 'note', how });

const line = (name: RegExp | string) => screen.getByRole('button', { name });
const group = (name: string) => screen.getByRole('group', { name });
const sound = () => screen.getByRole('combobox', { name: 'Sound of this note' });

const openExtras = async (more: Partial<Song> = {}) => {
  const all = await openKnobs(true);
  const { song } = await all.deck.everything();
  all.deck.start({ ...song, layers: [TUNE], ...more });
  await all.user.click(line('Build'));
  await openNotes(all.user);
  const { deck, session, user } = all;
  await user.click(line('More'));
  await user.click(line('Extras'));
  return {
    ...all,
    changes: () => deck.edit.mock.calls.map(([change]) => change),
    notes: () => session.tape.song.layers[0]?.notes ?? [],
    press: (arrow: Arrow) => {
      deck.tell('control', { kind: 'press', button: arrow });
      deck.tell('control', { kind: 'release', button: arrow });
    },
  };
};

/** With a step of pad 3 in the beat. */
const openBeat = async () => {
  const all = await openExtras();
  await all.session.tape.edit({ kind: 'step', part: 3, step: 0, note: 35 });
  await all.user.click(line(/^What to show/));
  await all.user.click(line(/^Beat of pad 3/));
  all.deck.edit.mockClear();
  return all;
};

describe('how often a note plays', () => {
  it('is turned with a finger, and stops at both ends', async () => {
    const { changes, user, notes } = await openExtras();
    expect(group('Chance')).toHaveTextContent('100%');
    await user.click(line('Plays more often'));
    expect(changes()).toEqual([]);
    await user.click(line('Plays less often'));
    await user.click(line('Plays less often'));
    expect(changes()).toEqual([
      hit({ kind: 'chance', layer: 0, index: 0, chance: 90 }),
      hit({ kind: 'chance', layer: 0, index: 0, chance: 75 }),
    ]);
    expect(group('Chance')).toHaveTextContent('75%');
    expect(line('Bar 1, step 1, C4, loudness 80, length 1, plays 75%')).toHaveTextContent('75%');
    expect(notes().map(({ chance }) => chance)).toEqual([75, 100]);
  });

  it('is turned with the second knob, all the way too', async () => {
    const { notes, turn } = await openExtras();
    turn(1, -3);
    await expect.poll(() => notes()[0]?.chance).toBe(67);
    turn(1, -99);
    await expect.poll(() => notes()[0]?.chance).toBe(10);
    turn(1, 99);
    await expect.poll(() => notes()[0]?.chance).toBe(100);
  });

  it('is for the line that somebody goes to, and for none that is empty', async () => {
    const { changes, turn, user } = await openExtras();
    turn(0, 1);
    await expect.poll(() => line('Plays less often')).toBeDisabled();
    expect(screen.queryByRole('combobox', { name: 'Sound of this note' })).toBeNull();
    turn(1, -1);
    turn(2, 1);
    turn(0, 1);
    await user.click(line('Plays less often'));
    expect(changes()).toEqual([hit({ kind: 'chance', layer: 0, index: 1, chance: 90 })]);
  });

  it('goes to the next one in the list from one that is not in it', async () => {
    const { user, notes } = await openExtras({
      layers: [{ ...TUNE, notes: [note(0, { chance: 40 })] }],
    });
    expect(group('Chance')).toHaveTextContent('40%');
    await user.click(line('Plays more often'));
    expect(notes()[0]?.chance).toBe(50);
    expect([nextIn([1, 5], 3, 1), nextIn([1, 5], 3, -1), nextIn([1, 5], 9, -1)]).toEqual([5, 1, 5]);
  });

  it('is taken back by undo', async () => {
    const { session, user, notes } = await openExtras();
    await user.click(line('Plays less often'));
    expect(notes()[0]?.chance).toBe(90);
    await session.tape.undo();
    expect(notes()[0]?.chance).toBe(100);
  });

  it('works for a step of a beat, which has no sound of its own', async () => {
    const { changes, turn, user } = await openBeat();
    expect(screen.queryByRole('combobox', { name: 'Sound of this note' })).toBeNull();
    expect(screen.getByText(/the sound of their pad/)).toBeVisible();
    await user.click(line('Plays less often'));
    turn(2, 1);
    expect(changes()).toEqual([hit({ kind: 'hitChance', part: 3, at: 0, chance: 90 })]);
    expect(line('Bar 1, step 1, B1, plays 90%')).toBeVisible();
  });

  it('can be seen in the beat, also when nobody can see the edge of a step', async () => {
    const { session, user } = await openBeat();
    await session.tape.edit({
      kind: 'note',
      how: { kind: 'hitChance', part: 3, at: 0, chance: 50 },
    });
    session.hearPart(3);
    await openSteps(user);
    const step = screen.getByRole('button', { name: 'Step 1, plays 50%' });
    expect(step).toHaveTextContent('50%');
    expect(line('Step 2')).not.toHaveTextContent('%');
  });
});

describe('the sound of a note', () => {
  it('can be the one of any pad, and the others keep theirs', async () => {
    const { changes, user, notes } = await openExtras();
    expect(within(sound()).getAllByRole('option')).toHaveLength(18);
    expect(sound()).toHaveDisplayValue('Organ');
    await user.selectOptions(sound(), within(sound()).getByRole('option', { name: /^pad 3, / }));
    expect(changes()).toEqual([hit({ kind: 'sound', layer: 0, index: 0, part: 3 })]);
    expect(sound()).toHaveDisplayValue(/^pad 3, Kick/);
    expect(within(sound()).getAllByRole('option')).toHaveLength(17);
    expect(notes().map(({ sound: name }) => name)).toEqual(['Kick', 'Organ']);
    // A pad plays its own note.
    expect(line(/^Bar 1, step 1, B1, .*, Kick$/)).toBeVisible();
    expect(line(/^Bar 1, step 3, C4, .*, Organ$/)).toBeVisible();
  });

  it('is turned with the third knob, one pad after the other', async () => {
    const { notes, turn } = await openExtras();
    turn(2, 1);
    await expect.poll(() => notes()[0]?.part).toBe(1);
    turn(2, 1);
    await expect.poll(() => notes()[0]?.part).toBe(2);
    turn(2, 99);
    await expect.poll(() => notes()[0]?.part).toBe(16);
    turn(2, -99);
    await expect.poll(() => notes()[0]?.part).toBe(0);
    expect(sound()).toHaveDisplayValue(/^piano, /);
  });

  it('stays the same when somebody picks what the note has already', async () => {
    const { changes, user } = await openExtras();
    await user.selectOptions(sound(), 'Organ');
    expect(changes()).toEqual([]);
  });
});

describe('the page of the extras', () => {
  it('goes back to the note with Close', async () => {
    const { user } = await openExtras();
    await user.click(line('Close'));
    expect(line('More')).toBeVisible();
    expect(screen.queryByRole('button', { name: 'Extras' })).toBeNull();
    expect(screen.queryByRole('group', { name: 'Chance' })).toBeNull();
  });

  it('makes way for the note in a new layer, and when somebody comes back', async () => {
    const { user } = await openExtras();
    await user.click(line('More'));
    await user.click(line('New layer'));
    expect(await screen.findByRole('button', { name: /^Add / })).toBeVisible();
    await user.click(line(/^Add /));
    await user.click(line('More'));
    await user.click(line('Extras'));
    await user.click(line('Main'));
    await user.click(line('Build'));
    await openNotes(user);
    expect(line('Take out')).toBeVisible();
    expect(screen.queryByRole('group', { name: 'Chance' })).toBeNull();
  });

  it('is only there for a line with a note', async () => {
    const { turn, user } = await openExtras();
    await user.click(line('Close'));
    await user.click(line('More'));
    expect(line('Extras')).toBeVisible();
    turn(0, 1);
    await expect.poll(() => screen.queryByRole('button', { name: 'Extras' })).toBeNull();
  });

  it('is reached with arrows and OK', async () => {
    const { changes, press } = await openExtras();
    // Nothing has a size in these tests.
    vi.spyOn(sound(), 'getBoundingClientRect').mockReturnValue(new DOMRect(0, 50, 10, 10));
    line('Plays less often').focus();
    press('ok');
    await expect.poll(changes).toHaveLength(1);
    press('down');
    await expect.poll(() => document.activeElement).toBe(sound());
  });

  it('can be used by everybody', async () => {
    await openExtras();
    const { violations } = await axe.run(document.body, {
      rules: { 'color-contrast': { enabled: false } },
    });
    expect(violations).toEqual([]);
  });
});

describe('what a line says', () => {
  const song = {
    steps: [[], [33, ...Array<null>(15).fill(null)]],
    between: [{ part: 1, at: 160, note: 33 }],
    special: [
      { part: 1, at: 160, extra: { chance: 25 } },
      { part: 2, at: 0, extra: { chance: 50 } },
    ],
  };
  it('has the chance only when it is not always', () => {
    const rows = layerRows({ ...TUNE, notes: [note(0), note(240, { chance: 50 })] }, 1);
    expect(rows.slice(0, 2).map(rowText)).toEqual([
      'Bar 1, step 1, C4, loudness 80, length 1',
      'Bar 1, step 2, C4, loudness 80, length 1, plays 50%',
    ]);
  });

  it('takes the chance of a beat from the same part and moment', () => {
    const beat = beatOf(song, 1);
    expect(beat).toEqual([
      { at: 0, note: 33 },
      { at: 160, note: 33, chance: 25 },
    ]);
    expect(beatRows(beat).map(rowText).slice(0, 2)).toEqual([
      'Bar 1, step 1, A1',
      'Bar 1, step 1, A1, plays 25%, very late',
    ]);
    const [first, second] = beatSteps(beat, 160);
    expect(first && stepText(first)).toBe('');
    expect(second && stepText(second)).toBe(', plays 25%');
  });
});
