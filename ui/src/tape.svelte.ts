import type { Deck } from './deck';
import { orderOf, titleOf } from './arranging';
import { EMPTY, placeText, savedAt } from './song';
import { createInOrder } from './turns';
import type { Arrange } from './types/Arrange';
import type { Change } from './types/Change';
import type { Layer } from './types/Layer';
import type { Led } from './types/Led';
import type { Point } from './types/Point';
import type { Song } from './types/Song';
import type { Track } from './types/Track';

/** The microphone can take a second to open. `unwanted` is when it was stopped before that. */
type Microphone = 'closed' | 'opening' | 'unwanted' | 'open';

/** What Play is for: the open part, the whole song, or the end of a part with the begin of the next one. */
export type Playing = 'part' | 'whole' | 'change';

type Around = {
  /** Puts a message on the screen. */
  readonly say: (message: string) => void;
  /** The place in the order that is chosen. */
  readonly chosen: () => number;
  /** The first recording is over, and made the loop as long as it is. */
  readonly onfirst: () => void;
  /** Another song was begun, with nothing of the old one. */
  readonly begun: () => void;
};

/** A knob that was turned again changes the layer it had. */
const addedText = (before: readonly Layer[], after: readonly Layer[]) => {
  if (after.length === before.length + 1) return 'Undo takes the last layer away';
  return JSON.stringify(after) === JSON.stringify(before)
    ? 'Nothing was played or turned, so nothing was added'
    : 'Undo takes away what you recorded';
};

/** The song: playing, recording and changing it. */
export const createTape = (deck: Deck, { say, chosen, onfirst, begun }: Around) => {
  let song = $state.raw<Song>(EMPTY);
  const inOrder = createInOrder();
  /** Shows the song that this gives, unless something that was asked later is shown already. */
  const take = (ask: () => Promise<Song>) =>
    inOrder(ask, (next) => {
      song = next;
    });
  /** What was begun with Play or a recording. */
  let running = $state<Playing | null>(null);
  const playing = $derived(running !== null);
  let clicking = $state(true);
  let step = $state<number | null>(null);
  let wanted = $state<Playing>('part');
  /** One loop has no other parts. */
  const plays = $derived<Playing>(song.order.length > 0 ? wanted : 'part');
  const isWhole = $derived(plays === 'whole');
  /** Where the whole song is in its order. */
  let place = $state<number | null>(null);
  /** The place that begins at the next bar. */
  let waiting = $state<number | null>(null);
  /** The part that plays now. */
  const sectionNow = $derived(place === null ? song.open : (orderOf(song)[place]?.section ?? 0));
  /** The layers there were when the recording began. */
  let layersBefore = $state.raw<readonly Layer[] | null>(null);
  let paused = $state(false);
  let microphone = $state<Microphone>('closed');
  let saved = $state.raw<readonly string[]>([]);

  const look = async () => {
    saved = await deck.songs();
  };

  /** Gives the reason when it could not. */
  const tryEdit = async (change: Change) => {
    try {
      await take(() => deck.edit(change));
      return undefined;
    } catch (problem) {
      return String(problem);
    }
  };
  /** Says whether it could. */
  const edit = async (change: Change) => {
    const problem = await tryEdit(change);
    if (problem !== undefined) say(`Not done: ${problem}`);
    return problem === undefined;
  };

  /** Plays from the beginning. What is recorded always goes into the part that is open. */
  const run = async (countIn: boolean, what: Playing) => {
    wanted = what;
    place = null;
    step = null;
    running = what;
    if (what === 'change') await deck.runAround(chosen());
    else await deck.run(countIn, what === 'whole');
  };
  /** Plays from a moment of the open part, in ticks. The whole song goes on from there in this place. */
  const runFrom = async (from: number, at: number) => {
    place = null;
    step = null;
    running = isWhole ? 'whole' : 'part';
    wanted = running;
    await deck.runFrom(from, isWhole ? at : null);
  };
  const runOpenPart = async () => {
    if (running !== 'part') await run(true, 'part');
    wanted = 'part';
  };

  const isRecording = () => layersBefore !== null;
  const finishRecording = async (before: readonly Layer[]) => {
    const isFirst = song.grows;
    layersBefore = null;
    paused = false;
    await take(() => deck.record(false));
    if (isFirst && song.layers.length > before.length) onfirst();
    say(addedText(before, song.layers));
  };
  const startRecording = async () => {
    layersBefore = song.layers;
    try {
      await take(() => deck.record(true));
    } catch (problem) {
      layersBefore = null;
      say(`Not recording: ${String(problem)}`);
      return;
    }
    // The first loop begins where it is counted in, also when only the click was going.
    if (song.grows) await run(true, 'part');
    else await runOpenPart();
    // Without any sound it is over already.
    if (isRecording())
      say(
        song.grows
          ? 'Press Record again and it goes round'
          : 'What you play or turn goes round in the loop',
      );
  };

  /** Whether it is open, and still wanted. */
  const openMicrophone = async () => {
    try {
      await deck.microphone(true);
    } catch (problem) {
      microphone = 'closed';
      say(`No microphone: ${String(problem)}`);
      return false;
    }
    if (microphone === 'opening') return true;
    await deck.microphone(false);
    return false;
  };
  const startListening = async () => {
    microphone = 'opening';
    if (layersBefore !== null) await finishRecording(layersBefore);
    say('Opening the microphone');
    if (!(await openMicrophone())) return;
    microphone = 'open';
    await runOpenPart();
    say('It records one round of the loop. Use headphones');
  };
  const stopListening = async () => {
    if (microphone === 'open') await deck.microphone(false);
    if (microphone !== 'opening') return;
    microphone = 'unwanted';
    say('The microphone stays off');
  };
  const wantMicrophone = () => {
    microphone = 'opening';
    say('Opening the microphone');
  };
  const pressMicrophone: Readonly<Record<Microphone, () => unknown>> = {
    closed: startListening,
    opening: stopListening,
    unwanted: wantMicrophone,
    open: stopListening,
  };
  const isListening = () => microphone === 'opening' || microphone === 'open';
  const isBusy = () => {
    const isIt = isRecording() || isListening();
    if (isIt) say('Finish the recording first');
    return isIt;
  };

  const toggleRecord = () => {
    if (layersBefore !== null) return finishRecording(layersBefore);
    if (!isListening()) return startRecording();
    say('The microphone is recording. Finish that first');
    return undefined;
  };

  const togglePause = async () => {
    if (layersBefore === null) {
      say('Pause is for while you record');
      return;
    }
    paused = !paused;
    say(paused ? 'Try anything. Nothing is recorded' : 'It records again');
    await take(() => deck.pause(paused));
  };

  const hasStopped = () => {
    running = null;
    step = null;
    place = null;
    waiting = null;
  };
  const finish = async () => {
    await stopListening();
    if (layersBefore !== null) await finishRecording(layersBefore);
  };
  const stop = async () => {
    await finish();
    await deck.stop();
    hasStopped();
  };
  const start = () => run(false, plays);
  /** The song only stops for another one when that can come. */
  const canLeave = async (failed: string) => {
    try {
      await deck.checkLeaving();
      return true;
    } catch (problem) {
      say(`${failed}: ${String(problem)}`);
      return false;
    }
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
    /** Whether the recording waits, so that anything can be tried. */
    get paused() {
      return paused;
    },
    get listening() {
      return isListening();
    },
    /** The step that plays of the open part. Nothing while the whole song is at another one. */
    get step() {
      return sectionNow === song.open ? step : null;
    },
    /** Where the song is, in words. */
    get where() {
      const bars = song.sections[sectionNow]?.bars ?? song.bars;
      const text = placeText(step, bars);
      return place === null ? text : `${titleOf(song, sectionNow)}  ${text}`;
    },
    get isWhole() {
      return isWhole;
    },
    get plays() {
      return plays;
    },
    /** Where the whole song is in its order. */
    get place() {
      return place;
    },
    get saved() {
      return saved;
    },
    /** The place that begins at the next bar. */
    get waiting() {
      return waiting;
    },
    /** What waits, in words. */
    get waitingText() {
      if (waiting === null) return undefined;
      const title = titleOf(song, orderOf(song)[waiting]?.section ?? 0);
      return `${title} begins at the next bar. Next part again takes it back`;
    },
    /** Lets a place begin at the next bar, or takes that back. */
    next: async (to: number | null) => {
      try {
        await deck.next(to);
      } catch (problem) {
        say(`Not now: ${String(problem)}`);
      }
    },
    wait: (to: number | null) => {
      waiting = playing ? to : null;
    },
    isBusy,
    edit,
    tryEdit,
    /** Changes the parts or their order, and says whether it could. */
    arrange: async (how: Arrange) => {
      if (isBusy()) return false;
      if (!(await edit({ kind: 'arrange', how }))) return false;
      // One loop that is left has no change to hear.
      if (running === 'change' && plays === 'part') await start();
      return true;
    },
    /** Chooses what Play is for. When it plays already, it begins again with that. */
    play: async (what: Playing) => {
      if (isBusy()) return;
      wanted = what;
      if (playing && running !== what) await start();
    },
    /** Another place was chosen, so its change is the one to hear. */
    follow: async () => {
      if (running === 'change') await start();
    },
    runFrom,
    playOnly: deck.playOnly,
    copy: deck.copy,
    paste: async (track: Track, at: number) => {
      await take(() => deck.paste(track, at));
    },
    draw: async (stroke: readonly Point[]) => {
      await take(() => deck.draw(stroke));
      say('Undo takes the last line away');
    },
    erase: async (from: number, to: number) => {
      if (await edit({ kind: 'erase', from, to })) say('Undo brings it back');
    },
    clearLines: async () => {
      if (await edit({ kind: 'clearLines' })) say('No lines. Undo brings them back');
    },
    stop,
    /** Another device plays the song or stops it. The deck did that already. */
    led: async (how: Led) => {
      hasStopped();
      if (how === 'stop') await finish();
      else running = how;
    },
    togglePlay: () => (playing ? stop() : start()),
    toggleRecord,
    togglePause,
    toggleMicrophone: () => pressMicrophone[microphone](),
    /** The microphone closed by itself, or because it was asked to. */
    heard: (isAdded: boolean) => {
      const wasWanted = microphone !== 'unwanted';
      microphone = 'closed';
      if (wasWanted)
        say(isAdded ? 'Undo takes the last layer away' : 'The microphone heard nothing');
    },
    toggleClick: () => {
      clicking = !clicking;
      deck.click(clicking);
      say(clicking ? 'The click is on' : 'The click is off');
    },
    undo: async () => {
      if (isListening()) {
        say('Finish the recording first');
        return;
      }
      await take(async () => (await deck.undo()).song);
      say(layersBefore === null ? 'Undone' : 'Undone. Again takes the one before');
    },
    /** Begins another song. The old one is kept in the list. */
    begin: async () => {
      if (!(await canLeave('No new song'))) return;
      await stop();
      wanted = 'part';
      const message = await deck.begin().then(
        (old) => {
          if (microphone === 'open') microphone = 'closed';
          begun();
          return old ? 'A new song. The other one is in Songs' : 'A new song';
        },
        (problem: unknown) => `No new song: ${String(problem)}`,
      );
      await take(async () => (await deck.everything()).song);
      await look();
      say(message);
    },
    save: async () => {
      say('Saving');
      const message = await deck.save().then(
        ({ missing }) => `Saved. ${missing ?? 'It is in Songs'}`,
        (problem: unknown) => `Not saved: ${String(problem)}`,
      );
      await look();
      say(message);
    },
    exportSound: async () => {
      say('Making the sound file');
      const message = await deck.exportSound().then(
        (name) => `Exported to Music: ${name}.wav`,
        (problem: unknown) => `No sound file: ${String(problem)}`,
      );
      await look();
      say(message);
    },
    look,
    /** Gives everything about the song that was opened, or nothing if it could not be. */
    open: async (name: string) => {
      if (!(await canLeave('Not opened'))) return null;
      await stop();
      return deck.open(name).then(
        (all) => {
          if (microphone === 'open') microphone = 'closed';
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
    /** What was begun is this song. */
    settle: () => {
      if (running === 'whole' && song.order.length === 0) running = 'part';
    },
    moveTo: (next: number) => {
      if (playing) step = next;
    },
    /** Another song goes on by itself. It may be one part that goes round, but nobody knows that yet. */
    goOn: () => {
      hasStopped();
      running = 'whole';
      wanted = 'whole';
    },
    reach: (next: number) => {
      if (running !== 'part') place = next;
    },
    /** The whole song is over. It can come late, when only a part goes round already. */
    end: () => {
      if (running === 'whole') hasStopped();
    },
  };
};

export type Tape = ReturnType<typeof createTape>;
