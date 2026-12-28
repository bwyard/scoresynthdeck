import type { Deck } from './deck';
import type { BeatState } from './types/BeatState';
import type { BeatWay } from './types/BeatWay';
import type { SharedBeat } from './types/SharedBeat';

const NOTHING: SharedBeat = {
  way: 'off',
  state: 'off',
  outputs: [],
  output: null,
  source: null,
  tempo: null,
};

export const WAYS: readonly { readonly way: BeatWay; readonly name: string }[] = [
  { way: 'off', name: 'Off' },
  { way: 'leads', name: 'This deck leads' },
  { way: 'follows', name: 'This deck follows' },
];

const TEXTS: Readonly<Record<BeatState, (shared: SharedBeat) => string>> = {
  off: () => 'The deck keeps time by itself',
  leads: ({ output }) => `Leads ${output ?? ''}`,
  noDevice: ({ output }) =>
    output === null ? 'Pick the device that follows' : `${output} is not plugged in`,
  follows: ({ source, tempo }) => `Follows ${source ?? ''} at speed ${String(tempo ?? '')}`,
  waits: () => 'Waiting for the clock of another device',
  lost: () => 'The clock is lost. The song goes on at the same speed',
};

/** The beat that the deck shares with other MIDI devices. The deck keeps the choice, and it is not in the song. */
export const createSharing = (
  deck: Pick<Deck, 'sharedBeat' | 'shareBeat' | 'useOutput'>,
  say: (message: string) => void,
) => {
  let shared = $state.raw(NOTHING);
  const show = (next: SharedBeat) => {
    const before = shared.state;
    shared = next;
    if (next.state === 'lost' && before !== 'lost') say(TEXTS.lost(next));
    if (next.state === 'follows' && before === 'lost') say('The clock is back');
  };
  const look = async () => {
    show(await deck.sharedBeat());
  };
  return {
    get way() {
      return shared.way;
    },
    /** How it goes now, in words. */
    get text() {
      return TEXTS[shared.state](shared);
    },
    get output() {
      return shared.output;
    },
    /** The devices to lead. One that was pulled out stays in the list. */
    get outputs(): readonly string[] {
      const { output, outputs } = shared;
      return output === null || outputs.includes(output) ? outputs : [...outputs, output];
    },
    share: async (way: BeatWay) => {
      await deck.shareBeat(way);
      await look();
    },
    lead: async (output: string | null) => {
      await deck.useOutput(output);
      await look();
    },
    show,
    look,
  };
};
