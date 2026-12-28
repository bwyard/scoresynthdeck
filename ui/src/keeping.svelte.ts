import { titleOf } from './arranging';
import type { Deck } from './deck';
import { listKnobs } from './dials';
import type { Layering } from './layering.svelte';
import { inRange } from './notes';
import { barsText, savedAt } from './song';
import type { Tape } from './tape.svelte';
import type { KeptLoop } from './types/KeptLoop';
import type { Song } from './types/Song';

type Place = Pick<Song, 'bars' | 'tempo'>;

const lengthText = (bars: number, part: number) => {
  if (bars < part) return `It goes round every ${bars === 1 ? 'bar' : barsText(bars)}.`;
  return bars > part
    ? `It has ${barsText(bars)} and this part only ${String(part)}, so you do not hear its end until you make the part longer.`
    : '';
};
const speedText = ({ tempo, hasVoice }: KeptLoop, now: number) => {
  const [then, here] = [tempo, now].map(Math.round);
  if (then === here) return '';
  const change = now > tempo ? 'faster and higher' : 'slower and lower';
  return hasVoice
    ? `It was recorded at speed ${String(then)}. At ${String(here)} it sounds ${change}, as on a tape.`
    : `It was made at speed ${String(then)} and plays at ${String(here)} here.`;
};
/** What happens to a loop in this part, as far as that is not clear by itself. */
export const aboutLoop = (loop: KeptLoop, { bars, tempo }: Place) =>
  loop.problem
    ? `You can't use this one: ${loop.problem}.`
    : [lengthText(loop.bars, bars), speedText(loop, tempo)].filter(Boolean).join(' ');

/** A damaged file does not always say what it is called. */
export const loopTitle = ({ title }: KeptLoop) => title || 'Loop without a name';

/** A few words for the list. Somebody may have given the file another name, without the time. */
export const loopNote = ({ name, bars, tempo, problem }: KeptLoop) => {
  const saved = /^loop-[0-9]+$/.test(name) ? savedAt(name) : name;
  return problem
    ? `can't be used, ${saved}`
    : `${barsText(bars)}, speed ${String(Math.round(tempo))}, ${saved}`;
};

type Around = {
  readonly deck: Pick<
    Deck,
    'keepLoop' | 'keptLoops' | 'putLoop' | 'hearLoop' | 'throwLoop' | 'stop'
  >;
  readonly tape: Pick<Tape, 'song' | 'show' | 'recording' | 'listening' | 'playing' | 'stop'>;
  readonly layering: Pick<Layering, 'row'>;
  readonly say: (message: string) => void;
};

/** Loops that are kept for other songs. */
export const createKeeping = ({ deck, tape, layering, say }: Around) => {
  let loops = $state.raw<readonly KeptLoop[]>([]);
  let wanted = $state(0);
  let isBusy = $state(false);
  /** The song that was there when a loop began to play by itself. */
  let heardIn = $state.raw<Song | null>(null);
  /** The name of the loop that somebody may want to throw away. */
  let asked = $state<string | null>(null);
  const at = $derived(inRange(wanted, 0, Math.max(loops.length - 1, 0)));
  const chosen = $derived(loops[at]);
  const isRecording = $derived(tape.recording || tape.listening);
  const isAsking = $derived(asked !== null && asked === chosen?.name);
  /** Whatever is done with the song ends it. */
  const isHearing = $derived(heardIn === tape.song && !tape.playing && !isRecording);
  /** Ends what plays by itself, and leaves the song alone when that plays. */
  const hush = () => {
    if (isHearing) {
      void deck.stop();
      say('The loop has stopped');
    }
    heardIn = null;
  };
  const choose = (next: number) => {
    hush();
    asked = null;
    wanted = next;
  };
  const knobs = listKnobs(() =>
    loops.length
      ? [
          {
            name: 'Kept loop',
            choices: loops.map(loopTitle),
            at,
            choose,
          },
        ]
      : [],
  );

  const look = async () => {
    loops = await deck.keptLoops();
  };
  /** One at a time, so that pressing twice does not do it twice. */
  const alone = async (act: () => Promise<string>, failed: string) => {
    if (isBusy) return;
    isBusy = true;
    const message = await act().catch((problem: unknown) => `${failed}: ${String(problem)}`);
    isBusy = false;
    if (message) say(message);
  };
  const hear = async () => {
    if (!chosen) return 'Nothing is kept yet';
    if (isRecording) return 'Finish the recording first';
    if (tape.playing) await tape.stop();
    heardIn = tape.song;
    const plays = await deck.hearLoop(chosen.name).catch((problem: unknown) => {
      heardIn = null;
      throw problem;
    });
    // Something else was done meanwhile, and that has its own message.
    if (!plays) heardIn = null;
    return plays ? `Only ${loopTitle(chosen)} plays. It is not in the song` : '';
  };

  return {
    get loops() {
      return loops;
    },
    get at() {
      return at;
    },
    get chosen() {
      return chosen;
    },
    get isBusy() {
      return isBusy;
    },
    get dials() {
      return knobs.dials;
    },
    turnBy: knobs.turnBy,
    turnTo: knobs.turnTo,
    choose,
    look,
    get isHearing() {
      return isHearing;
    },
    /** Whether it waits for an answer before the chosen one is thrown away. */
    get isAsking() {
      return isAsking;
    },
    /** The deck does not play it any more. */
    hasStopped: () => {
      heardIn = null;
    },
    /** When another page opens. Nothing goes on there that can't be seen. */
    leave: () => {
      hush();
      asked = null;
    },
    /** Plays the chosen one by itself, or ends that. */
    toggleHear: async () => {
      if (isHearing) hush();
      else await alone(hear, 'It does not play');
    },
    ask: () => {
      asked = asked === null ? (chosen?.name ?? null) : null;
    },
    /** Throws the chosen one away, but only after the question. */
    throwAway: () =>
      alone(async () => {
        if (!chosen || !isAsking) return '';
        const title = loopTitle(chosen);
        hush();
        asked = null;
        await deck.throwLoop(chosen.name);
        await look();
        return `${title} is thrown away. Songs that have it keep it`;
      }, 'Not thrown away'),
    /** Keeps what is chosen on the page Layers. The song does not change. */
    keep: () =>
      alone(async () => {
        hush();
        const { title } = await deck.keepLoop(layering.row?.layer ?? null);
        await look();
        wanted = 0;
        return `Kept ${title}. It is here in every song`;
      }, 'Not kept'),
    /** Puts the chosen one in the open part. */
    put: () =>
      alone(async () => {
        if (!chosen) return 'Nothing is kept yet';
        if (isRecording) return 'Finish the recording first';
        tape.show(await deck.putLoop(chosen.name));
        return `${chosen.title} is in ${titleOf(tape.song, tape.song.open)}. Undo takes it out`;
      }, 'Not put in'),
  };
};
