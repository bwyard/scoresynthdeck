import type { Deck } from './deck';
import { lengthOf, loudnessOf, type Pen, type Place, pointAt, rubbed } from './drawing';
import type { Tape } from './tape.svelte';
import { REACH } from './theremin';
import type { Point } from './types/Point';

/** Drawing for the theremin. A line sounds while it is drawn, and stays when the pen lifts. */
export const createDrawing = (deck: Pick<Deck, 'play'>, tape: Tape) => {
  let isOn = $state(false);
  let isErasing = $state(false);
  let toNotes = $state(false);
  let stroke = $state.raw<readonly Point[]>([]);
  let rubbing = $state.raw<readonly Place[]>([]);
  /** What the deck told about a pen last. */
  let told: Pen = null;

  const lines = $derived(
    tape.song.layers.filter(({ muted }) => !muted).flatMap((layer) => layer.lines),
  );
  const letGo = () => {
    deck.play({ kind: 'drawing', pitch: REACH.least, volume: 0 });
  };
  const draw = (places: readonly Place[], pen: Pen) => {
    const loop = { length: lengthOf(tape.song), volume: loudnessOf(pen), toNotes };
    stroke = [...stroke, ...places.map((place) => pointAt(place, loop))];
    const last = stroke.at(-1);
    if (last) deck.play({ kind: 'drawing', pitch: last.pitch, volume: last.volume });
  };
  const keepLine = async () => {
    const drawn = stroke;
    if (drawn.length === 0) return;
    letGo();
    await tape.draw(drawn);
    // It stays until the song has it, unless the next one has begun by then.
    if (stroke === drawn) stroke = [];
  };
  const rub = async () => {
    if (rubbing.length === 0) return;
    const { from, to } = rubbed(rubbing);
    rubbing = [];
    const length = lengthOf(tape.song);
    await tape.erase(Math.round(from * length), Math.round(to * length));
  };

  return {
    get isOn() {
      return isOn;
    },
    toggle: () => {
      isOn = !isOn;
    },
    get isErasing() {
      return isErasing;
    },
    toggleErasing: () => {
      isErasing = !isErasing;
    },
    /** Whether a line is pulled towards the notes. */
    get toNotes() {
      return toNotes;
    },
    togglePull: () => {
      toNotes = !toNotes;
    },
    get lines() {
      return lines;
    },
    get stroke() {
      return stroke;
    },
    /** What the eraser went over. */
    get rubbed() {
      return rubbing.length > 0 ? rubbed(rubbing) : undefined;
    },
    get told() {
      return told;
    },
    press: (pen: Pen) => {
      told = pen;
    },
    /** A pen, finger or mouse comes down. */
    begin: (places: readonly Place[], pen: Pen) => {
      stroke = [];
      rubbing = [];
      if (isErasing || pen?.[1]) rubbing = places;
      else draw(places, pen);
    },
    move: (places: readonly Place[], pen: Pen) => {
      if (rubbing.length > 0) rubbing = [...rubbing, ...places];
      else draw(places, pen);
    },
    end: async () => {
      await keepLine();
      await rub();
    },
    /** Forgets what was not finished. */
    cancel: () => {
      if (stroke.length > 0) letGo();
      stroke = [];
      rubbing = [];
    },
    clear: tape.clearLines,
  };
};

export type Drawing = ReturnType<typeof createDrawing>;
