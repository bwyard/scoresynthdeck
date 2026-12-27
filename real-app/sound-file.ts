import { readFileSync } from 'node:fs';
import { loudestOf, notesOf, strengthOf } from './hearing';

/** A chunk of a sound file has a name, then how long it is. */
const HEAD = 8;
/** The chunks begin after "RIFF", the length of everything and "WAVE". */
const FIRST = 12;
const BYTES = 3;
const LOUDEST = 2 ** 23;

const chunk = (file: Buffer, name: string, at = FIRST): Buffer => {
  if (at + HEAD > file.length) throw new Error(`the sound file has no "${name}"`);
  const length = file.readUInt32LE(at + 4);
  if (file.toString('latin1', at, at + 4) === name) {
    return file.subarray(at + HEAD, at + HEAD + length);
  }
  return chunk(file, name, at + HEAD + length + (length % 2));
};

/** Listens to a sound file that the app made. Times are in seconds. */
export const openSoundFile = (path: string) => {
  const file = readFileSync(path);
  const format = chunk(file, 'fmt ');
  const [channels, rate] = [format.readUInt16LE(2), format.readUInt32LE(4)];
  const sound = chunk(file, 'data');
  const width = channels * BYTES;
  const count = Math.floor(sound.length / width);
  /** Left only, when there are two sides. */
  const valuesOf = (from: number, to: number) => {
    const first = Math.round(from * rate);
    const length = Math.min(Math.round(to * rate), count) - first;
    return Array.from(
      { length },
      (_, at) => sound.readIntLE((first + at) * width, BYTES) / LOUDEST,
    );
  };
  return {
    channels,
    seconds: count / rate,
    most: (from: number, to: number) => loudestOf(valuesOf(from, to)),
    /** How much of one note is heard in a quarter of a second. */
    strength: (from: number, note: number) => strengthOf(valuesOf(from, from + 0.25), note),
    /** The notes from C3 to C6 that are heard in a quarter of a second. */
    notes: (from: number) => notesOf(valuesOf(from, from + 0.25), 48, 84),
  };
};
