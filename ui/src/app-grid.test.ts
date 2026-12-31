import { screen, waitFor, within } from '@testing-library/svelte';
import axe from 'axe-core';
import { describe, expect, it, vi } from 'vitest';
import { STILL } from './movement';
import { colourOf, TURN, VOLUME_KNOB } from './parts';
import { SAMPLE } from './samples';
import { PLAIN } from './shape';
import { EMPTY, STEP_TICKS, TICKS_IN_BAR } from './song';
import { button, KICK_STEPS, onScreen } from './test/app';
import { NEW_LAYER } from './test/fake-deck';
import { openKnobs } from './test/open-knobs';
import type { Layer } from './types/Layer';
import type { Note } from './types/Note';
import type { Part } from './types/Part';
import type { Song } from './types/Song';

const [SYNTH, ORGAN, RAIN] = [0, 1, 2];
const soundOf = (sound: number): Part => ({
  sound,
  knobs: [0.2, 0.3, 0.4, 0.5],
  note: 32,
  volume: 0.5,
  shape: PLAIN,
  movement: STILL,
});
const SAMPLED: Part = {
  ...soundOf(SAMPLE),
  sample: { id: 7, root: 60, fine: 0, play: 'once', backwards: false, piece: 0 },
};
const note = (step: number, pitch: number, more: Partial<Note> = {}): Note => ({
  at: step * STEP_TICKS,
  length: STEP_TICKS,
  note: pitch,
  loudness: 0.7,
  sound: 'Organ',
  part: 0,
  chance: 100,
  ...more,
});
const organ = (...notes: readonly Note[]): Layer => ({
  ...NEW_LAYER,
  sounds: ['Organ'],
  voice: soundOf(ORGAN),
  notes: [...notes],
});
const BASS = organ(note(0, 36), note(4, 43));
const MICROPHONE: Layer = { ...NEW_LAYER, sounds: ['Microphone'] };
const SONG: Song = { ...EMPTY, bars: 1, steps: KICK_STEPS, layers: [BASS] };

const openGrid = async (song: Partial<Song> = {}, isDevice = true) => {
  const all = await openKnobs(isDevice);
  const { song: own } = await all.deck.everything();
  all.deck.start({ ...own, ...SONG, ...song });
  await all.user.click(button('Beat grid'));
  const notes = (layer = 0) =>
    all.session.tape.song.layers[layer]?.notes.map(({ at, note: pitch }) => [
      at / STEP_TICKS,
      pitch,
    ]);
  const touch = (name: string | RegExp) => all.user.click(button(name));
  const press = (pitch: number) => {
    all.deck.tell('key', pitch);
  };
  const hit = (part: number) => {
    all.deck.tell('live', { kind: 'noteOn', part, note: 32 + part, velocity: 1 });
  };
  return { ...all, notes, touch, press, hit };
};
const pickRain = async (touch: (name: string | RegExp) => Promise<void>) => {
  if (!screen.queryByRole('button', { name: /^Rain/ })) await touch('Make your own');
  await touch(/^Rain/);
};
const rows = () =>
  within(screen.getByRole('group', { name: 'Sounds in this part' }))
    .getAllByRole('group')
    .map((row) => row.getAttribute('aria-label'));
const chosen = () =>
  within(screen.getByRole('group', { name: 'The chosen sound' })).queryByRole('button', {
    name: /^Another sound/,
  })?.textContent;
const news = () => onScreen().getByRole('status');
const row = (name: string) => screen.getByRole('group', { name });

const PIANO_STEPS = KICK_STEPS.map((row, part) =>
  part === 0 ? row.map((_, at) => (at === 4 ? 60 : null)) : row,
);

describe('the way to the beat grid', () => {
  it('leads back to the chosen layer, also when the piano is in the beat', async () => {
    const { deck, touch } = await openGrid({ steps: PIANO_STEPS });
    await touch('Organ');
    await touch('More');
    await touch('Notes');
    await touch('◀ Beat grid');
    expect(chosen()).toBe('Organ');
    expect(deck.knobsTurn).toHaveBeenLastCalledWith(0, 0);
    await touch('Another sound, Organ');
    await pickRain(touch);
    await touch('Beat grid');
    expect(chosen()).toBe('1 Rain');
    expect(deck.knobsTurn).toHaveBeenLastCalledWith(0, 0);
  });

  it('is a button for the chosen part on Build, and back', async () => {
    const { user, touch } = await openGrid();
    await touch('◀ All parts');
    await touch('Copy');
    await user.click(screen.getByRole('button', { name: /, place 1/ }));
    await user.click(
      within(screen.getByRole('group', { name: 'Bottom bar' })).getByRole('button', {
        name: 'Beat grid',
      }),
    );
    expect(screen.getByRole('heading', { name: /^Part 1/ })).toBeVisible();
    expect(button('Beat grid')).toHaveAttribute('aria-current', 'page');
    await touch('◀ All parts');
    expect(screen.getByRole('button', { name: /, place 1/ })).toHaveAttribute(
      'aria-pressed',
      'true',
    );
  });

  it('is there for a single loop without an order', async () => {
    const { session, touch } = await openGrid();
    await touch('◀ All parts');
    expect(session.tape.song.order).toEqual([]);
    const [, onBuild] = onScreen().getAllByRole('button', { name: 'Beat grid' });
    expect(onBuild).toBeVisible();
  });
});

describe('the rows', () => {
  it('are every pad with steps and every layer, with 16 steps each', async () => {
    await openGrid();
    expect(rows()).toEqual(['Kick A1', 'Organ']);
    expect(within(row('Organ')).getAllByRole('button', { name: /^Step/ })).toHaveLength(16);
    expect(button('Step 1 of Organ, C2')).toHaveAttribute('aria-pressed', 'true');
    expect(button('Step 1 of Organ, C2')).toHaveTextContent('C2');
    expect(button('Step 2 of Organ')).toHaveAttribute('aria-pressed', 'false');
    expect(button('Step 1 of Kick A1')).not.toHaveTextContent('A1');
  });

  it('say what they are when they have no notes', async () => {
    await openGrid({ layers: [MICROPHONE] });
    expect(within(row('Microphone')).queryByRole('button', { name: /^Step/ })).toBeNull();
    expect(row('Microphone')).toHaveTextContent(/It has no notes to change/);
  });

  it('are told apart when two have the same name', async () => {
    await openGrid({ layers: [BASS, BASS] });
    expect(rows()).toEqual(['Kick A1', '1 Organ', '2 Organ']);
  });

  it('show the step that sounds', async () => {
    const { deck, session } = await openGrid();
    await session.tape.togglePlay();
    deck.tell('step', 4);
    await waitFor(() => {
      expect(button(/^Step 5 of Organ/)).toHaveClass('now');
    });
    expect(button('Step 4 of Organ')).not.toHaveClass('now');
  });

  it('are none in a part with nothing in it, which says what to do', async () => {
    const { touch } = await openGrid({ steps: [], layers: [] });
    expect(
      screen.getByText('Nothing is in this part yet. Touch Add and pick a sound.'),
    ).toBeVisible();
    await touch('More');
    expect(button('Steps of this sound')).toBeVisible();
  });
});

describe('a touch on a step of a pad', () => {
  it('puts it in and takes it out, as the steps of one sound do', async () => {
    const { deck, touch } = await openGrid();
    await touch('Step 3 of Kick A1');
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'step', part: 1, step: 2, note: 33 });
    expect(news()).toHaveTextContent('Added. Undo takes it away');
    await touch('Step 3 of Kick A1');
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'step', part: 1, step: 2, note: null });
    expect(news()).toHaveTextContent('Taken out. Undo brings it back');
  });

  it('keeps the row when the last step goes', async () => {
    const { touch } = await openGrid();
    await touch('Step 1 of Kick A1');
    expect(rows()).toEqual(['Kick A1', 'Organ']);
  });

  it('shows the names of its notes once it plays a tune', async () => {
    const { deck } = await openGrid();
    deck.tell('song', await deck.edit({ kind: 'hit', part: 1, at: 960, note: 40 }));
    expect(await screen.findByRole('button', { name: 'Step 5 of Kick A1' })).toHaveTextContent(
      'E2',
    );
  });
});

describe('a touch on an empty step of a layer', () => {
  it('puts in the last note that was played with the sound, and says which', async () => {
    const { notes, press, touch } = await openGrid();
    await touch('Organ');
    press(50);
    await touch('Step 3 of Organ');
    expect(notes()).toContainEqual([2, 50]);
    expect(news()).toHaveTextContent('Added D3. Undo takes it away');
  });

  it('puts in the note before it when nothing was played', async () => {
    const { notes, touch } = await openGrid();
    await touch('Step 3 of Organ');
    await touch('Step 9 of Organ');
    expect(notes()).toContainEqual([2, 36]);
    expect(notes()).toContainEqual([8, 43]);
  });

  it('goes round for the first step, because the loop does', async () => {
    const { notes, touch } = await openGrid({ layers: [organ(note(4, 43), note(8, 48))] });
    await touch('Step 1 of Organ');
    expect(notes()).toContainEqual([0, 48]);
  });

  it('takes nothing from what was played with another sound', async () => {
    const { notes, hit, touch } = await openGrid();
    hit(1);
    await touch('Step 3 of Organ');
    expect(notes()).toContainEqual([2, 36]);
  });

  it('is as loud as the note it is like, and one step long', async () => {
    const { session, touch } = await openGrid();
    await touch('Step 3 of Organ');
    expect(session.tape.song.layers[0]?.notes.at(-1)).toMatchObject({
      loudness: 0.7,
      length: STEP_TICKS,
    });
  });
});

describe('a layer without its last note', () => {
  it('keeps its sound for the next one', async () => {
    const { session, touch } = await openGrid({ layers: [organ(note(0, 36))] });
    await touch('Step 1 of Organ, C2');
    expect(rows()).toEqual(['Kick A1', 'Organ']);
    await touch('Step 3 of Organ');
    await expect.poll(() => session.tape.song.layers[0]?.sounds).toEqual(['Organ']);
  });

  it('keeps its sample too', async () => {
    const sampled: Layer = {
      ...organ(note(0, 36, { sound: 'Door' })),
      voice: SAMPLED,
      sounds: ['Door'],
    };
    const { session, touch } = await openGrid({ layers: [sampled] });
    await touch('Step 1 of Door, C2');
    expect(rows()).toEqual(['Kick A1', 'Door']);
    expect(session.tape.song.layers[0]?.voice).toEqual(SAMPLED);
  });
});

it('gives a sound of a pad its own pitch, also in a song that was just opened', async () => {
  const kick = { ...soundOf(ORGAN), note: 36 };
  const { notes, touch } = await openGrid({ layers: [{ ...organ(), voice: kick }] });
  await touch('Step 1 of Organ');
  expect(notes()).toEqual([[0, 36]]);
});

describe('a step with more than one note', () => {
  const CHORD = organ(note(0, 48), note(0, 43), note(0, 40, { at: 100 }), note(4, 36));

  it('shows the lowest one and how many more', async () => {
    await openGrid({ layers: [CHORD] });
    const step = button('Step 1 of Organ, C3, G2, E2, 1 between the steps');
    expect(step).toHaveTextContent('E2');
    expect(step).toHaveTextContent('+2');
  });

  it('is taken out as one, and one Undo brings all back', async () => {
    const { session, notes, touch } = await openGrid({ layers: [CHORD] });
    await touch(/^Step 1 of Organ/);
    expect(notes()).toEqual([[4, 36]]);
    expect(news()).toHaveTextContent('3 notes taken out. Undo brings them back');
    await session.tape.undo();
    expect(notes()).toHaveLength(4);
  });

  it('says that a note comes after the step', async () => {
    await openGrid({ layers: [organ(note(0, 40, { at: 120 }))] });
    const step = button('Step 1 of Organ, E2, 1 between the steps');
    expect(step).toHaveTextContent('late');
    expect(step).toHaveAttribute('aria-pressed', 'true');
  });

  it('is counted for a pad too', async () => {
    await openGrid({ between: [{ part: 1, at: 120, note: 33 }] });
    expect(button(/^Step 1 of Kick A1, .*1/)).toHaveTextContent('+1');
  });
});

it('takes the note out again with a quick second touch', async () => {
  const { session, notes } = await openGrid();
  const of = { kind: 'layer', layer: 0 } as const;
  await Promise.all([session.grid.toggle(of, 480), session.grid.toggle(of, 480)]);
  expect(notes()).toHaveLength(2);
});

describe('the chosen row', () => {
  it('is what the steps are for, and nothing else opens', async () => {
    const { deck, session, touch } = await openGrid();
    expect(deck.keysPlay).toHaveBeenLastCalledWith(1);
    await touch('Organ');
    expect(session.side).toBe('grid');
    expect(chosen()).toBe('Organ');
    expect(deck.keysPlay).toHaveBeenLastCalledWith(0);
  });

  it('is the one of a pad that is hit, but only if it has a row', async () => {
    const { hit, touch } = await openGrid();
    await touch('Organ');
    hit(1);
    await expect.poll(chosen).toBe('Kick A1');
    hit(5);
    await expect.poll(chosen).toBe('Kick A1');
  });

  it('can be the one before and after', async () => {
    const { touch } = await openGrid();
    expect(button('Sound before')).toBeDisabled();
    await touch('Sound after');
    expect(chosen()).toBe('Organ');
    expect(button('Sound after')).toBeDisabled();
    await touch('Sound before');
    expect(chosen()).toBe('Kick A1');
  });

  it('gets the sound that is picked for it', async () => {
    const { session, touch } = await openGrid();
    await touch('Organ');
    await touch('Another sound, Organ');
    const says = 'The row Organ gets what you touch. So does the piano';
    expect(onScreen().getByText(says)).toBeVisible();
    await pickRain(touch);
    await expect.poll(() => session.tape.song.layers[0]?.sounds).toEqual(['Rain']);
    await touch('Beat grid');
    expect(chosen()).toBe('Rain');
  });

  it('gets a sample that is picked for it', async () => {
    const { session, touch } = await openGrid();
    await touch('Organ');
    await touch('Another sound, Organ');
    session.choose({ list: 'sample', at: 7 });
    await expect.poll(() => session.tape.song.layers[0]?.voice?.sample?.id).toBe(7);
  });

  it('has everything else behind More', async () => {
    const { session, touch } = await openGrid();
    await touch('More');
    await touch('Steps of this sound');
    expect(session.side).toBe('beat');
    expect(button('Step 1')).toBeVisible();
    await touch('◀ Beat grid');
    await touch('Organ');
    await touch('More');
    await touch('Notes');
    expect(session.side).toBe('steps');
    await touch('◀ Beat grid');
    expect(chosen()).toBe('Organ');
  });
});

describe('the knobs', () => {
  it('turn the sound of a layer, and all its notes at once', async () => {
    const { deck, session, turn, touch, names } = await openGrid();
    await touch('Organ');
    expect(names().slice(0, 1)).toEqual(['Says']);
    turn(0, 5);
    await waitFor(() => {
      expect(session.tape.song.layers[0]?.voice?.knobs[0]).toBeGreaterThan(0.2);
    });
    expect(deck.edit).toHaveBeenLastCalledWith(
      expect.objectContaining({ kind: 'voice', layer: 0, knob: 0 }),
    );
  });

  it('count every quick turn', async () => {
    const { session, turn, touch } = await openGrid();
    await touch('Organ');
    turn(0, 5);
    turn(0, 5);
    turn(1, 5);
    await expect.poll(() => session.tape.song.layers[0]?.voice?.knobs[1]).toBeGreaterThan(0.3);
    expect(session.tape.song.layers[0]?.voice?.knobs[0]).toBeCloseTo(0.2 + 10 * TURN);
  });

  it('turn the sound of a pad', async () => {
    const { deck, turn } = await openGrid();
    turn(0, 5);
    expect(deck.play).toHaveBeenLastCalledWith(
      expect.objectContaining({ kind: 'knob', part: 1, knob: 0 }),
    );
    expect(deck.edit).not.toHaveBeenCalledWith(expect.objectContaining({ kind: 'voice' }));
  });

  it('are named on the bottom line, with how loud the layer is', async () => {
    const { names, touch } = await openGrid();
    await touch('Organ');
    expect(names().at(-1)).toBe('How loud');
  });
});

describe('a part of more bars', () => {
  const LONG = { bars: 6, layers: [organ(note(0, 36), note(17, 43))] };

  it('has a button for four bars at once, and a way to the others', async () => {
    const { notes, touch } = await openGrid(LONG);
    expect(button('Step 2 of Organ')).toHaveAttribute('aria-pressed', 'false');
    await touch('Bar 2');
    expect(button('Step 2 of Organ, G2')).toBeVisible();
    await touch('Step 3 of Organ');
    expect(notes()).toContainEqual([18, 43]);
    expect(button('Bars before')).toBeDisabled();
    await touch('More bars');
    expect(button('Bar 5')).toHaveAttribute('aria-pressed', 'true');
    expect(screen.queryByRole('button', { name: 'Bar 4' })).toBeNull();
  });

  it('follows what plays until somebody touches a bar or a step', async () => {
    const { deck, session, touch } = await openGrid(LONG);
    await session.tape.togglePlay();
    deck.tell('step', 16);
    await waitFor(() => {
      expect(button('Bar 2')).toHaveAttribute('aria-pressed', 'true');
    });
    await touch('Step 5 of Organ');
    deck.tell('step', 32);
    await Promise.resolve();
    expect(button('Bar 2')).toHaveAttribute('aria-pressed', 'true');
    await touch('Stop');
    await touch('Play');
    deck.tell('step', 48);
    await waitFor(() => {
      expect(button('Bar 4')).toHaveAttribute('aria-pressed', 'true');
    });
  });

  it('shows a shorter layer again in every bar', async () => {
    const { touch, notes } = await openGrid({ bars: 2, layers: [{ ...BASS, bars: 1 }] });
    await touch('Bar 2');
    await touch('Step 1 of Organ, C2');
    expect(notes()).toEqual([[4, 43]]);
  });

  it('has no such buttons with one bar', async () => {
    await openGrid();
    expect(screen.queryByRole('group', { name: 'Which bar' })).toBeNull();
  });
});

describe('Add', () => {
  it('opens Sounds, and the picked one is a new row', async () => {
    const { session, notes, touch } = await openGrid();
    await touch('Add');
    expect(session.side).toBe('sounds');
    await touch(/^Rain/);
    await touch('Add this sound');
    expect(rows()).toEqual(['Kick A1', 'Organ', 'Rain']);
    expect(news()).toHaveTextContent('Rain has a row now. Touch a step');
    await touch('Step 1 of Rain');
    expect(notes(1)).toEqual([[0, 60]]);
    expect(news()).toHaveTextContent('Added C4. Undo takes it away');
  });

  it('gives a pad that is hit a row', async () => {
    const { hit, touch } = await openGrid();
    await touch('Add');
    hit(5);
    await touch('Add this sound');
    expect(rows()).toEqual(['Kick A1', 'Kick C#2', 'Organ']);
    expect(chosen()).toBe('Kick C#2');
  });

  it('is over when somebody goes elsewhere', async () => {
    const { touch } = await openGrid();
    await touch('Add');
    await touch('Main');
    await touch('Sounds');
    expect(screen.queryByRole('button', { name: 'Add this sound' })).toBeNull();
  });
});

describe('the sound of the piano', () => {
  it('stays what it is while the row of a layer is chosen', async () => {
    const { deck, session, touch, turn } = await openGrid();
    const before = session.parts[0];
    await touch('Organ');
    turn(0, 5);
    await touch('Step 3 of Organ');
    await touch('Main');
    expect(deck.play).not.toHaveBeenCalledWith(expect.objectContaining({ part: 0 }));
    expect(session.parts[0]).toEqual(before);
  });

  it('keeps its own sample when Undo takes that out of the song', async () => {
    const { deck, session, touch } = await openGrid();
    deck.tell('parts', session.parts.with(0, SAMPLED));
    await touch('Organ');
    await touch('Step 3 of Organ');
    deck.tell('song', { ...session.tape.song, samples: [] });
    await touch('Main');
    expect(session.parts[0]).toEqual(SAMPLED);
  });

  it('gives a layer nothing when keys or something else change it', async () => {
    const { deck, session, touch } = await openGrid();
    await touch('Organ');
    await new Promise((done) => setTimeout(done, 350));
    deck.tell('parts', session.parts.with(0, { ...soundOf(ORGAN), knobs: [0.2, 0.3, 0.9, 0.5] }));
    await Promise.resolve();
    expect(deck.edit).not.toHaveBeenCalledWith(expect.objectContaining({ kind: 'voice' }));
  });
});

describe('another sound', () => {
  it('is for the row, and not a new one, after something was added', async () => {
    const { session, touch } = await openGrid();
    await touch('Add');
    await pickRain(touch);
    await touch('Add this sound');
    await touch('Organ');
    await touch('Another sound, Organ');
    expect(screen.queryByRole('button', { name: 'Add this sound' })).toBeNull();
    await pickRain(touch);
    await expect.poll(() => session.tape.song.layers[0]?.sounds).toEqual(['Rain']);
  });

  it('for a pad leaves the layer as Undo made it', async () => {
    const { hit, session, touch } = await openGrid();
    await touch('Organ');
    await touch('Another sound, Organ');
    await pickRain(touch);
    await expect.poll(() => session.tape.song.layers[0]?.sounds).toEqual(['Rain']);
    await session.tape.undo();
    expect(session.tape.song.layers[0]?.sounds).toEqual(['Organ']);
    hit(1);
    await expect.poll(() => session.selected).toBe(1);
    session.choose({ list: 'own', at: SYNTH });
    await new Promise((done) => setTimeout(done, 20));
    expect(session.tape.song.layers[0]?.sounds).toEqual(['Organ']);
  });
});

describe('a new layer', () => {
  const addRain = async () => {
    const all = await openGrid({ layers: [] });
    await all.touch('Add');
    await pickRain(all.touch);
    await all.touch('Add this sound');
    expect(rows()).toEqual(['Kick A1', 'Rain']);
    return all;
  };
  const makeAnother = async ({ session, press }: Awaited<ReturnType<typeof openGrid>>) => {
    await session.show('pads');
    press(60);
    session.choose({ list: 'own', at: ORGAN });
    await session.listing.newLayer();
    await session.show('grid');
  };

  it('has nothing of one that was taken out', async () => {
    const all = await addRain();
    await all.session.tape.edit({ kind: 'removeLayer', layer: 0 });
    await makeAnother(all);
    expect(rows()).toEqual(['Kick A1', 'Organ']);
  });

  it('has nothing of the song before it', async () => {
    const all = await addRain();
    await all.session.tape.begin();
    await makeAnother(all);
    expect(rows()).toEqual(['Organ']);
  });

  it('comes without the rows of the song before it', async () => {
    const { hit, session, touch } = await openGrid();
    await touch('Add');
    hit(5);
    await touch('Add this sound');
    await session.tape.begin();
    expect(session.grid.lines).toEqual([]);
  });
});

describe('every row that waits for notes', () => {
  it('has a sound of its own', async () => {
    const { session, touch } = await openGrid({ layers: [] });
    await touch('Add');
    await pickRain(touch);
    await touch('Add this sound');
    await touch('Add');
    session.choose({ list: 'own', at: ORGAN });
    await touch('Add this sound');
    expect(rows()).toEqual(['Kick A1', 'Rain', 'Organ']);
  });

  it('is added once, also with a quick second tap', async () => {
    const { session, touch } = await openGrid({ layers: [] });
    await touch('Add');
    await pickRain(touch);
    await Promise.all([session.grid.add(), session.grid.add()]);
    expect(session.side).toBe('grid');
    expect(rows()).toEqual(['Kick A1', 'Rain']);
  });

  it('keeps it beside another one, and its next note is one change', async () => {
    const rain: Layer = {
      ...organ(note(0, 40, { sound: 'Rain' })),
      sounds: ['Rain'],
      voice: soundOf(RAIN),
    };
    const { deck, notes, session, touch } = await openGrid({
      layers: [organ(note(0, 36)), rain],
    });
    await touch('Step 1 of Organ, C2');
    await touch('Step 1 of Rain, E2');
    expect(rows()).toEqual(['Kick A1', 'Organ', 'Rain']);
    deck.edit.mockClear();
    await touch('Step 3 of Organ');
    expect(deck.edit).toHaveBeenCalledTimes(1);
    expect(session.tape.song.layers[0]?.sounds).toEqual(['Organ']);
    await session.tape.undo();
    expect(notes()).toEqual([]);
    expect(rows()).toEqual(['Kick A1', 'Organ', 'Rain']);
  });
});

describe('the name, the knobs and More', () => {
  it('are of the same row after Undo took the chosen one away', async () => {
    const { deck, session, touch, turn } = await openGrid({ layers: [] });
    await touch('Add');
    await pickRain(touch);
    await touch('Add this sound');
    await session.tape.undo();
    expect(chosen()).toBe('Kick A1');
    deck.tell('parts', session.parts.with(1, { ...soundOf(ORGAN), knobs: [0.9, 0, 0, 0] }));
    await expect.poll(() => session.dials[0]?.value).toBe(0.9);
    turn(0, 5);
    expect(deck.play).toHaveBeenLastCalledWith(
      expect.objectContaining({ kind: 'knob', part: 1, knob: 0 }),
    );
    expect(deck.knobsTurn).toHaveBeenLastCalledWith(1, null);
    await touch('More');
    await touch('Steps of this sound');
    expect(session.selected).toBe(1);
  });

  it('are of the pad that was hit when there is no row', async () => {
    const { deck, session, hit, touch, turn } = await openGrid();
    await session.tape.begin();
    await touch('Main');
    hit(1);
    await touch('Beat grid');
    turn(0, 5);
    expect(deck.play).toHaveBeenLastCalledWith(
      expect.objectContaining({ kind: 'knob', part: 1, knob: 0 }),
    );
  });

  it('tell the knobs of MIDI devices which layer it is', async () => {
    const { deck, touch } = await openGrid();
    expect(deck.knobsTurn).toHaveBeenLastCalledWith(1, null);
    await touch('Organ');
    expect(deck.knobsTurn).toHaveBeenLastCalledWith(0, 0);
    await touch('Main');
    expect(deck.knobsTurn).toHaveBeenLastCalledWith(0, null);
  });

  it('turn how loud a new layer is, on the page and with MIDI', async () => {
    const { deck, names, touch, turn } = await openGrid({ layers: [NEW_LAYER] });
    await touch('Classic synth');
    expect(names().at(-1)).toBe('How loud');
    turn(VOLUME_KNOB, 2);
    const isLoudness = { kind: 'loudness', layer: 0 };
    await waitFor(() => {
      expect(deck.edit).toHaveBeenLastCalledWith(expect.objectContaining(isLoudness));
    });
    expect(deck.knobsTurn).toHaveBeenLastCalledWith(0, 0);
  });
});

describe('a sound that is picked for a row', () => {
  const pickFor = async (song: Partial<Song> = {}) => {
    const all = await openGrid(song);
    await all.touch('Organ');
    await all.touch('Another sound, Organ');
    return all;
  };

  it('goes away again with the button that goes back', async () => {
    const { session, touch } = await pickFor();
    await pickRain(touch);
    await expect.poll(() => session.tape.song.layers[0]?.sounds).toEqual(['Rain']);
    await touch(/^Back to/);
    await expect.poll(() => session.tape.song.layers[0]?.sounds).toEqual(['Organ']);
  });

  it('never goes to a layer that Undo brought back', async () => {
    const { deck, session, touch } = await pickFor();
    deck.tell('song', { ...session.tape.song, layers: [organ(note(8, 50)), BASS] });
    await pickRain(touch);
    await new Promise((done) => setTimeout(done, 20));
    expect(session.tape.song.layers.map(({ sounds }) => sounds)).toEqual([['Organ'], ['Organ']]);
  });

  it('says that the slow move of the old one has stopped', async () => {
    const dial = { kind: 'knob', knob: 0 } as const;
    const sweep = { dial, knob: 'Says', sound: 'Organ', ticks: TICKS_IN_BAR, points: [] };
    const { touch } = await pickFor({ layers: [BASS, { ...NEW_LAYER, bars: 1, sweep }] });
    await pickRain(touch);
    await expect
      .poll(news)
      .toHaveTextContent('The slow move of Organ has stopped. Undo brings it back');
  });
});

describe('a step', () => {
  it('of a pad takes the note out again with a quick second touch', async () => {
    const { deck, session } = await openGrid();
    const of = { kind: 'beat', part: 1 } as const;
    await Promise.all([session.grid.toggle(of, 480), session.grid.toggle(of, 480)]);
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'step', part: 1, step: 2, note: null });
  });

  it('gets no note from after the end of a part that is shorter now', async () => {
    const { notes, touch } = await openGrid({ layers: [organ(note(4, 36), note(20, 43))] });
    await touch('Step 1 of Organ');
    expect(notes()).toContainEqual([0, 36]);
  });
});

describe('Notes on the page Layers', () => {
  const openLayers = async () => {
    const all = await openGrid({ layers: [BASS, { ...BASS, sounds: ['Rain'] }] });
    const notesOf = async (name: string) => {
      await all.session.show('layers');
      await all.user.click(within(row(name)).getAllByRole('button')[0] ?? row(name));
      await all.touch('Notes');
      return all.session.listing.list;
    };
    await all.touch('Organ');
    all.session.grid.openRow();
    return { ...all, notesOf };
  };

  it('opens the row that is chosen there', async () => {
    const { notesOf } = await openLayers();
    const { names, at } = await notesOf('2 Rain');
    expect(names[at]).toBe('2 Rain');
  });

  it('opens the beat of a sound that has one', async () => {
    const { notesOf } = await openLayers();
    const { names, at } = await notesOf('Beat');
    expect(names[at]).toBe('Beat of pad 1, Kick A1');
  });

  it('opens the beat that was just turned off', async () => {
    const { session, touch } = await openLayers();
    await session.show('layers');
    await session.layering.toggle(0);
    await touch('Notes');
    const { names, at } = session.listing.list;
    expect(names[at]).toBe('Beat of pad 1, Kick A1');
  });
});

describe('the window of the computer', () => {
  it('says what its keys play, and lights them up in that colour', async () => {
    const { container, touch, user } = await openGrid({}, false);
    await touch('Main');
    expect(screen.getByText(/or press Beat grid.$/)).toBeVisible();
    await user.click(button('Beat grid'));
    expect(screen.getByText(/^The keys play Kick/)).toBeVisible();
    expect(container.querySelector<HTMLElement>('.piano')?.style.getPropertyValue('--lit')).toBe(
      colourOf(1),
    );
  });
});

it('stays at the bar that was shown when the song stops', async () => {
  const { deck, session } = await openGrid({ bars: 2 });
  await session.tape.togglePlay();
  deck.tell('step', 16);
  await waitFor(() => {
    expect(button('Bar 2')).toHaveAttribute('aria-pressed', 'true');
  });
  await session.tape.togglePlay();
  await waitFor(() => {
    expect(session.tape.playing).toBe(false);
  });
  expect(button('Bar 2')).toHaveAttribute('aria-pressed', 'true');
});

/** The page has no sizes in a test, so every row gets a place below the one before it. */
const layOut = () => {
  const rect = vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect');
  rect.mockImplementation(function (this: HTMLElement) {
    const its = this.closest('.row');
    const line = [...document.querySelectorAll('.row')].findIndex((one) => one === its);
    const at = [...(its?.querySelectorAll('button') ?? [])].findIndex((one) => one === this);
    return at < 0 ? new DOMRect() : new DOMRect(at * 50, 200 + line * 50, 44, 44);
  });
  return rect;
};
it('works with the arrows and OK', async () => {
  const { deck, notes, touch } = await openGrid();
  const rect = layOut();
  const press = (...all: readonly ('ok' | 'up' | 'down' | 'left' | 'right')[]) => {
    all.forEach((arrow) => {
      deck.tapButton(arrow);
    });
  };
  await touch('Organ');
  press('right', 'right');
  expect(button('Step 2 of Organ')).toHaveFocus();
  press('ok');
  await waitFor(() => {
    expect(notes()).toContainEqual([1, 36]);
  });
  press('up');
  expect(button('Step 2 of Kick A1')).toHaveFocus();
  await expect.poll(chosen).toBe('Kick A1');
  rect.mockRestore();
});

it('has no accessibility mistakes in a long part with everything in it', async () => {
  await openGrid({ bars: 6, layers: [organ(note(0, 36), note(0, 43), note(2, 40)), MICROPHONE] });
  const { violations } = await axe.run(
    onScreen().getByRole('group', { name: 'Sounds in this part' }),
  );
  expect(violations).toEqual([]);
});

it('never touches a step of another part', async () => {
  const { session, deck, notes } = await openGrid();
  const waits = session.grid.toggle({ kind: 'layer', layer: 0 }, TICKS_IN_BAR - STEP_TICKS);
  deck.start({ ...session.tape.song, open: 3 });
  await waits;
  expect(notes()).toHaveLength(2);
});
