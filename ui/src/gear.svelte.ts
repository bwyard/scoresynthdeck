import type { Deck } from './deck';
import type { Gear } from './types/Gear';

const NONE: Gear = {
  speakers: [],
  microphones: [],
  speaker: null,
  microphone: null,
  problem: null,
};
/** The first choice: whatever the computer uses itself. */
export const AUTOMATIC = 'Automatic';
/** Softer than this is only the noise of a room. */
const HEARD = 0.02;

type Around = {
  readonly deck: Deck;
  readonly say: (message: string) => void;
  /** Stops the song, because another speaker begins from nothing. */
  readonly before: () => Promise<unknown>;
  /** Tells the new sound what the old one knew. */
  readonly after: () => void;
};

/** The speaker and the microphone, and what there is to pick from. */
export const createGear = ({ deck, say, before, after }: Around) => {
  let gear = $state.raw<Gear>(NONE);
  let isTrying = $state(false);
  let loudness = $state(0);
  let wasHeard = $state(false);

  const look = async () => {
    gear = await deck.gear();
  };
  const close = async () => {
    if (!isTrying) return;
    isTrying = false;
    loudness = 0;
    await deck.tryMicrophone(false);
  };
  const open = async () => {
    wasHeard = false;
    isTrying = true;
    await deck.tryMicrophone(true).catch((problem: unknown) => {
      isTrying = false;
      say(`No microphone: ${String(problem)}`);
    });
  };
  const nameOf = (devices: Gear['speakers'], chosen: string | null) =>
    chosen === null
      ? AUTOMATIC
      : (devices.find(({ id }) => id === chosen)?.name ?? 'Not plugged in');

  return {
    get speakers() {
      return gear.speakers;
    },
    get microphones() {
      return gear.microphones;
    },
    get speaker() {
      return gear.speaker;
    },
    get microphone() {
      return gear.microphone;
    },
    get speakerName() {
      return nameOf(gear.speakers, gear.speaker);
    },
    get microphoneName() {
      return nameOf(gear.microphones, gear.microphone);
    },
    get isTrying() {
      return isTrying;
    },
    /** How loud the microphone is now, from 0 to 1. */
    get loudness() {
      return loudness;
    },
    /** Whether it heard anything since it was opened. */
    get wasHeard() {
      return wasHeard;
    },
    look,
    useSpeaker: async (id: string | null) => {
      await before();
      const message = await deck.useSpeaker(id).then(
        () => 'The sound comes from here now',
        (problem: unknown) => `That did not work: ${String(problem)}`,
      );
      after();
      await look();
      say(message);
    },
    useMicrophone: async (id: string | null) => {
      const message = await deck.useMicrophone(id).then(
        () => 'The next recording is from here',
        (problem: unknown) => {
          isTrying = false;
          return `No microphone: ${String(problem)}`;
        },
      );
      await look();
      say(message);
    },
    toggleTry: () => (isTrying ? close() : open()),
    close,
    hear: (next: number | null) => {
      if (!isTrying) return;
      if (next === null) {
        isTrying = false;
        say('The microphone is gone. Is it plugged in?');
      }
      loudness = Math.min(next ?? 0, 1);
      wasHeard ||= loudness > HEARD;
    },
  };
};
