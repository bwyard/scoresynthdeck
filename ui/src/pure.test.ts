import { describe, expect, it, vi } from 'vitest';
import { STILL } from './movement';
import { PLAIN } from './shape';
import { chordName } from './chords';
import { chosenAt, listSlider, middleOf, optionsOf, slidersOf } from './dials';
import { createFingers } from './fingers';
import { actionOf, letter } from './keyboard';
import { isBlack, movedBy, movedTo, noteName, pianoKeys } from './notes';
import { setKnob, turned } from './parts';
import { further, shelfOf } from './ready';
import { barsText, placeText, stepInBar, stepsText } from './song';
import type { Dial } from './types/Dial';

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
    expect([movedBy(48, 1), movedBy(0, -1), movedBy(96, 1)]).toEqual([60, 0, 96]);
  });

  it.each([
    ['a note that shows', 60, 48],
    ['the lowest and the highest that show', 72, 48],
    ['one below', 47, 36],
    ['one above', 73, 60],
    ['two octaves below', 24, 24],
    ['the lowest there is', 0, 0],
    ['the highest of a small keyboard', 120, 96],
    ['the highest there is', 127, 96],
  ])('move by whole octaves to show %s', (_, note, lowest) => {
    expect(movedTo(48, note)).toBe(lowest);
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

  it.each([
    ['C major', [0, 4, 7]],
    ['C minor', [0, 3, 7]],
    ['C diminished', [0, 3, 6]],
    ['C augmented', [0, 4, 8]],
    ['C sus 2', [0, 2, 7]],
    ['C sus 4', [0, 5, 7]],
    ['C 7', [0, 4, 7, 10]],
    ['C major 7', [0, 4, 7, 11]],
    ['C minor 7', [0, 3, 7, 10]],
    ['C half-diminished', [0, 3, 6, 10]],
    ['C diminished 7', [0, 3, 6, 9]],
    ['C add 9', [0, 4, 7, 14]],
    ['C major 9', [0, 4, 7, 11, 14]],
    ['C minor 9', [0, 3, 7, 10, 14]],
    ['C 9', [0, 4, 7, 10, 14]],
  ])('can be a %s', (name, above) => {
    expect(chordName(above.map((far) => 60 + far).toReversed())).toBe(name);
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

describe('the third knob', () => {
  const dial = (name: string, choices: Dial['choices'] = []): Dial => ({
    name,
    ends: ['', ''],
    choices,
  });
  const lists = [
    { name: 'Vowels', from: 0, words: [] },
    { name: 'Numbers', from: 0.5, words: ['zero', 'one'] },
  ];
  const sound = {
    name: '',
    about: '',
    dials: [dial('Says', lists), dial('Bright'), dial('Vowel')],
    switchId: null,
  };
  const shown = (says: number) =>
    slidersOf(sound, {
      sound: 0,
      knobs: [says, 0.25, 0.75, 0.5],
      note: 60,
      volume: 0.5,
      shape: PLAIN,
      movement: STILL,
    }).map(({ name, text }) => `${name}: ${text}`);

  it('picks a word while the first one is at a list of words', () => {
    expect(shown(0.1)).toEqual(['Says: Vowels', 'Bright: 25', 'Vowel: 75', 'This sound: 50']);
    expect(shown(0.9)).toEqual(['Says: Numbers', 'Bright: 25', 'Word: one', 'This sound: 50']);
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
    ['ctrlKey', 'altKey', 'metaKey'].forEach((held) => {
      expect(actionOf(pressed('KeyR', { [held]: true }))).toBeUndefined();
    });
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
    const sounds = ['a', 'b', 'c'].map((name) => ({
      name,
      about: '',
      dials: [],
      switchId: null,
    }));
    const from = (at: number, by: number) =>
      further(shelfOf({ groups: [], sounds }), { list: 'own', at }, by).at;
    expect([from(2, 1), from(0, -1)]).toEqual([0, 2]);
  });
});

describe('the place in the song', () => {
  it('is said in words', () => {
    expect(placeText(null, 2)).toBe('Stopped');
    expect([-16, -13, -12, -1].map((step) => placeText(step, 2))).toEqual([
      'Get ready 1',
      'Get ready 1',
      'Get ready 2',
      'Get ready 4',
    ]);
    expect([0, 15, 16, 21].map((step) => placeText(step, 2))).toEqual([
      'Bar 1 of 2  Beat 1',
      'Bar 1 of 2  Beat 4',
      'Bar 2 of 2  Beat 1',
      'Bar 2 of 2  Beat 2',
    ]);
  });

  it('lights no step while it counts in', () => {
    expect([null, -4, 0, 17].map(stepInBar)).toEqual([null, null, 0, 1]);
  });

  it('counts bars properly', () => {
    expect([1, 4].map(barsText)).toEqual(['1 bar', '4 bars']);
  });

  it('counts the steps of a part, also those with the lowest note', () => {
    expect([[null], [null, 0], [60, null, 62]].map(stepsText)).toEqual(['', '1 step', '2 steps']);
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
    expect(play).toHaveBeenCalledWith({ kind: 'noteOff', part: 0, note: 60 }, 'KeyA');
    expect(play).toHaveBeenCalledWith({ kind: 'noteOff', part: 3, note: 48 }, 'p1');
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
