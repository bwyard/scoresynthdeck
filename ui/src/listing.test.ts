import { describe, expect, it } from 'vitest';
import { beatRows, isBeat, isPlaying, layerRows, rowAt, straight } from './listing';
import { closedText, hiddenText, lengthText, rowText } from './listing-text';
import { noteSliders, turnedBy, turnedTo } from './note-knobs';
import { NEW_LAYER } from './test/fake-deck';
import type { Layer } from './types/Layer';
import type { Note } from './types/Note';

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
const layer = (notes: Note[], more: Partial<Layer> = {}): Layer => ({
  ...NEW_LAYER,
  sounds: notes.length > 0 ? ['Organ'] : [],
  notes,
  ...more,
});
const LINE = [
  { at: 0, pitch: 60, volume: 0.5 },
  { at: 99, pitch: 62, volume: 0.5 },
];

describe('the lines of a layer', () => {
  it('has one for every step, and one for each note on the same step', () => {
    const rows = layerRows(layer([note(480), note(0), note(490, { note: 64 })]), 2);
    expect(rows).toHaveLength(33);
    expect(rows.slice(0, 4).map(({ step, nth, played }) => [step, nth, played?.index])).toEqual([
      [0, 0, 1],
      [1, 0, undefined],
      [2, 0, 0],
      [2, 1, 2],
    ]);
  });

  it('keeps a note between two steps under the step before it, and says so', () => {
    const [first, second] = layerRows(layer([note(60), note(470)]), 1);
    expect(first?.played?.late).toBe('a bit late');
    expect(second?.played?.late).toBe('very late');
  });

  it('knows the nearest step of a note between two, and that the loop goes round', () => {
    expect([0, 60, 120, 121, 470].map((at) => straight(at, 1))).toEqual([0, 0, 0, 240, 480]);
    expect(straight(3700, 1)).toBe(3600);
    expect(straight(3800, 1)).toBe(0);
    expect(straight(3800, 2)).toBe(3840);
  });

  it('can have triplets, and other steps too', () => {
    const late = layerRows(layer([note(320), note(480)]), 2, 320);
    expect(late).toHaveLength(25);
    expect(late.slice(0, 3).map(({ played }) => played?.late)).toEqual([
      undefined,
      undefined,
      'a bit late',
    ]);
    expect(late[1]?.played?.length).toBe(0.75);
    expect(late.filter(isBeat).map(({ step }) => step)).toEqual([0, 3, 6, 9, 12, 15, 18, 21]);
    expect(late[13] && rowText(late[13])).toBe('Bar 2, step 1, empty');
    const fine = layerRows(layer([note(60)]), 1, 60);
    expect(fine[1]?.played?.late).toBeUndefined();
    expect(straight(500, 1, 320)).toBe(640);
  });

  it('lights the lines that begin in the step that plays, or the one it is in', () => {
    const at = (ticks: number, now: number | null) =>
      layerRows(layer([]), 1, ticks)
        .filter((row) => isPlaying(row, now))
        .map(({ step }) => step);
    expect([at(240, 3), at(240, null), at(240, -1)]).toEqual([[3], [], []]);
    expect([at(60, 1), at(160, 0), at(160, 1)]).toEqual([[4, 5, 6, 7], [0, 1], [2]]);
    expect([at(320, 1), at(320, 3), at(960, 5)]).toEqual([[1], [2], [1]]);
  });

  it('names the sounds only when there is more than one', () => {
    const notes = [note(0), note(240, { sound: 'Kick' })];
    expect(layerRows(layer(notes), 1)[1]?.played?.sound).toBeUndefined();
    expect(layerRows(layer(notes, { sounds: ['Kick', 'Organ'] }), 1)[1]?.played?.sound).toBe(
      'Kick',
    );
  });

  it('says everything about a line in words', () => {
    const [, one, two] = layerRows(layer([note(240, { length: 400 }), note(4000)]), 2);
    expect(one && rowText(one)).toBe('Bar 1, step 2, C4, loudness 80, length 1.7');
    expect(two && rowText(two)).toBe('Bar 1, step 3, empty');
  });

  it('does not hide that there is more', () => {
    expect(hiddenText(layer([note(0), note(3840)]), 1)).toMatch(/^1 more after the end/);
    expect(hiddenText(layer([note(0)], { lines: [LINE] }), 1)).toMatch(/theremin/);
  });

  it('is closed for a voice and for the theremin', () => {
    expect(closedText(layer([], { sounds: ['Microphone'] }))).toMatch(/microphone/);
    expect(closedText(layer([], { sounds: ['Theremin'], lines: [LINE] }))).toMatch(/theremin/);
    expect(closedText(layer([]))).toBeUndefined();
    expect(closedText(layer([note(0)], { lines: [LINE] }))).toBeUndefined();
  });
});

describe('the lines of a beat', () => {
  it('are the 16 steps, with notes that have no loudness or length', () => {
    const rows = beatRows([{ at: 960, note: 35 }]);
    expect(rows).toHaveLength(16);
    expect(rows[4]?.played).toEqual({ at: 960, note: 35 });
    expect(rows[4] && rowText(rows[4])).toBe('Bar 1, step 5, B1');
  });
});

describe('the line somebody is at', () => {
  const rows = layerRows(layer([note(0), note(10), note(480)]), 1);
  it('is the closest one when a note is gone', () => {
    expect(rowAt(rows, { step: 0, nth: 1 })).toBe(1);
    expect(rowAt(rows, { step: 0, nth: 5 })).toBe(1);
    expect(rowAt(rows, { step: 2, nth: 3 })).toBe(3);
    expect(rowAt(rows, { step: 99, nth: 0 })).toBe(rows.length - 1);
  });
});

describe('turning a knob for a note', () => {
  const played = { note: 60, loudness: 0.8, length: 1.7 };
  it('goes on to the next whole length and the next round loudness', () => {
    expect(turnedBy(played, 'length', 1, 32)).toBe(2);
    expect(turnedBy(played, 'length', -1, 32)).toBe(1);
    expect(turnedBy({ ...played, length: 1 }, 'length', -1, 32)).toBe(0.5);
    expect(turnedBy({ ...played, length: 40 }, 'length', -1, 32)).toBe(32);
    expect(turnedBy({ ...played, length: 0.1 }, 'length', 1, 32)).toBe(0.5);
    expect(turnedBy(played, 'loudness', 1, 32)).toBe(0.85);
    expect(turnedBy({ ...played, loudness: Math.fround(0.8) }, 'loudness', -1, 32)).toBe(0.75);
    expect(turnedBy({ ...played, loudness: 0.52 }, 'loudness', -1, 32)).toBe(0.5);
    expect(turnedBy(played, 'loudness', -99, 32)).toBe(0.05);
    expect(turnedBy(played, 'note', 99, 32)).toBe(127);
    expect(turnedBy({ note: 60 }, 'length', 1, 32)).toBeUndefined();
  });

  it('gives back what the slider shows, also a length between two steps', () => {
    const [notes, loudness, length] = noteSliders(played, 1, 32);
    expect(length).toMatchObject({ knob: 3, text: '1.7', isElsewhere: true });
    expect(turnedTo(played, 'length', length?.value ?? 0, 32)).toBeUndefined();
    expect(turnedTo(played, 'length', 1.5 / 34, 32)).toBe(0.5);
    expect(turnedTo({ ...played, length: 1 }, 'length', 0, 32)).toBe(0.5);
    expect(turnedTo(played, 'note', notes?.value ?? 0, 32)).toBe(60);
    expect(turnedTo(played, 'loudness', loudness?.value ?? 0, 32)).toBe(0.8);
  });

  it('never says that a short note has no length', () => {
    expect(lengthText(0.01)).toBe('0.1');
  });
});
