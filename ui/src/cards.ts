import { type Slider, slidersOf } from './dials';
import { moveTo, movementSliders } from './movement';
import { setKnob, VOLUME_KNOB } from './parts';
import { SHAPE_DIALS, shapeSliders, shapeTo } from './shape';
import type { DeckEvent } from './types/DeckEvent';
import type { Part } from './types/Part';
import type { ShapeDial } from './types/ShapeDial';
import type { Sound } from './types/Sound';

/** A knob of a sound, and what the deck is asked for when it is turned. */
export type Setting = {
  readonly slider: Slider;
  readonly to: (value: number) => DeckEvent | undefined;
};
export type CardId = 'own' | 'filter' | 'envelope' | 'movement';
/** Settings that belong together. */
export type Card = {
  readonly id: CardId;
  readonly name: string;
  readonly settings: readonly Setting[];
};

/** Every sound has other knobs of its own, and nothing says what they do. So their card has the name of the sound. */
export const CARD_NAMES: Readonly<Record<Exclude<CardId, 'own'>, string>> = {
  filter: 'Filter',
  envelope: 'Envelope',
  movement: 'Movement',
};
const FILTER: readonly ShapeDial[] = ['cutoff', 'resonance'];
const isOfFilter = ({ knob }: Slider) => FILTER.some((dial) => dial === SHAPE_DIALS[knob]?.dial);

type Played = {
  readonly at: number;
  readonly part: Part | undefined;
  readonly sound: Sound | undefined;
  readonly name: string;
};
/** Every setting of the sound that a part plays. How loud it is has a knob on every page. */
export const cardsOf = ({ at, part, sound, name }: Played): readonly Card[] => {
  const settingsOf = (sliders: readonly Slider[], to: typeof shapeTo): readonly Setting[] =>
    sliders.map((slider) => ({ slider, to: (value) => to(at, slider.knob, value) }));
  const own = slidersOf(sound, part).filter(({ knob }) => knob !== VOLUME_KNOB);
  const shape = shapeSliders(part);
  const cards: readonly Card[] = [
    { id: 'own', name, settings: settingsOf(own, setKnob) },
    {
      id: 'filter',
      name: CARD_NAMES.filter,
      settings: settingsOf(shape.filter(isOfFilter), shapeTo),
    },
    {
      id: 'envelope',
      name: CARD_NAMES.envelope,
      settings: settingsOf(
        shape.filter((one) => !isOfFilter(one)),
        shapeTo,
      ),
    },
    {
      id: 'movement',
      name: CARD_NAMES.movement,
      settings: settingsOf(movementSliders(part, sound), moveTo),
    },
  ];
  return cards.filter(({ settings }) => settings.length > 0);
};
