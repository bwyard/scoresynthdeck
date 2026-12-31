import { type CardId, cardsOf } from './cards';
import type { Deck } from './deck';
import type { Slider } from './dials';
import { inRange } from './notes';
import { TURN } from './parts';
import type { DeckEvent } from './types/DeckEvent';
import type { Part } from './types/Part';
import type { Sound } from './types/Sound';

/** All but the last three say how it is now. */
type Around = {
  readonly parts: () => readonly Part[];
  readonly selected: () => number;
  readonly sound: () => Sound | undefined;
  readonly name: (part: number) => string | undefined;
  readonly isRecording: () => boolean;
  readonly deck: Pick<Deck, 'play'>;
  readonly select: (part: number) => void;
  readonly say: (message: string) => void;
};
/** One turn of a knob, however far it went, and what brings the old value back. */
type Turn = {
  readonly part: number;
  readonly card: CardId;
  readonly knob: number;
  readonly back: DeckEvent;
};
const isSameKnob = (one: Turn | undefined, other: Turn) =>
  one?.part === other.part && one.card === other.card && one.knob === other.knob;

/** All settings of the chosen sound on one page, a few on every card. */
export const createAdjusting = (around: Around) => {
  const { parts, selected, sound, name, isRecording, deck, select, say } = around;
  let chosenId = $state<CardId>('own');
  /**
   * What Undo takes back on this page. The deck itself does not remember where a knob was, apart from while it
   * records, when a turn becomes a part of the song.
   */
  let turns = $state.raw<readonly Turn[]>([]);

  const cards = $derived.by(() => {
    const at = selected();
    return cardsOf({ at, part: parts()[at], sound: sound(), name: name(at) ?? '...' });
  });
  const chosen = $derived(cards.find(({ id }) => id === chosenId) ?? cards[0]);

  const remember = (turn: Turn) => {
    if (isRecording()) turns = [];
    else if (!isSameKnob(turns.at(-1), turn)) turns = [...turns, turn];
  };
  const turn = (card: CardId | undefined, knob: number, next: (value: number) => number) => {
    const setting = cards.find(({ id }) => id === card)?.settings[knob];
    if (!card || !setting) return;
    const { value: old } = setting.slider;
    const value = inRange(next(old));
    const [event, back] = [setting.to(value), setting.to(old)];
    if (value === old || !event || !back) return;
    remember({ part: selected(), card, knob, back });
    deck.play(event);
  };

  return {
    get cards() {
      return cards;
    },
    /** The card that the knobs under the screen turn. */
    get chosen() {
      return chosen;
    },
    choose: (card: CardId) => {
      chosenId = card;
    },
    /** Turns a knob of any card, which is the chosen one from then on. */
    slide: (card: CardId, knob: number, value: number) => {
      chosenId = card;
      turn(card, knob, () => value);
    },
    get dials(): readonly Slider[] {
      return chosen?.settings.map(({ slider }, knob) => ({ ...slider, knob })) ?? [];
    },
    turnTo: (knob: number, value: number) => {
      turn(chosen?.id, knob, () => value);
    },
    turnBy: (knob: number, clicks: number) => {
      turn(chosen?.id, knob, (value) => value + clicks * TURN);
    },
    get canUndo() {
      return turns.length > 0;
    },
    /** Takes the last turn back, and shows the card where that was. */
    undo: () => {
      const last = turns.at(-1);
      if (!last) return;
      turns = turns.slice(0, -1);
      select(last.part);
      chosenId = last.card;
      deck.play(last.back);
      say('Undone');
    },
    /** When what comes next has nothing to do with these turns any more. */
    forget: () => {
      turns = [];
    },
  };
};
