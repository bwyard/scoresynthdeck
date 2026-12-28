import { hitAt } from './hits';
import type { Cursor } from './cursor';
import { listSlider } from './dials';
import { inRange, noteName } from './notes';
import { PIANO } from './parts';
import type { DeckEvent } from './types/DeckEvent';
import type { Song } from './types/Song';

/** Keys that are pressed within this time are a chord. The notes of a strummed one take longer. */
const TOGETHER = 60;
const STRUMMED = 900;
const FURTHEST = 16;
const NO_ARPEGGIO = 'Turn off the arpeggio first, in Easier playing';
const FAR = Array.from({ length: FURTHEST + 1 }, (_, by) => String(by));

type Played = Extract<DeckEvent, { kind: 'noteOn' }>;

/** Writes what is played on the keys and the pads into the list, one step after the other. */
export const createWriting = (cursor: Cursor) => {
  const { tape, say } = cursor;
  let isOn = $state(false);
  let by = $state(1);
  /** Where the last key was written, and when it was pressed. */
  let last: { readonly step: number; readonly at: number } | undefined;
  /** The step of every note, with the song after it. Undo goes back along them. */
  let trail: readonly { readonly step: number; readonly song: Song }[] = [];

  const isArpeggio = () => tape.song.easy.arpeggio !== 'off';

  /** The step this key is for. The next one is for the next key. */
  const stepFor = () => {
    const at = performance.now();
    const gap = tape.song.easy.strum === 'off' ? TOGETHER : STRUMMED;
    if (last && at - last.at < gap) return last.step;
    const { step } = cursor.spot();
    last = { step, at };
    cursor.place((step + by) % cursor.count());
    return step;
  };
  const isHere = (step: number, note: number) =>
    cursor.rows().some((row) => row.step === step && row.played?.note === note);
  /** Into the layer, or into the beat of what was played. */
  const put = async (step: number, { part, note, velocity: loudness }: Played) => {
    const shown = cursor.shown();
    if (shown.kind === 'beat') {
      cursor.show({ kind: 'beat', part });
      await tape.edit(hitAt(part, step * cursor.ticks(), note));
      return;
    }
    const length = cursor.ticks();
    const { layer } = shown;
    const at = step * length;
    await tape.edit({
      kind: 'note',
      how: { kind: 'write', layer, at, length, part, note, loudness },
    });
  };
  const write = async (step: number, played: Played) => {
    const name = noteName(played.note);
    if (isHere(step, played.note)) {
      say(`${name} is here already`);
      return;
    }
    await put(step, played);
    trail = [...trail, { step, song: tape.song }];
    const isLast = by > 0 && step + by >= cursor.count();
    say(`Wrote ${name}. ${isLast ? 'Now the list begins again' : 'Undo takes it away'}`);
  };

  const goOnBy = (next: number) => {
    by = inRange(next, 0, FURTHEST);
  };
  const stop = () => {
    isOn = false;
    last = undefined;
    trail = [];
  };

  return {
    get isOn() {
      return isOn;
    },
    /** How many steps it goes on after every key. */
    get by() {
      return by;
    },
    goOnBy,
    goOnFurther: (more: number) => {
      goOnBy(by + more);
    },
    slider: (knob: number) => listSlider({ name: 'Go on by', knob }, FAR, by),
    stop,
    toggle: () => {
      if (isOn) {
        stop();
        say('The keys only play again');
        return;
      }
      if (isArpeggio()) {
        say(NO_ARPEGGIO);
        return;
      }
      isOn = true;
      // A pad would open its own beat otherwise.
      cursor.show(cursor.shown());
      say('Press keys or pads. Together they are a chord');
    },
    /** Which part the piano keys play: in a beat, the sound that is written there. */
    get keysPart() {
      const shown = cursor.shown();
      return isOn && shown.kind === 'beat' ? shown.part : PIANO;
    },
    heard: (event: DeckEvent) => {
      if (!isOn || event.kind !== 'noteOn' || cursor.isClosed() || cursor.isBusy()) return;
      if (isArpeggio()) {
        say(NO_ARPEGGIO);
        return;
      }
      const step = stepFor();
      void cursor.inTurn(() => write(step, event));
    },
    /** Takes the last change back, and goes to its step when that was a key. */
    undo: async () => {
      const before = tape.song;
      const now = trail.at(-1);
      await tape.undo();
      if (now?.song !== before) return;
      const rest = trail.slice(0, -1);
      trail = rest.map((one, at) => (at === rest.length - 1 ? { ...one, song: tape.song } : one));
      last = undefined;
      cursor.place(now.step);
    },
  };
};
