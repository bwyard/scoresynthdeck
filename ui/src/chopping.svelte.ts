import { untrack } from 'svelte';
import type { Deck } from './deck';
import { listKnobs } from './dials';
import { inRange } from './notes';
import { STILL } from './movement';
import { PIANO } from './parts';
import { equalParts, moved, padsFor, piecesOf, withLine, withoutLine } from './cuts';
import type { Sampling } from './sampling.svelte';
import { PLAIN } from './shape';
import { createNewest } from './turns';
import type { Cut } from './types/Cut';
import type { Part } from './types/Part';

/** Who says where the lines are: the hits in the sample, equal parts, or only a finger. */
type Way = 'hits' | 'equal' | 'hand';
type Cuts = { readonly starts: readonly number[]; readonly chosen: number };
/** How far somebody is with a sample. */
type Work = {
  readonly way: Way;
  readonly find: number;
  readonly count: number;
  readonly cuts: Cuts;
  /** How the lines were before each change. */
  readonly before: readonly Cuts[];
  /** Between which places it is cut. */
  readonly range: readonly [from: number, to: number];
  /** Not before the first answer. After one that failed, it is asked again. */
  readonly isCut: boolean;
};

type Around = {
  readonly deck: Pick<Deck, 'hearAs' | 'hits'>;
  readonly sampling: Pick<Sampling, 'cut' | 'change'>;
  readonly parts: () => readonly Part[];
  readonly selected: () => number;
  readonly say: (message: string) => void;
};

/** Said as more or fewer, because a number would look like how many pieces there are. */
const FINDS = [
  'Fewer 4',
  'Fewer 3',
  'Fewer 2',
  'Fewer 1',
  'Normal',
  'More 1',
  'More 2',
  'More 3',
  'More 4',
];
const COUNTS = [2, 3, 4, 6, 8, 12, 16, 24, 32, 48, 64];
const FIRST_FIND = FINDS.indexOf('Normal');
const FIRST_COUNT = COUNTS.indexOf(8);
const START = 0;
const END = 1;
const PADS = 16;
/** All in one piece, until the hits are found. */
const freshFor = (range: Work['range']): Work => ({
  way: 'hits',
  find: FIRST_FIND,
  count: FIRST_COUNT,
  cuts: { starts: [range[0]], chosen: 0 },
  before: [],
  range,
  isCut: false,
});

/** Cuts a sample into pieces for the pads. The sample never changes: a piece is only two places in it. */
export const createChopping = ({ deck, sampling, parts, selected, say }: Around) => {
  let way = $state<Way>('hits');
  let find = $state(FIRST_FIND);
  let count = $state(FIRST_COUNT);
  let cuts = $state.raw<Cuts>({ starts: [], chosen: 0 });
  let before = $state.raw<Work['before']>([]);
  let range = $state.raw<Work['range']>([0, 1]);
  let isCut = false;
  /** Which sample that is, and the lines of the others. Coming back to one finds them again. */
  let of = '';
  let others: Readonly<Record<string, Work>> = {};
  const ask = createNewest();
  let isAlone = $state(true);
  /** The line that a finger holds, and how the lines were before that. */
  let held: { readonly line: number; readonly cuts: Cuts } | undefined;

  const pieces = $derived(piecesOf(cuts.starts, range[1]));
  const bank = $derived(Math.floor(cuts.chosen / PADS));

  /** Hits that are found after this do not count any more. */
  const goOn = (next: Cuts) => {
    ask();
    before = [...before, cuts];
    cuts = next;
    isCut = true;
  };
  const hitsOf = async ({ id }: Cut) => {
    const isWanted = ask();
    const [from, to] = range;
    const answer = await deck.hits(id, from, to, find / (FINDS.length - 1)).catch(String);
    if (!isWanted()) return undefined;
    if (typeof answer !== 'string') return answer;
    say(`Its hits can't be found: ${answer}`);
    return undefined;
  };
  /** Says whether there are other lines now. */
  const cutAgain = async () => {
    ask();
    const { cut } = sampling;
    if (!cut || way === 'hand') return false;
    const starts = way === 'equal' ? equalParts(range, COUNTS[count] ?? PADS) : await hitsOf(cut);
    if (starts) goOn({ starts, chosen: 0 });
    return starts !== undefined;
  };
  const goTo = (next: string, work: Work) => {
    ask();
    held = undefined;
    if (of) others = { ...others, [of]: { way, find, count, cuts, before, range, isCut } };
    of = next;
    ({ way, find, count, cuts, before, range, isCut } = work);
  };
  const begin = async (cut: Cut, places: readonly number[]) => {
    const isPiece = cut.piece > 0;
    const [from, to] = isPiece ? [0, 1] : [places[START] ?? 0, places[END] ?? 1];
    const isOfIt = (key: string) => key.startsWith(`${String(cut.id)} `);
    // A pad that got a piece of it goes on with the lines that the piece is from.
    const known = isPiece ? [...Object.keys(others), of].findLast(isOfIt) : undefined;
    const now = known ?? [cut.id, from, to].join(' ');
    if (now !== of) goTo(now, others[now] ?? freshFor([from, to]));
    if (!isCut && (await cutAgain())) before = [];
  };
  const hear = (at: number) => {
    const part = parts()[selected()];
    const { cut } = sampling;
    const piece = pieces[at];
    if (!part || !cut || !piece) return;
    const [voice] = padsFor({ part, cut, pieces: [piece], first: at });
    if (voice) deck.hearAs(selected(), voice);
  };
  const choose = (at: number) => {
    cuts = { ...cuts, chosen: at };
    hear(at);
  };
  const knobs = listKnobs(() => {
    if (way === 'hits')
      return [
        {
          name: 'Hits',
          choices: FINDS,
          at: find,
          choose: (at) => {
            find = at;
            return cutAgain();
          },
        },
      ];
    return way === 'equal'
      ? [
          {
            name: 'Pieces',
            choices: COUNTS.map(String),
            at: count,
            choose: (at) => {
              count = at;
              return cutAgain();
            },
          },
        ]
      : [];
  });

  return {
    get dials() {
      return knobs.dials;
    },
    turnBy: knobs.turnBy,
    turnTo: knobs.turnTo,
    get way() {
      return way;
    },
    get pieces() {
      return pieces;
    },
    get chosen() {
      return cuts.chosen;
    },
    /** The first and the last piece that go on the pads now, counted from 1. */
    get onPads() {
      return [bank * PADS + 1, Math.min((bank + 1) * PADS, pieces.length)] as const;
    },
    get isAlone() {
      return isAlone;
    },
    get canUndo() {
      return before.length > 0;
    },
    toggleAlone: () => {
      isAlone = !isAlone;
    },
    /** Begins with the hits, unless this sample was cut before. */
    begin: async () => {
      const { cut } = sampling;
      const { knobs = [] } = parts()[selected()] ?? {};
      // Only another pad or sample begins again, and not every new line.
      if (cut) await untrack(() => begin(cut, knobs));
    },
    setWay: (next: Way) => {
      way = next;
      say(next === 'hand' ? 'Touch the waveform where a piece begins' : 'Touch a piece to hear it');
      return cutAgain();
    },
    choose,
    /** Takes hold of a line, which can be moved then. The first one stays where the sample begins. */
    hold: (line: number) => {
      if (line > 0) ask();
      held = { line, cuts };
      cuts = { ...cuts, chosen: line };
    },
    drag: (place: number) => {
      if (held) cuts = { ...cuts, starts: moved(cuts.starts, held.line, place, range) };
    },
    letGo: () => {
      if (!held) return;
      const { line, cuts: old } = held;
      held = undefined;
      if (old.starts[line] !== cuts.starts[line]) before = [...before, old];
      hear(line);
    },
    /** Cuts where a finger is. */
    cutAt: (place: number) => {
      const starts = withLine(cuts.starts, place, range);
      if (starts.length === cuts.starts.length) return;
      const chosen = starts.findIndex((start) => start === place);
      goOn({ starts, chosen });
      hear(chosen);
    },
    removeLine: () => {
      const { starts, chosen } = cuts;
      if (chosen > 0)
        goOn({
          starts: withoutLine(starts, chosen),
          chosen: inRange(chosen - 1, 0, starts.length),
        });
    },
    undo: () => {
      const last = before.at(-1);
      if (!last) return;
      ask();
      cuts = last;
      before = before.slice(0, -1);
      say('Undone');
    },
    /** Gives every pad a piece, sixteen at a time. The pads that are left keep what they have. */
    putOnPads: async () => {
      const { cut } = sampling;
      if (!cut) return false;
      const first = bank * PADS;
      const some = pieces.slice(first, first + PADS);
      const pads = parts().filter((_, at) => at !== PIANO);
      const together = (1 << some.length) - 1;
      const changes = some.flatMap((piece, at) => {
        const part = pads[at];
        if (!part) return [];
        const plain = { ...part, shape: PLAIN, movement: STILL };
        const [voice] = padsFor({ part: plain, cut, pieces: [piece], first: first + at });
        const stops = isAlone ? together : 1 << at;
        return voice ? [[at + 1, { ...voice, stops }] as const] : [];
      });
      const isDone = await sampling.change(changes);
      if (isDone) say(`Pads 1 to ${String(changes.length)} play them. Undo takes them off`);
      return isDone;
    },
  };
};

export type Chopping = ReturnType<typeof createChopping>;
