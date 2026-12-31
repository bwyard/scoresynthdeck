import { STILL } from '../movement';
import { inRange } from '../notes';
import { PLAIN } from '../shape';
import { NO_STRIP } from '../strip';
import type { DeckEvent } from '../types/DeckEvent';
import type { Part } from '../types/Part';

/** What a part is after a knob of it was turned. The real rules are tested in Rust. */
const knobTurned = (part: Part, event: DeckEvent): Part => {
  switch (event.kind) {
    case 'knob':
      return { ...part, knobs: part.knobs.with(event.knob, inRange(event.value)) };
    case 'volume':
      return { ...part, volume: inRange(event.value) };
    case 'shape':
      return { ...part, shape: { ...part.shape, [event.dial]: inRange(event.value) } };
    case 'movement':
      return { ...part, movement: { ...part.movement, [event.dial]: inRange(event.value) } };
    case 'strip':
      return {
        ...part,
        strip: { ...NO_STRIP, ...part.strip, [event.dial]: inRange(event.value) },
      };
    default:
      return part;
  }
};

/** What a part is after this. It is the same one when nothing about its sound changes. */
export const partAfter = (part: Part, event: DeckEvent): Part => {
  switch (event.kind) {
    case 'part':
      return event.to;
    case 'tune':
      return { ...part, note: event.note };
    case 'sound':
    case 'ready': {
      const { sample: _sample, ...rest } = part;
      const { sound } = event;
      const { knobs, shape } = event.kind === 'ready' ? event : { knobs: part.knobs, shape: PLAIN };
      return { ...rest, sound, knobs, shape, movement: STILL };
    }
    default:
      return knobTurned(part, event);
  }
};
