import { chosenAt, listSlider, type Slider } from './dials';
import { inRange, shortName } from './notes';
import type { Arpeggio } from './types/Arpeggio';
import type { Change } from './types/Change';
import type { Chord } from './types/Chord';
import type { Easy } from './types/Easy';
import type { Pace } from './types/Pace';
import type { Scale } from './types/Scale';
import type { Strum } from './types/Strum';

/** Every key plays its own note. */
export const NO_HELP: Easy = {
  scale: 'every',
  home: 0,
  chord: 'off',
  strum: 'off',
  arpeggio: 'off',
  pace: 'two',
};

const SCALES: Readonly<Record<Scale, string>> = {
  every: 'Every note',
  majorPentatonic: 'Easy happy',
  minorPentatonic: 'Easy sad',
  major: 'Happy',
  minor: 'Sad',
  ryukyu: 'Island happy',
  balinese: 'Island sad',
  majorBlues: 'Blues happy',
  minorBlues: 'Blues sad',
  dorian: 'Folk',
  lydian: 'Dreamy',
  phrygianDominant: 'Desert',
  harmonicMinor: 'Spooky',
};
const CHORDS: Readonly<Record<Chord, string>> = {
  off: 'Off',
  simple: 'Simple',
  rich: 'Rich',
  strong: 'Strong',
  wide: 'Wide',
};
const STRUMS: Readonly<Record<Strum, string>> = {
  off: 'Off',
  quick: 'Quick',
  medium: 'Medium',
  slow: 'Slow',
};
const ARPEGGIOS: Readonly<Record<Arpeggio, string>> = {
  off: 'Off',
  up: 'Up',
  down: 'Down',
  upDown: 'Up, down',
  random: 'Any order',
};
const PACES: Readonly<Record<Pace, string>> = {
  one: '1 a beat',
  two: '2 a beat',
  three: '3 a beat',
  four: '4 a beat',
};
const HOMES = Array.from({ length: 12 }, (_, note) => shortName(note));

/** One thing to choose about how the keys are played. */
export type Setting = {
  readonly name: string;
  readonly choices: readonly string[];
  readonly at: (easy: Easy) => number;
  readonly choose: (easy: Easy, at: number) => Easy;
};

const isOneOf = <Name extends string>(names: Readonly<Record<Name, string>>) => {
  const all = Object.keys(names).filter((name): name is Name => Object.hasOwn(names, name));
  return { all, choices: all.map((name) => names[name]) };
};
/** A setting with a name for every choice. */
const listed = <Key extends Exclude<keyof Easy, 'home'>>(
  name: string,
  key: Key,
  names: Readonly<Record<Easy[Key], string>>,
): Setting => {
  const { all, choices } = isOneOf<Easy[Key]>(names);
  return {
    name,
    choices,
    at: (easy) => all.indexOf(easy[key]),
    choose: (easy, at) => ({ ...easy, [key]: all[at] ?? easy[key] }),
  };
};

/** The first four are on the knobs too. */
export const SETTINGS: readonly Setting[] = [
  listed('Scale', 'scale', SCALES),
  {
    name: 'Home',
    choices: HOMES,
    at: ({ home }) => home,
    choose: (easy, home) => ({ ...easy, home }),
  },
  listed('Chord', 'chord', CHORDS),
  listed('Arpeggio', 'arpeggio', ARPEGGIOS),
  listed('Strum', 'strum', STRUMS),
  listed('Arpeggio speed', 'pace', PACES),
];
const ON_KNOBS = SETTINGS.slice(0, 4);

const chordText = ({ chord, strum, arpeggio }: Easy) => {
  if (chord === 'off') return [];
  const strummed = strum === 'off' || arpeggio !== 'off' ? '' : ', strummed';
  return [`${CHORDS[chord].toLowerCase()} chords${strummed}`];
};

/** What is different about the keys now, in a few words. Nothing when they play their own notes. */
export const easyText = (easy: Easy) =>
  [
    ...(easy.scale === 'every' ? [] : [`${SCALES[easy.scale]} in ${shortName(easy.home)}`]),
    ...chordText(easy),
    ...(easy.arpeggio === 'off' ? [] : ['one by one']),
  ].join(', ');

type Around = { readonly easy: () => Easy; readonly edit: (change: Change) => unknown };

/** Chooses how the piano keys are played, with the knobs or on the screen. */
export const createEasy = ({ easy, edit }: Around) => {
  const set = (next: Easy) => {
    edit({ kind: 'easy', easy: next });
  };
  const choose = (setting: Setting, at: number) => {
    if (at !== setting.at(easy())) set(setting.choose(easy(), at));
  };
  const sliderFor = (setting: Setting, knob: number): Slider =>
    listSlider({ name: setting.name, knob }, setting.choices, setting.at(easy()));
  const goTo = (knob: number, next: (slider: Slider) => number) => {
    const setting = ON_KNOBS[knob];
    if (!setting) return;
    choose(setting, inRange(next(sliderFor(setting, knob)), 0, setting.choices.length - 1));
  };

  return {
    get dials() {
      return ON_KNOBS.map(sliderFor);
    },
    get text() {
      return easyText(easy());
    },
    at: (setting: Setting) => setting.at(easy()),
    choose,
    turnOff: () => {
      set(NO_HELP);
    },
    turnBy: (knob: number, clicks: number) => {
      goTo(knob, ({ choices, value }) => chosenAt(choices, value) + clicks);
    },
    turnTo: (knob: number, value: number) => {
      goTo(knob, ({ choices }) => chosenAt(choices, value));
    },
  };
};
