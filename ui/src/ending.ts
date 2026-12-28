import type { Listed } from './dials';
import { barsText } from './song';
import type { Ending } from './types/Ending';
import type { EndingKind } from './types/EndingKind';

const BEATS_IN_A_BAR = 4;

const NAMES: Readonly<Record<EndingKind, string>> = {
  silence: 'Silence',
  rise: 'Rise',
  fade: 'Fade out',
};

const ending = (kind: EndingKind, beats: number): Ending => ({ kind, beats });
/** What a place can end with, besides nothing. */
const ALL: readonly Ending[] = [
  ending('silence', 1),
  ending('silence', 2),
  ending('silence', BEATS_IN_A_BAR),
  ...[1, 2, 4].map((bars) => ending('rise', bars * BEATS_IN_A_BAR)),
  ...[1, 2, 4, 8].map((bars) => ending('fade', bars * BEATS_IN_A_BAR)),
];

const lengthText = (beats: number) => {
  if (beats % BEATS_IN_A_BAR === 0) return barsText(beats / BEATS_IN_A_BAR);
  return beats === 1 ? '1 beat' : `${String(beats)} beats`;
};
export const endingName = ({ kind }: Ending) => NAMES[kind];
export const endingText = (it: Ending) => `${endingName(it)} ${lengthText(it.beats)}`;

const isSame = (one: Ending, other: Ending) => one.kind === other.kind && one.beats === other.beats;

/** The endings for a place of so many bars. One that is longer is only there when the place has it already. */
const endingsFor = (bars: number, now: Ending | undefined) => {
  const fitting = ALL.filter(({ beats }) => beats <= bars * BEATS_IN_A_BAR);
  return now && !fitting.some((it) => isSame(it, now)) ? [...fitting, now] : fitting;
};

type Ends = {
  readonly bars: number;
  readonly now: Ending | null | undefined;
  readonly choose: (ending: Ending | null) => unknown;
};

/** The list from which a knob picks how a place ends. */
export const endingList = ({ bars, now, choose }: Ends): Listed => {
  const all = endingsFor(bars, now ?? undefined);
  return {
    name: 'Ending',
    choices: ['None', ...all.map(endingText)],
    at: now ? all.findIndex((it) => isSame(it, now)) + 1 : 0,
    choose: (at) => choose(all[at - 1] ?? null),
  };
};
