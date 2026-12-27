import { chosenAt, type Slider } from './dials';
import { ALWAYS, chanceText, listedSlider, nextIn, ownAt, type Row, type Shown } from './listing';
import { inRange } from './notes';
import { partName } from './parts';
import type { NoteChange } from './types/NoteChange';

/** What the page of the steps gives to it. All but the last two tell how it is now. */
type Around = {
  readonly shown: () => Shown;
  readonly row: () => Row;
  readonly parts: () => number;
  /** What a pad is called, and which sound it has. Two pads can have the same one. */
  readonly name: (part: number) => string;
  readonly soundOf: (part: number) => string | undefined;
  /** Does something with the line, after all that was asked before. */
  readonly onLine: (act: (row: Row) => unknown) => unknown;
  readonly change: (how: NoteChange) => unknown;
};

const CHANCE_KNOB = 1;
const SOUND_KNOB = 2;
/** How often a note can play, in percent. */
const CHANCES: readonly number[] = [10, 25, 33, 50, 67, 75, 90, ALWAYS];

/** What a note can have beyond the note itself: how often it plays, and a sound of its own. */
export const createExtras = ({ shown, row, parts, name, soundOf, onLine, change }: Around) => {
  const played = $derived(row().played);
  const chance = $derived(played && (played.chance ?? ALWAYS));
  const chanceSlider = $derived(
    chance === undefined
      ? undefined
      : listedSlider(
          { name: 'Chance', knob: CHANCE_KNOB },
          { names: CHANCES.map(chanceText), at: CHANCES.indexOf(chance), text: chanceText(chance) },
        ),
  );
  /** In the beat every note has the sound of its pad. */
  const part = $derived(shown().kind === 'layer' ? played?.part : undefined);
  /** A pad can have got another sound since. Then the one of the note comes first in the list. */
  const isOfPad = $derived(part !== undefined && soundOf(part) === played?.sound);
  const soundSlider = $derived(
    part === undefined
      ? undefined
      : listedSlider(
          { name: 'Sound', knob: SOUND_KNOB },
          {
            names: Array.from({ length: parts() }, (_, at) => `${partName(at)}, ${name(at)}`),
            at: isOfPad ? part : -1,
            text: played?.sound ?? '',
          },
        ),
  );

  const turnChance = (next: (now: number) => number | undefined) =>
    onLine(({ played: mine }) => {
      const now = mine?.chance ?? ALWAYS;
      const wanted = next(now);
      if (!mine || wanted === undefined || wanted === now) return undefined;
      const { index = 0, at = 0 } = mine;
      const on = shown();
      return change(
        on.kind === 'beat'
          ? { kind: 'hitChance', part: on.part, at, chance: wanted }
          : { kind: 'chance', layer: on.layer, index, chance: wanted },
      );
    });
  const setSound = (next: (now: number) => number) =>
    onLine(({ played: mine }) => {
      const on = shown();
      if (on.kind === 'beat' || mine?.part === undefined) return undefined;
      const wanted = next(mine.part);
      const isThere = wanted >= 0 && wanted < parts();
      const isSame = wanted === mine.part && soundOf(wanted) === mine.sound;
      return isThere && !isSame
        ? change({ kind: 'sound', layer: on.layer, index: mine.index ?? 0, part: wanted })
        : undefined;
    });
  const chanceBy = (clicks: number) => turnChance((now) => nextIn(CHANCES, now, clicks));
  /** The place in the list that is shown. The sound of the note itself is not one of a pad. */
  const pickSound = (at: number) => {
    const next = soundSlider && ownAt(soundSlider, at);
    if (next !== undefined && next >= 0) void setSound(() => next);
  };

  return {
    get chance() {
      return chance === undefined ? undefined : chanceText(chance);
    },
    chanceBy,
    /** Every sound that the note can have, and which one it has. */
    get sounds() {
      return (
        soundSlider && {
          choices: soundSlider.choices,
          at: chosenAt(soundSlider.choices, soundSlider.value),
        }
      );
    },
    pickSound,
    dials: (): readonly Slider[] => [chanceSlider, soundSlider].filter((one) => one !== undefined),
    turnBy: (knob: number, clicks: number) => {
      if (knob === CHANCE_KNOB) void chanceBy(clicks);
      if (knob === SOUND_KNOB) void setSound((now) => inRange(now + clicks, 0, parts() - 1));
    },
    turnTo: (knob: number, value: number) => {
      if (knob === CHANCE_KNOB && chanceSlider) {
        const at = ownAt(chanceSlider, chosenAt(chanceSlider.choices, value));
        void turnChance(() => CHANCES[at]);
      }
      if (knob === SOUND_KNOB && soundSlider) pickSound(chosenAt(soundSlider.choices, value));
    },
  };
};
