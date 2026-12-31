import { aboutLayer, beatCells, isEmptyLayer, layerCells, type Line, withOwnNames } from './grid';
import { beatOf } from './hits';
import { createHold } from './hold.svelte';
import type { Layering } from './layering.svelte';
import { isWaiting, layerName } from './layers';
import { isSameShown, type Shown } from './listing';
import { closedText } from './listing-text';
import { inRange } from './notes';
import { PIANO } from './parts';
import { stepInRound, STEPS } from './song';
import { isPartOff } from './strip';
import type { Tape } from './tape.svelte';
import type { Layer } from './types/Layer';
import type { Part } from './types/Part';

type Around = {
  readonly tape: Tape;
  readonly layering: Layering;
  readonly parts: () => readonly Part[];
  readonly selected: () => number;
  readonly select: (part: number) => void;
  readonly name: (part: number) => string;
};

const NONE = { section: 0, parts: [] };
const partOf = (of: Shown) => (of.kind === 'beat' ? of.part : PIANO);

export const createGridRows = ({ tape, layering, parts, selected, select, name }: Around) => {
  let wanted = $state.raw<Shown | undefined>();
  let stays = $state.raw<{ readonly section: number; readonly parts: readonly number[] }>(NONE);
  let wantedBar = $state(0);
  const holding = createHold(tape);

  const song = $derived(tape.song);
  const step = $derived(stepInRound(tape.step, song.bars));
  const isFollowing = $derived(!holding.isHeld && step !== null);
  const bar = $derived(
    isFollowing ? Math.floor((step ?? 0) / STEPS) : inRange(wantedBar, 0, song.bars - 1),
  );

  const isKept = (part: number) => stays.section === song.open && stays.parts.includes(part);
  const beatLine = (part: number): Line => ({
    of: { kind: 'beat', part },
    name: name(part),
    about: song.beat.muted || isPartOff(song.mixer, part) ? 'off' : '',
    cells: beatCells(beatOf(song, part), parts()[part]?.note),
  });
  const layerLine = (layer: Layer, index: number): Line => {
    const level = layering.rows[index + 1];
    return {
      of: { kind: 'layer', layer: index },
      name: isWaiting({ ...layer, muted: false }) ? name(PIANO) : layerName(layer),
      about: level ? aboutLayer(level, layer, song) : '',
      closed: closedText(layer),
      cells: layerCells(layer, song, bar),
    };
  };
  const lines = $derived(
    withOwnNames([
      ...parts().flatMap((_, part) => {
        const isHere = isKept(part) || beatOf(song, part).length > 0;
        return isHere ? [beatLine(part)] : [];
      }),
      ...song.layers.map(layerLine),
    ]),
  );
  const at = $derived(
    Math.max(
      lines.findIndex(({ of }) => wanted !== undefined && isSameShown(of, wanted)),
      0,
    ),
  );
  const line = $derived(lines[at]);
  const part = $derived(line ? partOf(line.of) : selected());
  const layer = $derived(line?.of.kind === 'layer' ? line.of.layer : undefined);

  const voiceOf = (index: number) => {
    const layer = song.layers[index];
    const isPlain = layer !== undefined && isEmptyLayer(layer);
    return layer?.voice ?? (isPlain ? parts()[PIANO] : undefined);
  };

  return {
    get lines() {
      return lines;
    },
    get at() {
      return at;
    },
    get line() {
      return line;
    },
    get part() {
      return part;
    },
    get layer() {
      return layer;
    },
    get bar() {
      return bar;
    },
    voiceOf,
    isNow: (one: number) => step === bar * STEPS + one,
    hold: () => {
      wantedBar = bar;
      holding.hold();
    },
    goToBar: (next: number) => {
      holding.hold();
      wantedBar = inRange(next, 0, song.bars - 1);
    },
    choose: (of: Shown) => {
      wanted = of;
      layering.choose(of.kind === 'layer' ? of.layer + 1 : 0);
      select(partOf(of));
    },
    keep: (part: number) => {
      if (isKept(part)) return;
      const parts = stays.section === song.open ? stays.parts : [];
      stays = { section: song.open, parts: [...parts, part] };
    },
    forget: () => {
      stays = NONE;
    },
    /** Another part or Undo can take the chosen row away, and after Stop the same bar stays. */
    follow: () => {
      if (part !== selected()) select(part);
      if (isFollowing) wantedBar = bar;
    },
  };
};
export type GridRows = ReturnType<typeof createGridRows>;
