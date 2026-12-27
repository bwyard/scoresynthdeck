/** The loudest moments of something that still goes on, never more than fit on the screen. */
export type Growing = {
  readonly peaks: readonly number[];
  /** How many times it was told how loud it is for each of them, and how many of those the last one has. */
  readonly each: number;
  readonly inLast: number;
};
export const NOTHING: Growing = { peaks: [], each: 1, inLast: 1 };
export const MOST_PEAKS = 240;

const halved = (peaks: readonly number[]) =>
  peaks.flatMap((peak, at) => (at % 2 === 0 ? [Math.max(peak, peaks[at + 1] ?? 0)] : []));

/** One more moment. When there is no room, two of them become one. */
export const grown = ({ peaks, each, inLast }: Growing, loudness: number): Growing => {
  if (inLast < each) {
    const last = Math.max(peaks.at(-1) ?? 0, loudness);
    return { peaks: [...peaks.slice(0, -1), last], each, inLast: inLast + 1 };
  }
  if (peaks.length < MOST_PEAKS) return { peaks: [...peaks, loudness], each, inLast: 1 };
  return { peaks: [...halved(peaks), loudness], each: each * 2, inLast: 1 };
};

/** As a waveform that fills the screen from the left. */
export const outlineOf = ({ peaks }: Growing): readonly (readonly [low: number, high: number])[] =>
  Array.from({ length: MOST_PEAKS }, (_, at) => {
    const peak = Math.min(peaks[at] ?? 0, 1);
    return [-peak, peak];
  });
