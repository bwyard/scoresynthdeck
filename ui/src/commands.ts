import type { Command } from './types/Command';

/** Everything a button or a computer key can do, with its name on the screen. The deck has the list of all of them. */
export const COMMANDS = {
  play: 'Play',
  record: 'Record',
  pause: 'Pause',
  microphone: 'Microphone',
  click: 'Click',
  undo: 'Undo',
  sounds: 'Sounds',
  beat: 'Beat grid',
  songs: 'Songs',
  build: 'Build',
  settings: 'Settings',
  help: 'Help',
  back: 'Main',
  theremin: 'Theremin',
  easy: 'Easier playing',
  repeat: 'Hold to repeat',
  previousSound: 'Previous sound',
  nextSound: 'Next sound',
  slower: 'Slower',
  faster: 'Faster',
  octaveDown: 'Octave −',
  octaveUp: 'Octave +',
  save: 'Save',
  nextPart: 'Next part',
  nextSong: 'Next song',
  panic: 'Panic',
} as const satisfies Readonly<Record<Command, string>>;

export type { Command };
export const isCommand = (name: string): name is Command => Object.hasOwn(COMMANDS, name);
export const ALL_COMMANDS: readonly Command[] = Object.keys(COMMANDS).filter(isCommand);
