const RATE = 48_000;
/** How strong a note is next to the strongest one, before it counts. */
const COUNTS = 0.25;
const FAINT = 0.002;

/** How much of one note is in a sound. */
export const strengthOf = (values: readonly number[], note: number) => {
  const turn = (2 * Math.PI * 440 * 2 ** ((note - 69) / 12)) / RATE;
  const fade = (2 * Math.PI) / values.length;
  const [across, up] = values.reduce<readonly [number, number]>(
    ([x, y], value, at) => {
      const part = value * (1 - Math.cos(fade * at));
      return [x + part * Math.cos(turn * at), y + part * Math.sin(turn * at)];
    },
    [0, 0],
  );
  return (2 * Math.hypot(across, up)) / values.length;
};

export const loudestOf = (values: readonly number[]) =>
  values.reduce((most, value) => Math.max(most, Math.abs(value)), 0);

type Quiet = { readonly now: number; readonly longest: number };
/** How many values in a row were nearly silent, and the most there have been. */
export const quietAfter = (before: Quiet, values: readonly number[]): Quiet =>
  values.reduce<Quiet>(({ now, longest }, value) => {
    const next = Math.abs(value) < FAINT ? now + 1 : 0;
    return { now: next, longest: Math.max(longest, next) };
  }, before);

/** The notes that are heard, of those from `low` to `high`. Middle C is 60. */
export const notesOf = (values: readonly number[], low: number, high: number) => {
  const all = Array.from({ length: high - low + 1 }, (_, at) => ({
    note: low + at,
    strength: strengthOf(values, low + at),
  }));
  const most = Math.max(FAINT, ...all.map(({ strength }) => strength));
  return all.filter(({ strength }) => strength > most * COUNTS).map(({ note }) => note);
};
