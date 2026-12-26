import { chosenAt, listSlider, type Slider } from './dials';
import { inRange } from './notes';
import { PIANO } from './parts';

/** Looking through the sounds, which the beat hands its other knobs to. */
type Browsing = {
  readonly dials: readonly Slider[];
  readonly turnBy: (knob: number, clicks: number) => void;
  readonly turnTo: (knob: number, value: number) => void;
};
/** What the beat has to know about the rest. All but `choose` say how it is now. */
type Around = {
  readonly selected: () => number;
  readonly parts: () => number;
  readonly name: (part: number) => string;
  readonly choose: (part: number) => void;
  readonly browsing: Browsing;
};

const ROW_KNOB = 0;
/** The knobs after the first one go through the sounds, so that nobody has to leave the beat for it. */
const SOUND_KNOBS = 1;

/** Which row of the beat is chosen, and which sound it has. */
export const createBeat = ({ selected, parts, name, choose, browsing }: Around) => {
  const rowName = (part: number) => (part === PIANO ? 'Piano' : String(part));
  const dial = (): Slider => {
    const names = Array.from({ length: parts() }, (_, part) => `${rowName(part)} ${name(part)}`);
    // The page says the name of the sound already, and with it the row of knobs is too long.
    return {
      ...listSlider({ name: 'Row', knob: ROW_KNOB }, names, selected()),
      text: rowName(selected()),
    };
  };
  const goTo = (next: (dial: Slider) => number) => {
    const part = inRange(next(dial()), 0, parts() - 1);
    if (part !== selected()) choose(part);
  };

  return {
    get dials() {
      const sounds = browsing.dials.map((one) => ({ ...one, knob: one.knob + SOUND_KNOBS }));
      return [dial(), ...sounds];
    },
    turnBy: (knob: number, clicks: number) => {
      if (knob === ROW_KNOB) goTo(({ choices, value }) => chosenAt(choices, value) + clicks);
      else browsing.turnBy(knob - SOUND_KNOBS, clicks);
    },
    turnTo: (knob: number, value: number) => {
      if (knob === ROW_KNOB) goTo(({ choices }) => chosenAt(choices, value));
      else browsing.turnTo(knob - SOUND_KNOBS, value);
    },
  };
};
