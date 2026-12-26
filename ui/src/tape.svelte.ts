import type { Deck } from './deck';
import { EMPTY, savedAt } from './song';
import type { Change } from './types/Change';
import type { Song } from './types/Song';

/** The song: playing, recording and changing it. `say` puts a message on the screen. */
export const createTape = (deck: Deck, say: (message: string) => void) => {
  let song = $state.raw<Song>(EMPTY);
  let playing = $state(false);
  let clicking = $state(true);
  let step = $state<number | null>(null);
  /** How many layers there were when the recording began. */
  let layersBefore = $state<number | null>(null);
  let listening = $state(false);
  let saved = $state.raw<readonly string[]>([]);

  const edit = async (change: Change) => {
    song = await deck.edit(change);
  };

  const finishRecording = async (before: number) => {
    layersBefore = null;
    song = await deck.record(false);
    say(
      song.layers.length > before
        ? 'Undo takes the last layer away'
        : 'No notes, so nothing was added',
    );
  };
  const startRecording = async () => {
    layersBefore = song.layers.length;
    await deck.record(true);
    if (!playing) await deck.run(true);
    playing = true;
    say('What you play goes round in the loop');
  };

  const startListening = async () => {
    if (layersBefore !== null) await finishRecording(layersBefore);
    listening = true;
    say('Opening the microphone');
    try {
      await deck.microphone(true);
    } catch (problem) {
      listening = false;
      say(`No microphone: ${String(problem)}`);
      return;
    }
    if (!playing) await deck.run(true);
    playing = true;
    say('It records one round of the loop. Use headphones');
  };

  const stop = async () => {
    if (listening) await deck.microphone(false);
    if (layersBefore !== null) await finishRecording(layersBefore);
    await deck.stop();
    playing = false;
    step = null;
  };
  const start = async () => {
    playing = true;
    await deck.run(false);
  };

  return {
    get song() {
      return song;
    },
    get playing() {
      return playing;
    },
    get clicking() {
      return clicking;
    },
    get recording() {
      return layersBefore !== null;
    },
    get listening() {
      return listening;
    },
    get step() {
      return step;
    },
    get saved() {
      return saved;
    },
    edit,
    stop,
    togglePlay: () => (playing ? stop() : start()),
    toggleRecord: () => (layersBefore === null ? startRecording() : finishRecording(layersBefore)),
    toggleMicrophone: () => (listening ? deck.microphone(false) : startListening()),
    /** The microphone closed by itself, or because it was asked to. */
    heard: (isAdded: boolean) => {
      listening = false;
      say(isAdded ? 'Undo takes the last layer away' : 'The microphone heard nothing');
    },
    toggleClick: () => {
      clicking = !clicking;
      deck.click(clicking);
      say(clicking ? 'The click is on' : 'The click is off');
    },
    undo: async () => {
      song = await deck.undo();
      say('Undone');
    },
    clear: async () => {
      await edit({ kind: 'clear' });
      say('Empty. Undo brings the song back');
    },
    save: async () => {
      const message = await deck.save().then(
        (name) => `Saved in Music, Synth Deck: ${name}.wav`,
        (problem: unknown) => `Not saved: ${String(problem)}`,
      );
      say(message);
    },
    look: async () => {
      saved = await deck.songs();
    },
    /** Gives everything about the song that was opened, or nothing if it could not be. */
    open: async (name: string) => {
      await stop();
      return deck.open(name).then(
        (all) => {
          say(`Opened the song of ${savedAt(name)}`);
          return all;
        },
        (problem: unknown) => {
          say(`Not opened: ${String(problem)}`);
          return null;
        },
      );
    },
    show: (next: Song) => {
      song = next;
    },
    moveTo: (next: number) => {
      if (playing) step = next;
    },
  };
};

export type Tape = ReturnType<typeof createTape>;
