import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { Change } from './types/Change';
import type { Control } from './types/Control';
import type { DeckEvent } from './types/DeckEvent';
import type { Everything } from './types/Everything';
import type { Gear } from './types/Gear';
import type { Handle } from './types/Handle';
import type { KeptLoop } from './types/KeptLoop';
import type { LayerApart } from './types/LayerApart';
import type { Midi } from './types/Midi';
import type { NoteChange } from './types/NoteChange';
import type { Part } from './types/Part';
import type { Point } from './types/Point';
import type { SavedApart } from './types/SavedApart';
import type { Song } from './types/Song';
import type { Span } from './types/Span';
import type { Track } from './types/Track';

/** What the deck tells about, by name. */
export type News = {
  /** Everything that sounds or changes because of a hand. */
  live: DeckEvent;
  /** The piano key that was pressed. What it plays comes as `live`. */
  key: number;
  parts: readonly Part[];
  song: Song;
  control: Control;
  /** A part and the note that the loop plays on it. */
  loop: readonly [part: number, note: number];
  step: number;
  /** The whole song came to this place in its order. */
  place: number;
  /** The whole song is over. */
  end: null;
  /** Which sound file of the layers is made now, and of how many. */
  apart: readonly [at: number, of: number];
  drawing: readonly number[];
  /** The microphone is closed again, and whether that added a layer. */
  microphone: boolean;
  /** How loud a microphone is that is only tried. Nothing when it is gone. */
  loudness: number | null;
  /** How loud everything is, after a knob of a MIDI device moved it. */
  volume: number;
  /** What the knobs and pedals of MIDI devices do, after that changed. */
  midi: Midi;
  /** How hard a pen presses, and whether it is its eraser. Only Linux needs to tell this. */
  pen: readonly [pressure: number, isEraser: boolean] | null;
};
export type Listeners = { readonly [Name in keyof News]: (news: News[Name]) => void };

const NAMES = [
  'live',
  'key',
  'parts',
  'song',
  'control',
  'loop',
  'step',
  'place',
  'end',
  'apart',
  'drawing',
  'microphone',
  'loudness',
  'volume',
  'midi',
  'pen',
] as const;

const listenTo = <Name extends keyof News>(name: Name, listeners: Pick<Listeners, Name>) =>
  listen<News[Name]>(name, ({ payload }) => {
    listeners[name](payload);
  });

const send = (command: string, details?: Record<string, unknown>) => {
  void invoke(command, details);
};

/** The Rust side of the app. */
export const deck = {
  everything: () => invoke<Everything>('everything'),
  keyboards: () => invoke<readonly string[]>('keyboards'),
  play: (event: DeckEvent) => {
    send('play', { event });
  },
  /** Which part the piano keys play from now on, also those of a MIDI keyboard. */
  keysPlay: (part: number) => {
    send('keys_play', { part });
  },
  /** Which part the knobs of a MIDI device change from now on. */
  knobsTurn: (part: number) => {
    send('knobs_turn', { part });
  },
  midi: () => invoke<Midi>('midi'),
  /** Gives this job to whatever is touched next on a MIDI device. Without a job it stops waiting. */
  learn: (job: string | null) => {
    send('learn', { job });
  },
  /** Takes the job of one of them away, or of all. */
  forget: (handle: Handle | null) => {
    send('forget', { handle });
  },
  /** Changes which way round a pedal works. */
  turnRound: (handle: Handle) => {
    send('reverse', { handle });
  },
  click: (on: boolean) => {
    send('click', { on });
  },
  /** How loud everything is, from 0 to 1. The deck keeps it, and it is not in the song. */
  volume: (value: number) => {
    send('volume', { value });
  },
  edit: (change: Change) => invoke<Song>('edit', { change }),
  /** Lets the note that this change is about be heard once. It changes nothing. */
  hear: (how: NoteChange) => {
    send('hear', { how });
  },
  /** Remembers the notes of a span, also for another part or song, and says how many there are. */
  copy: (span: Span) => invoke<number>('copy', { span }),
  /** Puts them into a layer or a beat, from this moment on, in ticks. */
  paste: (track: Track, at: number) => invoke<Song>('paste', { track, at }),
  /** Adds a line for the theremin, as it was drawn. */
  draw: (stroke: readonly Point[]) => invoke<Song>('draw', { stroke }),
  undo: () => invoke<Song>('undo'),
  record: (on: boolean) => invoke<Song>('record', { on }),
  /** While it is on, what is played is heard but not recorded. */
  pause: (on: boolean) => invoke<Song>('pause', { on }),
  microphone: (on: boolean) => invoke<null>('microphone', { on }),
  /** The speakers and microphones there are, and which are used. */
  gear: () => invoke<Gear>('gear'),
  /** Without an id it is the one the computer uses itself. */
  useSpeaker: (id: string | null) => invoke<null>('use_speaker', { id }),
  useMicrophone: (id: string | null) => invoke<null>('use_microphone', { id }),
  /** Opens the microphone to see how loud it is. Nothing is recorded. */
  tryMicrophone: (on: boolean) => invoke<null>('try_microphone', { on }),
  /** Plays the open part round and round, or the whole song once. */
  run: (countIn: boolean, whole: boolean) => invoke<null>('run', { countIn, whole }),
  /** The same from a moment in it, in ticks. The whole song begins in that place of its order. */
  runFrom: (from: number, place: number | null) => invoke<null>('run_from', { from, place }),
  /** The end of a place in the whole song and the begin of the next one, round and round. */
  runAround: (place: number) => invoke<null>('run_around', { place }),
  /** Lets only this be heard of the open part, or everything again. */
  playOnly: (track: Track | null) => {
    send('play_only', { track });
  },
  stop: () => invoke<null>('stop'),
  save: () => invoke<string>('save'),
  /** Every layer of the song or of the open part, and whether it would get a sound file. */
  layersApart: (whole: boolean) => invoke<readonly LayerApart[]>('layers_apart', { whole }),
  /** Makes them all, which can take minutes. */
  saveApart: (whole: boolean) => invoke<SavedApart>('save_apart', { whole }),
  stopApart: () => {
    send('stop_apart');
  },
  /** Keeps a layer of the open part for other songs, or the beat without a number. */
  keepLoop: (layer: number | null) => invoke<KeptLoop>('keep_loop', { layer }),
  /** All kept loops, newest first. */
  keptLoops: () => invoke<readonly KeptLoop[]>('kept_loops'),
  /** Puts one of them in the open part, as one more layer. */
  putLoop: (name: string) => invoke<Song>('put_loop', { name }),
  /** Plays one of them by itself, round and round. Says whether it plays. `stop` ends it. */
  hearLoop: (name: string) => invoke<boolean>('hear_loop', { name }),
  /** Throws one of them away. Songs that have it keep it. */
  throwLoop: (name: string) => invoke<null>('throw_loop', { name }),
  songs: () => invoke<readonly string[]>('songs'),
  open: (name: string) => invoke<Everything>('open', { name }),
  /** Begins another song, and gives the name of the old one if there was anything in it. */
  begin: () => invoke<string | null>('begin'),
  /** Listens until the function it gives back is called. */
  follow: (listeners: Listeners) => {
    const following = NAMES.map((name) => listenTo(name, listeners));
    return () => {
      following.forEach(
        (started) =>
          void started.then((end) => {
            end();
          }),
      );
    };
  },
};

export type Deck = typeof deck;
