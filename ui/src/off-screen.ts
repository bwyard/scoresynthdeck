/**
 * Buttons whose words do not say what they do. They are off the screen for now, each with what it does.
 * All of it still works in the deck and in songs that use it. A line taken out here is back on the screen.
 */
const OFF_SCREEN = {
  'Slow move': 'turns a knob by itself over some bars, and has a page of its own',
  'As loud in all parts': 'makes a layer as loud in every part as in this one',
  Groups: 'puts sounds in group 1 or 2, and left or right, on a page of its own',
  'Show them on the steps': 'shows dots for the other sounds of the beat',
  'The change': 'plays the end of a part and the begin of the next one',
  'Play it again later': 'puts the open part at the end once more',
  'Only here': 'with Everywhere and As elsewhere again: lets a part be different in one place',
  'Same in all parts': 'gives a layer the same place, delay and reverb in every part',
  'Keys write': 'writes every key on the line, and goes on to the next',
  'Go on by': 'says how many steps Keys write goes on, also with knob 2',
  'Put on step': 'puts a note that is late right on its step',
  'Fill with': 'puts the same note in every so many steps, also with knob 4',
} as const satisfies Readonly<Record<string, string>>;

export type Unclear = keyof typeof OFF_SCREEN;
/** Whether something is on the screen that can be off it. */
export type Shows = (what: Unclear) => boolean;

const isUnclear = (name: string): name is Unclear => Object.hasOwn(OFF_SCREEN, name);
export const HIDDEN: readonly Unclear[] = Object.keys(OFF_SCREEN).filter(isUnclear);

export const showsAllBut =
  (hidden: readonly Unclear[] = HIDDEN): Shows =>
  (what) =>
    !hidden.includes(what);
