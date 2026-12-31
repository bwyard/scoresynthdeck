import { chosenAt, listedSlider, ownAt, type Slider } from './dials';
import type { Row, Shown } from './listing';
import { nextIn } from './note-knobs';
import { ALWAYS, chanceText } from './chance';
import { inRange } from './notes';
import { partName } from './parts';
import type { NoteChange } from './types/NoteChange';

type Played = NonNullable<Row['played']>;
/** What the page of the steps gives to it. All but the last two tell how it is now. */
type Around = {
  readonly shown: () => Shown;
  readonly row: () => Row;
  readonly parts: () => number;
  /** What a pad is called, and which sound it has. Two pads can have the same one. */
  readonly name: (part: number) => string;
  readonly soundOf: (part: number) => string | undefined;
  /** The sound of a note of the layer that is shown. */
  readonly soundAt: (index: number) => string | undefined;
  /** Does something with the line, after all that was asked before. */
  readonly onLine: (act: (row: Row) => unknown) => unknown;
  readonly change: (how: NoteChange) => unknown;
};

const CHANCE_KNOB = 1;
const SOUND_KNOB = 2;
/** How often a note can play, in percent. */
const CHANCES: readonly number[] = [10, 25, 33, 50, 67, 75, 90, ALWAYS];

/** How often it plays now, as a change of the note or the step that is shown. */
const chanceOf = (on: Shown, { index = 0, at = 0 }: Played, chance: number): NoteChange =>
  on.kind === 'beat'
    ? { kind: 'hitChance', part: on.part, at, chance }
    : { kind: 'chance', layer: on.layer, index, chance };

const chanceSlider = (chance: number) =>
  listedSlider(
    { name: 'Chance', knob: CHANCE_KNOB },
    { names: CHANCES.map(chanceText), at: CHANCES.indexOf(chance), text: chanceText(chance) },
  );

type Sounds = Pick<Around, 'parts' | 'name' | 'soundOf'>;
/** A pad can have got another sound since. Then the one of the note comes first in the list. */
const soundSlider = ({ parts, name, soundOf }: Sounds, part: number, sound: string) =>
  listedSlider(
    { name: 'Sound', knob: SOUND_KNOB },
    {
      names: Array.from({ length: parts() }, (_, at) => `${partName(at)}, ${name(at)}`),
      at: soundOf(part) === sound ? part : -1,
      text: sound,
    },
  );

/** What a note can have beyond the note itself: how often it plays, and a sound of its own. */
export const createExtras = (around: Around) => {
  const { shown, row, parts, soundOf, soundAt, onLine, change } = around;
  const played = $derived(row().played);
  const chance = $derived(played && (played.chance ?? ALWAYS));
  const chances = $derived(chance === undefined ? undefined : chanceSlider(chance));
  /** In the beat every note has the sound of its pad, so it has no part of its own there. */
  const sounds = $derived.by(() => {
    if (played?.part === undefined) return undefined;
    return soundSlider(around, played.part, soundAt(played.index ?? 0) ?? '');
  });

  const turnChance = (next: (now: number) => number | undefined) =>
    onLine(({ played: mine }) => {
      if (!mine) return undefined;
      const now = mine.chance ?? ALWAYS;
      const wanted = next(now) ?? now;
      return wanted === now ? undefined : change(chanceOf(shown(), mine, wanted));
    });
  const setSound = (next: (now: number) => number) =>
    onLine(({ played: mine }) => {
      const on = shown();
      if (on.kind === 'beat' || mine?.part === undefined) return undefined;
      const wanted = next(mine.part);
      const isThere = wanted >= 0 && wanted < parts();
      const index = mine.index ?? 0;
      const isSame = wanted === mine.part && soundOf(wanted) === soundAt(index);
      return isThere && !isSame
        ? change({ kind: 'sound', layer: on.layer, index, part: wanted })
        : undefined;
    });
  const chanceBy = (clicks: number) => turnChance((now) => nextIn(CHANCES, now, clicks));
  /** The place in the list that is shown. The sound of the note itself is not one of a pad. */
  const pickSound = (at: number) => {
    const next = sounds && ownAt(sounds, at);
    if (next !== undefined && next >= 0) void setSound(() => next);
  };

  return {
    get chance() {
      return chance === undefined ? undefined : chanceText(chance);
    },
    chanceBy,
    /** Every sound that the note can have, and which one it has. */
    get sounds() {
      return sounds && { choices: sounds.choices, at: chosenAt(sounds.choices, sounds.value) };
    },
    pickSound,
    dials: (): readonly Slider[] => [chances, sounds].filter((one) => one !== undefined),
    turnBy: (knob: number, clicks: number) => {
      if (knob === CHANCE_KNOB) void chanceBy(clicks);
      if (knob === SOUND_KNOB) void setSound((now) => inRange(now + clicks, 0, parts() - 1));
    },
    turnTo: (knob: number, value: number) => {
      if (knob === CHANCE_KNOB && chances) {
        const at = ownAt(chances, chosenAt(chances.choices, value));
        void turnChance(() => CHANCES[at]);
      }
      if (knob === SOUND_KNOB && sounds) pickSound(chosenAt(sounds.choices, value));
    },
  };
};
