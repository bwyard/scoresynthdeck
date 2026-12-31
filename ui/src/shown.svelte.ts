import { beatOf } from './hits';
import { isWaiting, layerName } from './layers';
import { isSameShown, type Shown } from './listing';
import { closedText, hiddenText } from './listing-text';
import { partName, PIANO } from './parts';
import { roundOf } from './song';
import type { Tape } from './tape.svelte';

type Around = {
  readonly tape: Pick<Tape, 'song'>;
  readonly selected: () => number;
  readonly parts: () => number;
  readonly name: (part: number) => string;
};
type Choice = { readonly shown: Shown; readonly name: string };

/** The layer, or the beat of a sound, that Notes shows. */
export const createShown = ({ tape, selected, parts, name }: Around) => {
  let wanted = $state.raw<Shown | undefined>();

  const layerOf = (shown: Shown) =>
    shown.kind === 'layer' ? tape.song.layers[shown.layer] : undefined;
  const isThere = (shown: Shown) => shown.kind === 'beat' || layerOf(shown) !== undefined;
  const first = $derived.by((): Shown => {
    const layer = tape.song.layers.findIndex((one) => closedText(one) === undefined);
    return layer < 0 ? { kind: 'beat', part: selected() } : { kind: 'layer', layer };
  });
  const shown = $derived(wanted && isThere(wanted) ? wanted : first);
  const layer = $derived(layerOf(shown));
  const closed = $derived(layer && closedText(layer));
  const bars = $derived(shown.kind === 'beat' ? 1 : roundOf(layer, tape.song));
  const about = $derived.by(() => {
    if (!layer) return 'This beat goes round every bar';
    const isNew = layer.notes.length === 0 && layer.voice !== undefined;
    if (isNew && selected() === PIANO) return `A note here gets ${layerName(layer)}`;
    return isNew || isWaiting(layer)
      ? `A note here gets ${name(selected())}`
      : hiddenText(layer, bars);
  });

  const hasBeat = (part: number) =>
    part === selected() ||
    (shown.kind === 'beat' && part === shown.part) ||
    beatOf(tape.song, part).length > 0;
  const layerChoices = $derived(
    tape.song.layers.flatMap((one, layer): readonly Choice[] =>
      one.sweep
        ? []
        : [
            {
              shown: { kind: 'layer', layer },
              name: `${String(layer + 1)} ${layerName(one)}${one.muted ? ' (off)' : ''}`,
            },
          ],
    ),
  );
  const beatChoices = $derived(
    Array.from({ length: parts() }, (_, part) => part)
      .filter(hasBeat)
      .map(
        (part): Choice => ({
          shown: { kind: 'beat', part },
          name: `Beat of ${partName(part)}, ${name(part)}`,
        }),
      ),
  );
  const choices = $derived([...layerChoices, ...beatChoices]);

  return {
    get now() {
      return shown;
    },
    show: (next: Shown) => {
      wanted = next;
    },
    get layer() {
      return layer;
    },
    get closed() {
      return closed;
    },
    get bars() {
      return bars;
    },
    get about() {
      return about;
    },
    get choices() {
      return choices;
    },
    get at() {
      return choices.findIndex((choice) => isSameShown(choice.shown, shown));
    },
    get partOfNewNotes() {
      return shown.kind === 'beat' ? shown.part : selected();
    },
  };
};
