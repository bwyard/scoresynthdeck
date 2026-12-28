import type { Deck } from './deck';
import { type Growing, grown, NOTHING, outlineOf } from './growing';
import { partName } from './parts';
import type { Dressed } from './types/Dressed';
import type { OverBecause } from './types/OverBecause';
import type { Recorded } from './types/Recorded';
import type { SoFar } from './types/SoFar';

type Around = {
  readonly deck: Deck;
  readonly selected: () => number;
  readonly say: (message: string) => void;
  /** Goes on with other sounds and the song that has their samples. */
  readonly wear: (dressed: Dressed) => void;
  /** Reads the list of own samples again. */
  readonly look: () => Promise<unknown>;
};
/** `unwanted` is one that was ended while the microphone still opened, `unkept` one that could not be written. */
type Phase = 'idle' | 'opening' | 'unwanted' | 'recording' | 'keeping' | 'unkept';

/** From here on the microphone hears no difference any more, and it sounds broken. */
const TOO_LOUD = 0.99;
/** Softer than this is only the noise of a room. */
const HEARD = 0.02;
const WHY: Readonly<Record<OverBecause, string>> = {
  full: 'It can be no longer than this. ',
  lost: 'The microphone is gone. ',
};

/** Records from the microphone straight onto the keys or a pad. */
export const createCapture = ({ deck, selected, say, wear, look }: Around) => {
  let phase = $state<Phase>('idle');
  let part = $state(0);
  let seconds = $state(0);
  let growing = $state.raw<Growing>(NOTHING);
  let isTooLoud = $state(false);
  /** The sample that was recorded last. */
  let last = $state<number | undefined>();

  const taken = ({ part: to, name, dressed, problem }: Recorded, why: string) => {
    wear(dressed);
    last = dressed.parts[to]?.sample?.id;
    say(
      problem === null
        ? `${why}${name} is on ${partName(to)} now. Hit it`
        : `${why}${name} is in My samples, but ${problem}`,
    );
  };
  const keep = async (why = '') => {
    phase = 'keeping';
    try {
      const recorded = await deck.finishSample();
      if (recorded) taken(recorded, why);
      else say(`${why}It heard nothing. Is it the right microphone, in Settings?`);
      phase = 'idle';
      await look();
    } catch (problem) {
      phase = 'unkept';
      say(`${why}Not kept yet: ${String(problem)}`);
    }
  };
  /** It can be another one after every wait. */
  const isPhase = (wanted: Phase) => phase === wanted;
  const start = async () => {
    if (phase !== 'idle') return;
    phase = 'opening';
    part = selected();
    [seconds, growing, isTooLoud, last] = [0, NOTHING, false, undefined];
    try {
      await deck.recordSample(part);
    } catch (problem) {
      phase = 'idle';
      say(`No microphone: ${String(problem)}`);
      return;
    }
    if (isPhase('unwanted')) await keep();
    else phase = 'recording';
  };
  const finish = async () => {
    if (phase === 'opening') phase = 'unwanted';
    if (phase === 'recording' || phase === 'unkept') await keep();
  };

  return {
    /** Whether the microphone is open, or about to be. */
    get isOpen() {
      return phase === 'opening' || phase === 'recording';
    },
    get isBusy() {
      return phase === 'keeping' || phase === 'unwanted';
    },
    /** It could not be written, and is still there. */
    get isUnkept() {
      return phase === 'unkept';
    },
    /** What it records for. */
    get part() {
      return phase === 'idle' ? selected() : part;
    },
    get seconds() {
      return seconds;
    },
    get outline() {
      return outlineOf(growing);
    },
    get isTooLoud() {
      return isTooLoud;
    },
    get wasHeard() {
      return growing.peaks.some((peak) => peak > HEARD);
    },
    get last() {
      return last;
    },
    start,
    finish,
    hear: ({ seconds: now, loudness, over }: SoFar) => {
      if (!['opening', 'recording'].includes(phase)) return;
      seconds = now;
      growing = grown(growing, loudness);
      isTooLoud ||= loudness >= TOO_LOUD;
      if (over !== null) void keep(WHY[over]);
    },
  };
};

export type Capture = ReturnType<typeof createCapture>;
