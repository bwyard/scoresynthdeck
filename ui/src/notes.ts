const NAMES = ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#', 'B'] as const;
const OCTAVE = NAMES.length;
const LOWEST = { least: 24, most: 84 } as const;

export const noteName = (note: number) =>
  `${NAMES[note % OCTAVE] ?? ''}${String(Math.floor(note / OCTAVE) - 1)}`;

/** The name without the octave, as on a black key, which has little room. */
export const shortName = (note: number) => NAMES[note % OCTAVE] ?? '';

export const isBlack = (note: number) => NAMES[note % OCTAVE]?.endsWith('#') ?? false;

export const inRange = (value: number, least = 0, most = 1) =>
  Math.min(most, Math.max(least, value));

/** The lowest key of the piano after it was moved. */
export const movedBy = (lowest: number, octaves: number) =>
  inRange(lowest + octaves * OCTAVE, LOWEST.least, LOWEST.most);

type PianoKey = { note: number; isBlack: boolean; whitesBefore: number };

/** The keys of a piano, with how many white ones come before each. */
export const pianoKeys = (lowest: number, count: number): readonly PianoKey[] => {
  const notes = Array.from({ length: count }, (_, at) => lowest + at);
  const whites = notes.filter((note) => !isBlack(note));
  return notes.map((note) => ({
    note,
    isBlack: isBlack(note),
    whitesBefore: whites.filter((white) => white < note).length,
  }));
};
