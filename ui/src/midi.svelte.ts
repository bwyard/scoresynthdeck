import type { Deck } from './deck';
import { noteName } from './notes';
import type { Assigned } from './types/Assigned';
import type { Handle } from './types/Handle';
import type { Midi } from './types/Midi';

const NOTHING: Midi = { jobs: [], assigned: [], learning: null, bend: 2 };

/** Such as "Launchkey, number 21" or "Launchkey, key C2". Most devices only use the first channel. */
export const handleName = ({ device, kind, channel, number }: Handle) =>
  [
    device,
    ...(channel === 0 ? [] : [`channel ${String(channel + 1)}`]),
    kind === 'note' ? `key ${noteName(number)}` : `number ${String(number)}`,
  ].join(', ');

/** How far the pitch of a keyboard can go. */
export const BENDS = Array.from({ length: 12 }, (_, before) => ({
  at: before + 1,
  name: before === 0 ? '1 half step up and down' : `${String(before + 1)} half steps up and down`,
}));

/** What the knobs, buttons and pedals of MIDI devices do. The deck keeps it, and it is not in the song. */
export const createMidi = (
  deck: Pick<Deck, 'midi' | 'learn' | 'forget' | 'turnRound' | 'bend'>,
  say: (message: string) => void,
) => {
  const forget = (handle: Handle | null) =>
    deck.forget(handle).catch((problem: unknown) => {
      say(`Not removed: ${String(problem)}`);
    });
  let midi = $state.raw(NOTHING);
  const learning = $derived(midi.jobs.find(({ id }) => id === midi.learning));
  const doneBy = (job: string): readonly Assigned[] =>
    midi.assigned.filter((assigned) => assigned.job === job);
  return {
    /** Every job, and what does it. */
    get jobs() {
      return midi.jobs.map((job) => ({ ...job, doneBy: doneBy(job.id) }));
    },
    get count() {
      return midi.assigned.length;
    },
    /** The job that goes to whatever is touched next. */
    get learning() {
      return learning;
    },
    toggleLearning: (job: string) => {
      deck.learn(midi.learning === job ? null : job);
    },
    forget,
    forgetAll: () => forget(null),
    /** For a pedal that is wired the other way round. */
    turnRound: (handle: Handle) => {
      deck.turnRound(handle);
    },
    /** How many half steps the pitch goes up and down. */
    get bend() {
      return midi.bend;
    },
    setBend: (notes: number) => {
      deck.bend(notes);
    },
    /** Nothing gets a job by accident once the page is left. */
    close: () => {
      if (midi.learning) deck.learn(null);
    },
    show: (next: Midi) => {
      midi = next;
    },
    look: async () => {
      midi = await deck.midi();
    },
  };
};
