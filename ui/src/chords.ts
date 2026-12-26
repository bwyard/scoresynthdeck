import { shortName } from './notes';

const OCTAVE = 12;
/** How far the notes of a chord are above its root. */
const CHORDS: ReadonlyMap<string, string> = new Map([
  ['4,7', 'major'],
  ['3,7', 'minor'],
  ['3,6', 'diminished'],
  ['4,8', 'augmented'],
  ['2,7', 'sus 2'],
  ['5,7', 'sus 4'],
  ['7', 'power chord'],
  ['4,7,10', '7'],
  ['4,7,11', 'major 7'],
  ['3,7,10', 'minor 7'],
  ['3,6,10', 'half-diminished'],
  ['3,6,9', 'diminished 7'],
  ['2,4,7', 'add 9'],
  ['2,4,7,11', 'major 9'],
  ['2,3,7,10', 'minor 9'],
  ['2,4,7,10', '9'],
]);

const above = (root: number, notes: readonly number[]) =>
  [...new Set(notes.map((note) => (((note - root) % OCTAVE) + OCTAVE) % OCTAVE))]
    .filter((distance) => distance > 0)
    .toSorted((one, other) => one - other)
    .join(',');

/** The name of a chord, if these notes are one. The lowest note is tried as its root first. */
export const chordName = (notes: readonly number[]) =>
  notes
    .toSorted((one, other) => one - other)
    .flatMap((root) => {
      const kind = CHORDS.get(above(root, notes));
      return kind ? [`${shortName(root)} ${kind}`] : [];
    })
    .at(0);
