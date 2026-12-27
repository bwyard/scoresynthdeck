import { describe, expect, it } from 'vitest';
import { grown, MOST_PEAKS, NOTHING, outlineOf } from './growing';

const after = (all: readonly number[]) => all.reduce(grown, NOTHING);

describe('a waveform that grows', () => {
  it('has a line for every moment, from the left', () => {
    expect(after([0.1, 0.5]).peaks).toEqual([0.1, 0.5]);
    const outline = outlineOf(after([0.1, 2]));
    expect(outline).toHaveLength(MOST_PEAKS);
    expect(outline.slice(0, 3)).toEqual([
      [-0.1, 0.1],
      [-1, 1],
      [-0, 0],
    ]);
  });

  it.each([0, 1, 239, 240, 241, 5_001, 9_999])(
    'never gets longer, and keeps a loud moment in its place: %i',
    (loud) => {
      const count = 10_000;
      const all = Array.from({ length: count }, (_, at) => (at === loud ? 0.9 : 0.1));
      const { peaks, each } = after(all);
      expect(peaks.length).toBeLessThanOrEqual(MOST_PEAKS);
      expect(peaks.indexOf(0.9)).toBe(Math.floor(loud / each));
      expect(peaks).toHaveLength(Math.ceil(count / each));
    },
  );
});
