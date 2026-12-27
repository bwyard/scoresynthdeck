import { titleOf } from './arranging';
import type { Deck } from './deck';
import { listKnobs } from './dials';
import type { Layering } from './layering.svelte';
import { inRange } from './notes';
import { barsText } from './song';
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
  [lengthText(loop.bars, bars), speedText(loop, tempo)].filter(Boolean).join(' ');

type Around = {
  readonly deck: Pick<Deck, 'keepLoop' | 'keptLoops' | 'putLoop'>;
  readonly tape: Pick<Tape, 'song' | 'show' | 'recording' | 'listening'>;
  readonly layering: Pick<Layering, 'row'>;
  readonly say: (message: string) => void;
};

/** Loops that are kept for other songs. */
export const createKeeping = ({ deck, tape, layering, say }: Around) => {
  let loops = $state.raw<readonly KeptLoop[]>([]);
  let wanted = $state(0);
  let isBusy = $state(false);
  const at = $derived(inRange(wanted, 0, Math.max(loops.length - 1, 0)));
  const chosen = $derived(loops[at]);
  const knobs = listKnobs(() =>
    loops.length
      ? [
          {
            name: 'Kept loop',
            choices: loops.map(({ title }) => title),
            at,
            choose: (next) => {
              wanted = next;
            },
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
    say(message);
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
    choose: (next: number) => {
      wanted = next;
    },
    look,
    /** Keeps what is chosen on the page Layers. The song does not change. */
    keep: () =>
      alone(async () => {
        const { title } = await deck.keepLoop(layering.row?.layer ?? null);
        await look();
        wanted = 0;
        return `Kept ${title}. It is here in every song`;
      }, 'Not kept'),
    /** Puts the chosen one in the open part. */
    put: () =>
      alone(async () => {
        if (!chosen) return 'Nothing is kept yet';
        if (tape.recording || tape.listening) return 'Finish the recording first';
        tape.show(await deck.putLoop(chosen.name));
        return `${chosen.title} is in ${titleOf(tape.song, tape.song.open)}. Undo takes it out`;
      }, 'Not put in'),
  };
};
