import type { Deck } from './deck';
import { chosenAt, listSlider, type Slider } from './dials';
import type { Layering } from './layering.svelte';
import { ALL_GRIDS, gridText, isSameGrid } from './lengths';
import { inRange } from './notes';
import type { Tape } from './tape.svelte';
import { createTurns } from './turns';
import type { Grid } from './types/Grid';
import type { HowFar } from './types/HowFar';
import type { Layer } from './types/Layer';
import type { NoteLength } from './types/NoteLength';
import type { Pull } from './types/Pull';

/** How far a note goes while it is recorded. */
export type Recorded = 'off' | HowFar;
export const RECORDED: readonly { readonly how: Recorded; readonly name: string }[] = [
  { how: 'off', name: 'Off' },
  { how: 50, name: 'A little' },
  { how: 100, name: 'Fully' },
];
/** How much of the way a layer goes at once, in percent. */
const STRENGTHS: readonly HowFar[] = [25, 50, 75, 100];
const strengthText = (howFar: HowFar) => `${String(howFar)}%`;

type Around = {
  readonly deck: Pick<Deck, 'pullRecorded'>;
  readonly tape: Pick<Tape, 'song' | 'edit' | 'recording' | 'listening'>;
  readonly layering: Pick<Layering, 'at' | 'row' | 'rows' | 'choose'>;
  readonly say: (message: string) => void;
};

const LAYER_KNOB = 0;
const LENGTH_KNOB = 1;
const RECORDED_KNOB = 2;
const STRENGTH_KNOB = 3;

/** Why a layer has nothing to pull, if it has not. */
export const stays = (layer: Layer | undefined) => {
  if (!layer) return 'The beat is in time already. Choose a layer with + to pull what you played.';
  if (layer.notes.length > 0) return undefined;
  if (layer.sweep) return 'This turns a knob. It has no notes to pull.';
  if (layer.lines.length > 0) return 'This is a line of the theremin. It stays as it is.';
  return layer.sounds.length > 0
    ? 'This is what the microphone recorded. It stays as it is.'
    : 'Nothing is in this layer yet.';
};

/** When its notes begin, to see whether any of them moved. */
const beginsOf = (layer: Layer | undefined) => layer?.notes.map(({ at }) => at).join() ?? '';

const pulledText = ({ grid, howFar }: Pull) => {
  const way = howFar === 100 ? '' : `${strengthText(howFar)} of the way `;
  return `Pulled ${way}to the nearest ${gridText(grid)}. Undo brings it back`;
};

/** Pull into time. It is for playing, so no song has it, and it is off when the app begins. */
export const createPulling = ({ deck, tape, layering, say }: Around) => {
  let grid = $state.raw<Grid>({ length: 'sixteenth', triplet: false });
  let recorded = $state<Recorded>('off');
  let strengthAt = $state(STRENGTHS.length - 1);
  const strength = $derived(STRENGTHS[strengthAt] ?? 100);
  const inTurn = createTurns();
  const at = $derived(layering.row?.layer ?? null);
  const layer = $derived(at === null ? undefined : tape.song.layers[at]);

  const tell = () => {
    deck.pullRecorded(recorded === 'off' ? null : { grid, howFar: recorded });
  };
  const setGrid = (next: Grid) => {
    grid = next;
    if (recorded !== 'off') tell();
  };
  const setRecorded = (next: Recorded) => {
    recorded = next;
    tell();
  };
  const setStrength = (next: number) => {
    strengthAt = inRange(next, 0, STRENGTHS.length - 1);
  };
  /** The layer, the length and how far are those of the press, whatever is chosen before its turn. */
  const pull = () => {
    const [mine, how, count, part] = [
      at,
      { grid, howFar: strength },
      tape.song.layers.length,
      tape.song.open,
    ];
    return inTurn(async () => {
      // With a layer less, or in another part, that number can be another layer.
      const isGone = tape.song.layers.length < count || tape.song.open !== part;
      if (mine === null || isGone) return;
      if (tape.recording || tape.listening) {
        say('Finish the recording first');
        return;
      }
      const before = beginsOf(tape.song.layers[mine]);
      if (!(await tape.edit({ kind: 'pull', layer: mine, pull: how }))) return;
      const hasMoved = beginsOf(tape.song.layers[mine]) !== before;
      say(hasMoved ? pulledText(how) : 'It is in time already');
    });
  };

  const gridAt = $derived(ALL_GRIDS.findIndex((one) => isSameGrid(one, grid)));
  const recordedAt = $derived(RECORDED.findIndex(({ how }) => how === recorded));
  const dials = $derived.by((): readonly Slider[] => [
    {
      ...listSlider(
        { name: 'Layer', knob: LAYER_KNOB },
        layering.rows.map(({ name }) => name),
        layering.at,
      ),
      text: at === null ? 'Beat' : String(at + 1),
    },
    listSlider({ name: 'Nearest', knob: LENGTH_KNOB }, ALL_GRIDS.map(gridText), gridAt),
    listSlider(
      { name: 'Record', knob: RECORDED_KNOB },
      RECORDED.map(({ name }) => name),
      recordedAt,
    ),
    listSlider({ name: 'How far', knob: STRENGTH_KNOB }, STRENGTHS.map(strengthText), strengthAt),
  ]);
  const chooseAt: Readonly<Record<number, (at: number) => void>> = {
    [LAYER_KNOB]: layering.choose,
    [LENGTH_KNOB]: (at) => {
      setGrid(ALL_GRIDS[inRange(at, 0, ALL_GRIDS.length - 1)] ?? grid);
    },
    [RECORDED_KNOB]: (at) => {
      setRecorded(RECORDED[inRange(at, 0, RECORDED.length - 1)]?.how ?? recorded);
    },
    [STRENGTH_KNOB]: setStrength,
  };
  const placeOf = (knob: number) => [layering.at, gridAt, recordedAt, strengthAt][knob] ?? 0;

  return {
    get grid() {
      return grid;
    },
    get recorded() {
      return recorded;
    },
    get strengthText() {
      return strengthText(strength);
    },
    turnStrength: (by: number) => {
      setStrength(strengthAt + by);
    },
    /** Why the chosen layer has nothing to pull, if it has not. */
    get stays() {
      return stays(layer);
    },
    chooseLength: (length: NoteLength) => {
      setGrid({ ...grid, length });
    },
    toggleTriplet: () => {
      setGrid({ ...grid, triplet: !grid.triplet });
    },
    setRecorded,
    nextLayer: (by: number) => {
      layering.choose(layering.at + by);
    },
    pull,
    get dials() {
      return dials;
    },
    turnBy: (knob: number, clicks: number) => {
      chooseAt[knob]?.(placeOf(knob) + clicks);
    },
    turnTo: (knob: number, value: number) => {
      const slider = dials.find((one) => one.knob === knob);
      if (slider) chooseAt[knob]?.(chosenAt(slider.choices, value));
    },
  };
};
