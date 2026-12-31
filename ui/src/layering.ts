import { type Slider, sliderOf } from './dials';
import { layerName } from './layers';
import { inRange } from './notes';
import { barsText, roundOf } from './song';
import type { Layer } from './types/Layer';
import type { Song } from './types/Song';
import type { When } from './types/When';

/** The beat, or a layer by its number in the list. */
export type LayerRow = {
  readonly layer: number | null;
  readonly name: string;
  readonly muted: boolean;
  readonly volume: number;
  /** After how many bars it begins again, and whether that is with its part. The beat has one bar. */
  readonly bars: number;
  readonly isWhole: boolean;
  /** How long it can be. A slow move can be longer than its part. */
  readonly most: number;
  /** Whether it turns a knob, and has nothing that is loud or soft. */
  readonly isMove: boolean;
  /** In which bars it is heard while it is on. */
  readonly when: When;
  /** Whether it is so only here. */
  readonly different: boolean;
  /** Whether it has more than one sound that can get a layer of its own. */
  readonly splits: boolean;
};

/** As loud as it was made. It is the middle of the slider, so that it can be louder too. */
const AS_MADE = 1;
export const LOUDEST = 2;
export const LOUD_KNOB = 1;
const OFF = 'Off';
/** What it says beside the name, and what the knob calls it. */
const HEARD: Readonly<Record<When, { readonly name: string; readonly about: string }>> = {
  always: { name: 'On', about: '' },
  lastBar: { name: 'Last bar only', about: 'last bar only' },
  notLastBar: { name: 'Not last bar', about: 'not in the last bar' },
};
export const WHENS: readonly When[] = ['always', 'lastBar', 'notLastBar'];
export const HEARD_CHOICES = [OFF, ...WHENS.map((when) => HEARD[when].name)];
export const heardAt = ({ muted, when }: LayerRow) => (muted ? 0 : WHENS.indexOf(when) + 1);

export const volumeText = (volume: number) => String(Math.round(volume * 100));

const BEAT = {
  layer: null,
  name: 'Beat',
  bars: 1,
  isWhole: true,
  most: 1,
  isMove: false,
  splits: false,
} as const;
const rowOf = (one: Layer, layer: number, song: Song): LayerRow => {
  const isMove = one.sweep !== null;
  const most = isMove ? song.longestMove : song.bars;
  const bars = roundOf(one, { bars: most });
  return {
    layer,
    name: `${String(layer + 1)} ${layerName(one)}`,
    muted: one.muted,
    volume: one.volume,
    when: one.when,
    bars,
    isWhole: bars === most,
    most,
    isMove,
    different: one.different,
    splits: one.splits,
  };
};
export const rowsOf = (song: Song): readonly LayerRow[] => [
  { ...song.beat, ...BEAT, different: song.beatDifferent },
  ...song.layers.map((one, layer) => rowOf(one, layer, song)),
];

const roundText = ({ isMove, isWhole, bars, when }: LayerRow) => {
  if (isMove) return barsText(bars);
  // What is only in one bar is not in every bar.
  return isWhole || when === 'lastBar' ? '' : `every ${bars === 1 ? 'bar' : barsText(bars)}`;
};

/** What is special about it, for beside its name. */
export const aboutRow = (row: LayerRow) =>
  [roundText(row), HEARD[row.when].about, row.different ? 'different here' : '']
    .filter(Boolean)
    .join(', ');

/** A knob that comes past where it was made stops there. */
export const volumeAfter = (volume: number, by: number) => {
  const next = Math.round((volume + by) * 100) / 100;
  const isPast = (volume - AS_MADE) * (next - AS_MADE) < 0;
  return isPast ? AS_MADE : inRange(next, 0, LOUDEST);
};

export const loudnessSlider = ({ volume }: LayerRow): Slider => ({
  ...sliderOf(
    { name: 'How loud', ends: ['Quiet', 'Loud'], choices: [] },
    LOUD_KNOB,
    volume / LOUDEST,
  ),
  text: volumeText(volume),
  most: LOUDEST * 100,
});
