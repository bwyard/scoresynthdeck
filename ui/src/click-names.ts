import { BOX_NAMES } from './boxes';
import { COMMANDS } from './commands';
import { LENGTHS, TRIPLET } from './lengths';
import { RECORDED } from './pulling.svelte';
import type { Side } from './session.svelte';
import { PAGES } from './settings';
import { WAYS } from './sharing.svelte';
import { DIALS } from './strip';
import { PUSHES, TAP } from './tapping.svelte';

/**
 * Every name that click notes can have. They are all from us. Whatever is not in here may have been named by somebody,
 * so it is never written down, only which list it is in.
 */
export const PAGE_NAMES: Readonly<Record<Side, string>> = {
  pads: 'Main',
  beat: 'Steps of this sound',
  grid: 'Beat grid',
  steps: 'Notes',
  layers: 'Layers',
  sweep: 'Slow move',
  loops: 'Kept loops',
  pull: 'Quantize',
  sounds: 'Sounds',
  songs: 'Songs',
  apart: 'Layers apart',
  build: 'Build',
  settings: 'Settings',
  help: 'Help',
  theremin: 'Theremin',
  easy: 'Easier playing',
  groups: 'Groups',
  mixer: 'Mixer',
  effects: 'Effects of a sound',
  gear: 'Speaker and microphone',
  looks: 'Screen and colours',
  pad: 'Pads',
  buttons: 'Buttons',
  news: "What's new",
  licences: 'Licences',
  midi: 'MIDI knobs and pedals',
  live: 'Playing live',
  show: 'Songs for a show',
  tapping: 'Tempo by hand',
  shows: 'Which sounds show',
  clicks: 'Click notes',
  files: 'Open a sample',
  record: 'Record a sample',
  sample: 'Change a sample',
  stops: 'Pads it stops',
  kits: 'Drum kits',
  chop: 'Cut up',
};

const list = (names: string) => names.split(' | ');
const OF_SETTINGS = list('All settings | Next');
const SEEN = list('Closer | Further away | Earlier | Later');
const namesOf = (all: readonly { readonly name: string }[]) => all.map(({ name }) => name);
const STEP_LENGTHS = [...namesOf(LENGTHS), TRIPLET];
const LICENCE_ORDERS = list('By name | By licence');
const A_NAME = list('Back | Take this name');

export const TABS = list('Main | Beat grid | Sounds | Songs | Build | Settings | Help');

/** What is on every page of the screen. */
export const CONTROLS: Readonly<Record<Side, readonly string[]>> = {
  pads: list(
    'Previous sound | Next sound | Pause | Go on | Layers | Groups | Shape | Move | Effects | Theremin | Microphone | Mixer | Shorter loop | Longer loop',
  ),
  beat: list(
    '◀ Beat grid | Previous sound | Next sound | All sounds | More | Show them on the steps | Show all sounds | Show one sound | Beat of … | Hear … | Tempo | Loop … | Close | Swing | Longer steps | Shorter steps | Beats before | Next beats',
  ),
  grid: list(
    '◀ All parts | Sound before | Sound after | Another sound | Play | Stop | Bar … | Bars before | More bars | More | Swing | Steps of this sound | Notes | Layers | Close | Add',
  ),
  steps: list(
    '◀ Beat grid | Loop … | Layer before | Layer after | What to show | Show everything | New layer | All parts | Bar before | Line before | Next line | Next bar | More | Close | Extras | Plays less often | Plays more often | Sound of this note | Earlier | Later | Lower note | Higher note | Softer | Louder | Shorter | Longer | Add … | Take out | Pick lines | Paste | Play from here | This part | Only this beat | Only this layer | Keys write | Go on by less | Go on by more | Longer steps | Shorter steps | Put on step … | Copy | Cut | Pick all | All lower | All higher | All softer | All louder | Fill more often | Fill less often | Fill with …',
  ),
  layers: list(
    '◀ Beat grid | Kept loops | Notes | All parts | Softer | Louder | As loud in all parts | Loop … | Close | Quantize | Split by sound | Slow move | Shorter | Longer | Take this layer out',
  ),
  sweep: list(
    'All layers | What moves | From: less | From: more | To: less | To: more | Over: less | Over: more | Make it',
  ),
  loops: list('Layers | Hear it | Throw away | No | Yes, throw away | Keep … | Put …'),
  pull: [
    ...STEP_LENGTHS,
    ...namesOf(RECORDED),
    ...list('Layers | Layer before | Next layer | Less far | Further | Quantize this layer'),
  ],
  sounds: [
    ...A_NAME,
    ...list(
      'Its effects | Favorite | Add this sound | ◀ Groups | Name or group | Name of this sound | Keep it | Keep this sound | Rename | Throw away | No | Yes, throw away | Open a sample | Record a sample | Change this sample | Drum kits | Which sounds show',
    ),
  ],
  songs: list('New song | Save this song | Export a sound file | Export its layers apart'),
  apart: list('This part | Whole song | All songs | Stop | Make …'),
  build: list(
    'Loop … | More | Close | This part | The change | Whole song | Everywhere | Only here | As elsewhere again | Name of this part | Own name | Take this name | Back | No name | Intro | Verse | Chorus | Bridge | Solo | Break | End | ◀ Earlier | Later ▶ | Less often | More often | Add | Copy | Play it again later | Take out | Layers | Beat grid',
  ),
  settings: namesOf(PAGES),
  help: [],
  theremin: list(
    'Draw | To notes | Erase | Clear | Play the theremin here | Draw for the theremin here',
  ),
  easy: [
    ...OF_SETTINGS,
    ...STEP_LENGTHS,
    ...list(
      'Off | Scale | Home | Chord | Arpeggio | Strum | Arpeggio speed | The chosen word | The next word | Turn all off',
    ),
  ],
  groups: list('Speakers | Group 1 | Group 2 | Left | Both | Right'),
  mixer: [
    ...namesOf(DIALS),
    ...list(
      'Its effects | Same in all parts | Whole song | Room | Pad before | Pad after | On | Off',
    ),
  ],
  effects: [
    ...Object.values(BOX_NAMES),
    ...list(
      'Mixer | Ready-made ▾ | + Add effect | Close | ◀ Earlier | Later ▶ | Turn off | Turn on | Take out | In time with the song',
    ),
  ],
  gear: [...OF_SETTINGS, ...list('Speaker to use | Play a note | Microphone to use | Try it')],
  looks: [
    ...OF_SETTINGS,
    ...list(
      'Orange | Yellow | Green | Blue | Purple | Pink | Grey | Black | Night blue | Forest | Plum | Back to how it was',
    ),
  ],
  pad: [...OF_SETTINGS, ...list('Pick another sound | Pads it stops | Lower note | Higher note')],
  buttons: [...OF_SETTINGS, 'Put all back'],
  news: OF_SETTINGS,
  licences: [...OF_SETTINGS, ...LICENCE_ORDERS],
  midi: [
    ...OF_SETTINGS,
    ...namesOf(WAYS),
    ...list(
      'Device that follows | How far the pitch goes | Learn | Remove | Other way round | Remove all',
    ),
  ],
  live: [
    ...OF_SETTINGS,
    ...list(
      'Play live | Stop playing live | Stay live | Keep the changes | Back to the saved song | Lock | Unlock | Stay locked | Turn the lock off | Next part | Panic',
    ),
  ],
  show: [
    ...OF_SETTINGS,
    ...list(
      'Next song | Go on by itself | End the show | Keep the changed ones too | End it, all as saved | Go on with the show | Add songs | That is all | Earlier | Later | Take out | Start with this song',
    ),
  ],
  tapping: [...OF_SETTINGS, TAP, ...namesOf(PUSHES)],
  shows: OF_SETTINGS,
  clicks: [
    ...OF_SETTINGS,
    ...list(
      'Write click notes | Show where the file is | Throw the notes away | No | Yes, throw away',
    ),
  ],
  files: list('All sounds | ◀ Out of … | Use it for …'),
  record: [
    ...A_NAME,
    ...list(
      'All sounds | What the microphone hears | How … | End recording | Try to keep it again | Start recording for … | Record again | Hear it | Give it a name | Change it | Name of this sample',
    ),
  ],
  sample: [
    ...SEEN,
    ...A_NAME,
    ...list(
      'Hear it | Cut it up | All sounds | Drag Start and End of this sample | Plays once | While held | Goes round | Round until hit again | Its key: lower | Its key: higher | Pitch: lower | Pitch: higher | Fine: lower | Fine: higher | Backwards | Pads it stops | More | Give it a name | Always begin like this | Take off the list | Name of this sample | Open a sample',
    ),
  ],
  stops: ['All sounds'],
  kits: list(
    'All sounds | Keep these pads as a kit | Take off the list | Name of this kit | Keep it | Back | Replace it | Take another name',
  ),
  chop: [
    ...SEEN,
    ...list(
      'Undo line | Back to it | Touch a piece, or drag a line | At its hits | Equal parts | By hand | Hits: fewer | Hits: more | Pieces: fewer | Pieces: more | Piece before | Next piece | Take line out | One at a time | Put on the pads',
    ),
  ],
};

export const isSide = (side: string): side is Side => Object.hasOwn(CONTROLS, side);

/** What is around the screen, and what only a computer key or a MIDI device can do. */
export const AROUND = list(
  'Play | Record | Click | Undo | Sounds | Octave − | Octave + | Scroll knob | Knob 1 | Knob 2 | Knob 3 | Knob 4 | Crossfader | Group 1 | Group 2 | Volume | Pads | Piano keys',
);
const ELSEWHERE = [
  ...LICENCE_ORDERS,
  ...Object.values(COMMANDS),
  ...list(
    'Knob 5 | Help | More controls | Try layouts and sizes | Licences | Back to the deck | Previous sound | Next sound | Microphone | Pause | Go on | Tempo | Loop | New | Save | Export | Songs | Beat grid | Build | Settings | Main | Theremin | Easier playing | Slower | Faster | Next part | Octave down | Octave up | Buttons Now | Buttons B | Buttons C | 5 inch | 7 inch | 8 inch | True size | Small | Normal | Large | As large as fits | Back to the start | Done | Back | Close | Next | It fits | Measure again | Show me on the deck',
  ),
];

/** Lists in which every name is from us. */
const OUR_LISTS = [
  'Help',
  'Groups of sounds',
  'Buttons',
  'What it does',
  'Versions',
  'Which sounds show',
  'Ready-made effects',
  'Add an effect',
  'Knobs of this effect',
];
/** What is in these would say what somebody typed or played. */
const PLAYED = {
  screen: [
    ['Letters', /^$/],
    ['Steps', /^Step \d/],
  ],
  around: [
    ['Pads', /^Pad \d/],
    ['Piano keys', /^(Note|Key) \d/],
  ],
} as const;
/** Every other list with something to press in it. Its name is from us, and what is in it may not be. */
const LISTS = [
  'All kept loops',
  'All layers',
  'All licences',
  'All parts',
  'All songs',
  'Jobs',
  'Kits',
  'Loop',
  'Other songs',
  'Pads it stops',
  'Places',
  'Songs of the show',
  'Sounds',
  'Sounds in this part',
  'The show',
  'The sound and its layers',
  'What to show',
  'Which pad',
];

export type Shown = {
  /** Its name, as somebody hears or reads it. */
  readonly name: string;
  /** What the parts around it are called, from the closest one on. */
  readonly around: readonly string[];
  readonly isOnScreen: boolean;
  /** Something to turn or slide. */
  readonly isTurned: boolean;
};

const MORE = '…';
const isIn = (names: readonly string[], name: string) =>
  names.includes(name)
    ? name
    : names.find((it) => it.endsWith(MORE) && name.startsWith(it.slice(0, -MORE.length)));
/** `Previous sound, Organ` is the button for the sound before. */
const begins = (name: string) => [name, ...[', ', ': '].map((sign) => name.split(sign)[0] ?? '')];
const known = (names: readonly string[], name: string) =>
  begins(name)
    .map((begin) => isIn(names, begin))
    .find((found) => found !== undefined);

const onScreen = (side: Side, { name, around }: Shown) => {
  const ours = around.some((it) => OUR_LISTS.includes(it)) ? name : undefined;
  if (around.includes('Top bar')) return known(TABS, name);
  return known(CONTROLS[side], name) ?? ours;
};
const aroundScreen = ({ name, isTurned }: Shown) =>
  known([...AROUND, ...ELSEWHERE], name) ?? (isTurned ? 'Knobs' : undefined);
/** Which key, letter or step it was is left out. */
const played = ({ name, around, isOnScreen }: Shown) =>
  PLAYED[isOnScreen ? 'screen' : 'around'].find(
    ([list, looks]) => around.includes(list) || looks.test(name),
  )?.[0];

export const UNKNOWN = 'Something else';
/** What to call this in the notes. A name that is not surely from us becomes the list that it is in. */
export const nameFor = (side: Side, shown: Shown) => {
  const name = played(shown) ?? (shown.isOnScreen ? onScreen(side, shown) : aroundScreen(shown));
  if (name !== undefined) return name;
  const inside = shown.around.find((it) => LISTS.includes(it));
  if (inside) return `One of: ${inside}`;
  return shown.around.some((it) => it.startsWith('Files in')) ? 'One of: Files' : UNKNOWN;
};
