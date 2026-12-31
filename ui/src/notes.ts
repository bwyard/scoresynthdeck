const NAMES = ['C', 'C#', 'D', 'D#', 'E', 'F', 'F#', 'G', 'G#', 'A', 'A#', 'B'] as const;
const OCTAVE = NAMES.length;
/** Where the piano begins. */
export const MIDDLE_C = 60;
/** A small MIDI keyboard gets from one to the other with its octave buttons. */
const LOWEST = { least: 0, most: 96 } as const;
/** How many keys the piano on the screen has: two octaves, and the C above them. */
export const KEY_COUNT = 2 * OCTAVE + 1;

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

/** Whether the piano shows this note. */
export const isShown = (lowest: number, note: number) =>
  note >= lowest && note < lowest + KEY_COUNT;

/** The lowest key of the piano after it was moved by as few octaves as it takes to show this note. */
export const movedTo = (lowest: number, note: number) => {
  const down = Math.max(0, Math.ceil((lowest - note) / OCTAVE));
  const up = Math.max(0, Math.ceil((note - lowest - KEY_COUNT + 1) / OCTAVE));
  return movedBy(lowest, up - down);
};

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
