import { describe, expect, it, vi } from 'vitest';
import { STILL } from './movement';
import { PLAIN } from './shape';
import { chordName } from './chords';
import { chosenAt, listSlider, middleOf, optionsOf } from './dials';
import { createFingers } from './fingers';
import { actionOf, letter } from './keyboard';
import { isBlack, movedBy, noteName, pianoKeys } from './notes';
import { setKnob, turned } from './parts';
import { further } from './ready';
import { barsText, placeText, stepInBar } from './song';

const pressed = (code: string, held = {}) => ({
  code,
  ctrlKey: false,
  altKey: false,
  metaKey: false,
  ...held,
});

describe('notes', () => {
  it('have the names musicians use', () => {
    expect([60, 61, 69, 24].map(noteName)).toEqual(['C4', 'C#4', 'A4', 'C1']);
  });

  it('make a piano of two octaves with 15 white and 10 black keys', () => {
    const keys = pianoKeys(48, 25);
    expect(keys.filter((key) => key.isBlack)).toHaveLength(10);
    expect(keys.at(-1)).toEqual({ note: 72, isBlack: false, whitesBefore: 14 });
    expect(keys[1]).toEqual({ note: 49, isBlack: isBlack(49), whitesBefore: 1 });
  });

  it('stay on the piano when the octave goes too far', () => {
    expect([movedBy(48, 1), movedBy(24, -1), movedBy(84, 1)]).toEqual([60, 24, 84]);
  });
});

describe('chords', () => {
  it('have a name, whichever note is lowest', () => {
    expect(
      [
        [60, 64, 67],
        [64, 67, 72],
        [57, 60, 64, 67],
        [48, 60, 67],
      ].map(chordName),
    ).toEqual(['C major', 'C major', 'A minor 7', 'C power chord']);
  });

  it('are not made up for one note or notes that make none', () => {
    expect([[], [60], [60, 72], [60, 61, 62]].map(chordName)).toEqual(Array(4).fill(undefined));
  });
});

describe('a dial that picks from a list', () => {
  const choices = [0, 0.4, 0.6].map((from) => ({ name: String(from), from, words: [] }));

  it('is at the last choice that begins before it', () => {
    expect([0, 0.39, 0.4, 1].map((value) => chosenAt(choices, value))).toEqual([0, 0, 1, 2]);
  });

  it('is put in the middle of a choice', () => {
    expect([0, 1, 2].map((at) => middleOf(choices, at))).toEqual([0.2, 0.5, 0.8]);
  });
});

describe('computer keys', () => {
  it('play keys, pads and commands', () => {
    expect(actionOf(pressed('KeyA'))).toEqual({ kind: 'key', above: 0 });
    expect(actionOf(pressed('Digit8'))).toEqual({ kind: 'pad', pad: 8 });
    expect(actionOf(pressed('Space'))).toEqual({ kind: 'command', command: 'play' });
  });

  it('do nothing for other keys and for shortcuts of the computer', () => {
    expect(actionOf(pressed('F5'))).toBeUndefined();
    expect(actionOf(pressed('Digit9'))).toBeUndefined();
    expect(actionOf(pressed('KeyR', { ctrlKey: true }))).toBeUndefined();
  });

  it('are printed on the piano, as far as they reach', () => {
    expect([0, 1, 16, 17].map(letter)).toEqual(['A', 'W', ';', '']);
  });
});

describe('knobs', () => {
  const settings = {
    sound: 0,
    knobs: [0.5, 0.5, 0.5, 0.99],
    note: 60,
    volume: 0.01,
    shape: PLAIN,
    movement: STILL,
  };

  it('move a little for every click and stop at the ends', () => {
    expect(turned(2, settings, 3, 5)).toEqual({ kind: 'knob', part: 2, knob: 3, value: 1 });
    expect(turned(2, settings, 4, -5)).toEqual({ kind: 'volume', part: 2, value: 0 });
  });

  it('never leave their range', () => {
    expect(setKnob(0, 0, 9)).toMatchObject({ value: 1 });
  });

  it('go round the list of sounds both ways', () => {
    const sounds = ['a', 'b', 'c'].map((name) => ({ name, about: '', dials: [] }));
    const from = (at: number, by: number) =>
      further({ groups: [], sounds }, { list: 'own', at }, by).at;
    expect([from(2, 1), from(0, -1)]).toEqual([0, 2]);
  });
});

describe('the place in the song', () => {
  it('is said in words', () => {
    expect(placeText(null, 2)).toBe('Stopped');
    expect([-16, -1].map((step) => placeText(step, 2))).toEqual(['Get ready 1', 'Get ready 4']);
    expect(placeText(21, 2)).toBe('Bar 2 of 2  Beat 2');
  });

  it('lights no step while it counts in', () => {
    expect([null, -4, 17].map(stepInBar)).toEqual([null, null, 1]);
  });

  it('counts bars properly', () => {
    expect([1, 4].map(barsText)).toEqual(['1 bar', '4 bars']);
  });
});

describe('fingers', () => {
  it('let go of the note they pressed, also after sliding to another', () => {
    const play = vi.fn();
    const fingers = createFingers(play);
    fingers.press('p1', 0, 60);
    fingers.press('p1', 0, 62);
    fingers.letGo('p1');
    fingers.letGo('p1');
    expect(play.mock.calls.map(([event]: { kind: string; note: number }[]) => event)).toMatchObject(
      [
        { kind: 'noteOn', note: 60 },
        { kind: 'noteOff', note: 60 },
        { kind: 'noteOn', note: 62 },
        { kind: 'noteOff', note: 62 },
      ],
    );
  });

  it('all let go when the window loses the keyboard', () => {
    const play = vi.fn();
    const fingers = createFingers(play);
    fingers.press('KeyA', 0, 60);
    fingers.press('p1', 3, 48);
    fingers.letAllGo();
    expect(play).toHaveBeenCalledWith({ kind: 'noteOff', part: 0, note: 60 });
    expect(play).toHaveBeenCalledWith({ kind: 'noteOff', part: 3, note: 48 });
    expect(fingers.partOf('p1')).toBeUndefined();
  });
});

describe('a list to pick from', () => {
  const names = ['Organ 10', 'organ 2', 'Bell'];
  const shown = (name: string, isElsewhere: boolean) => {
    const { options, count } = optionsOf({
      ...listSlider({ name, knob: 0 }, names, 0),
      isElsewhere,
    });
    return { names: options.map((option) => option.name), at: options.map(({ at }) => at), count };
  };

  it('has sounds from A to Z, and remembers which one each is', () => {
    expect(shown('Sound', false)).toEqual({
      names: ['Bell', 'organ 2', 'Organ 10'],
      at: [2, 1, 0],
      count: 3,
    });
  });

  it('starts with what plays now when that is from another list, and does not count it', () => {
    expect(shown('Sound', true)).toEqual({
      names: ['Organ 10', 'Bell', 'organ 2'],
      at: [0, 2, 1],
      count: 2,
    });
  });

  it('keeps the order of other lists', () => {
    expect(shown('Chord', false).at).toEqual([0, 1, 2]);
  });
});
