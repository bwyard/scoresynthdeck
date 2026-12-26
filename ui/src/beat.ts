import { chosenAt, listSlider, type Slider } from './dials';
import { inRange } from './notes';
import { PIANO } from './parts';
import type { Song } from './types/Song';

/** What the beat has to know about the rest. All but `choose` say how it is now. */
type Around = {
  readonly selected: () => number;
  readonly song: () => Song;
  readonly name: (part: number) => string | undefined;
  readonly choose: (part: number) => void;
};

const PAD_KNOB = 0;
const FIRST_PAD = 1;

/** Which pad the beat is for, picked with the first knob. */
export const createBeat = ({ selected, song, name, choose }: Around) => {
  /** The pads. The piano is only there to take away steps from an older song. */
  const parts = () =>
    song()
      .steps.map((steps, part) => ({ part, isFilled: steps.some((note) => note !== null) }))
      .filter(({ part, isFilled }) => part !== PIANO || isFilled || selected() === PIANO)
      .map(({ part }) => part);
  const dial = (): Slider => {
    const all = parts();
    const names = all.map((part) =>
      part === PIANO ? 'Piano' : `${String(part)} ${name(part) ?? ''}`,
    );
    return listSlider({ name: 'Pad', knob: PAD_KNOB }, names, Math.max(all.indexOf(selected()), 0));
  };
  const goTo = (knob: number, next: (dial: Slider) => number) => {
    if (knob !== PAD_KNOB) return;
    const all = parts();
    const part = all[inRange(next(dial()), 0, all.length - 1)];
    if (part !== undefined && part !== selected()) choose(part);
  };

  return {
    parts,
    get dials() {
      return [dial()];
    },
    /** The part to begin with. */
    start: () => (selected() === PIANO ? FIRST_PAD : selected()),
    turnBy: (knob: number, clicks: number) => {
      goTo(knob, ({ choices, value }) => chosenAt(choices, value) + clicks);
    },
    turnTo: (knob: number, value: number) => {
      goTo(knob, ({ choices }) => chosenAt(choices, value));
    },
  };
};
