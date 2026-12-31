import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { BeatWay } from './types/BeatWay';
import type { Begin } from './types/Begin';
import type { Change } from './types/Change';
import type { ClickFile } from './types/ClickFile';
import type { ClickNote } from './types/ClickNote';
import type { Control } from './types/Control';
import type { DeckEvent } from './types/DeckEvent';
import type { Dressed } from './types/Dressed';
import type { Everything } from './types/Everything';
import type { Folder } from './types/Folder';
import type { Gear } from './types/Gear';
import type { Grid } from './types/Grid';
import type { Handle } from './types/Handle';
import type { KeptLoop } from './types/KeptLoop';
import type { KeptSound } from './types/KeptSound';
import type { LayerApart } from './types/LayerApart';
import type { Led } from './types/Led';
import type { Midi } from './types/Midi';
import type { NoteChange } from './types/NoteChange';
import type { OwnSample } from './types/OwnSample';
import type { Part } from './types/Part';
import type { Point } from './types/Point';
import type { Pull } from './types/Pull';
import type { Recorded } from './types/Recorded';
import type { ExportedApart } from './types/ExportedApart';
import type { SavedNow } from './types/SavedNow';
import type { SharedBeat } from './types/SharedBeat';
import type { SoFar } from './types/SoFar';
import type { Show } from './types/Show';
import type { Solo } from './types/Solo';
import type { Song } from './types/Song';
import type { Span } from './types/Span';
import type { Track } from './types/Track';
import type { Tapped } from './types/Tapped';
import type { Tried } from './types/Tried';

/** What the deck tells about, by name. */
export type News = {
  /** Everything that sounds or changes because of a hand. */
  live: DeckEvent;
  /** The piano key that was pressed. What it plays comes as `live`. */
  key: number;
  parts: readonly Part[];
  song: Song;
  /** With when it was touched, because the window can hang and hear of it much later. */
  control: Control & { readonly at?: number };
  /** A part and the note that the loop plays on it. */
  loop: readonly [part: number, note: number];
  step: number;
  /** The whole song came to this place in its order. */
  place: number;
  /** This place of the song begins at the next bar. Nothing when none waits. */
  waiting: number | null;
  /** The place that waited has begun. Its part is the open one now. */
  arrived: number;
  /** The whole song is over. */
  end: null;
  /** The songs of the show, and how far it is. */
  show: Show;
  /** The next song of the show has begun. This is its name. */
  changed: string;
  /** A song of the show that can't be opened, and why. */
  skipped: readonly [name: string, why: string];
  tapped: Tapped;
  /** Which sound file of the layers is made now, and of how many. */
  apart: readonly [at: number, of: number];
  drawing: readonly number[];
  /** The microphone is closed again, and whether that added a layer. */
  microphone: boolean;
  /** How loud a microphone is that is only tried. Nothing when it is gone. */
  loudness: number | null;
  /** How long and how loud a recording for a pad is, and why it ended when it did so by itself. */
  sampling: SoFar;
  /** How loud everything is, after a knob of a MIDI device moved it. */
  volume: number;
  /** What the knobs and pedals of MIDI devices do, after that changed. */
  midi: Midi;
  /** How the beat is shared with another MIDI device, after that changed. */
  beat: SharedBeat;
  /** What another MIDI device did: it began the open part or the whole song, or it stopped. */
  led: Led;
  /** Why the song or the settings can't be kept now. Nothing once they are. */
  trouble: string | null;
  /** Why there is no sound any more. The song has stopped. Nothing when the sound is back. */
  lost: string | null;
  /** What was begun does not play. Without any sound this says why. */
  stopped: string | null;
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
  'waiting',
  'arrived',
  'end',
  'show',
  'changed',
  'skipped',
  'tapped',
  'apart',
  'drawing',
  'microphone',
  'loudness',
  'sampling',
  'volume',
  'midi',
  'beat',
  'led',
  'trouble',
  'lost',
  'stopped',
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
  /** The same for a note that never repeats, however long it is held. */
  playOnce: (event: DeckEvent) => {
    send('play_once', { event });
  },
  /** How often a key or pad that is held plays again by itself. With nothing it does not. */
  repeat: (grid: Grid | null) => {
    send('repeat', { grid });
  },
  /** Whether a robot voice says the next word of its list with every key. */
  nextWords: (on: boolean) => {
    send('next_words', { on });
  },
  /** Pulls every note that is recorded from now on into time, or none. */
  pullRecorded: (pull: Pull | null) => {
    send('pull_recorded', { pull });
  },
  /** Which part the piano keys play from now on, also those of a MIDI keyboard. */
  keysPlay: (part: number) => {
    send('keys_play', { part });
  },
  /** Which part the knobs of a MIDI device change from now on. */
  knobsTurn: (part: number, layer: number | null) => {
    send('knobs_turn', { part, layer });
  },
  midi: () => invoke<Midi>('midi'),
  /** Gives this job to whatever is touched next on a MIDI device. Without a job it stops waiting. */
  learn: (job: string | null) => {
    send('learn', { job });
  },
  /** Takes the job of one of them away, or of all. */
  forget: (handle: Handle | null) => invoke<null>('forget', { handle }),
  /** Changes which way round a pedal works. */
  turnRound: (handle: Handle) => {
    send('reverse', { handle });
  },
  /** How many half steps a keyboard bends the pitch. The deck keeps it, and it is not in the song. */
  bend: (notes: number) => {
    send('bend', { notes });
  },
  sharedBeat: () => invoke<SharedBeat>('shared_beat'),
  /** Leads other MIDI devices from now on, follows one, or does neither. */
  shareBeat: (way: BeatWay) => invoke<null>('share_beat', { way }),
  /** Which MIDI device gets the beat. */
  useOutput: (name: string | null) => invoke<null>('use_output', { name }),
  /** Whether Play is for the whole song, because another device can press it too. */
  playsWhole: (on: boolean) => {
    send('plays_whole', { on });
  },
  click: (on: boolean) => {
    send('click', { on });
  },
  /** How loud everything is, from 0 to 1. The deck keeps it, and it is not in the song. */
  volume: (value: number) => {
    send('volume', { value });
  },
  edit: (change: Change) => invoke<Song>('edit', { change }),
  /** Lets only this be heard of the song, or everything again. It is never saved. */
  solo: (solo: Solo | null) => {
    send('solo', { solo });
  },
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
  /** The sounds can go back too. The deck says so by itself. */
  undo: () => invoke<Dressed>('undo'),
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
  /** Lets a place of the song begin at the next bar, or nothing. */
  next: (place: number | null) => invoke<null>('next', { place }),
  show: () => invoke<Show>('show'),
  /** Changes which songs are in the show, and whether each begins by itself. */
  arrangeShow: (songs: readonly string[], byItself: boolean) =>
    invoke<Show>('arrange_show', { songs, byItself }),
  /** Opens this song of the list. From now on nothing that is changed is saved. */
  beginShow: (at: number) => invoke<Everything>('begin_show', { at }),
  /** Lets this song of the list come next. */
  showNext: (at: number) => invoke<null>('show_next', { at }),
  /** Lets the next song begin at the next bar, or takes that back. */
  nextSong: (on: boolean) => invoke<null>('next_song', { on }),
  /** How many songs are not as they were saved. */
  changedInShow: () => invoke<number>('changed_in_show'),
  /** Ends the show. What was changed is put in the list of songs when somebody wants that. */
  endShow: (keeps: boolean) => invoke<Dressed>('end_show', { keeps }),
  /** One tap of the speed, with its second. */
  tap: (at: number) => {
    send('tap', { at });
  },
  /** Goes a little faster or slower, from 1 to -1, until this comes again with 0. */
  pushSpeed: (how: number) => {
    send('push', { how });
  },
  /** Ends all that sounds. The song goes on. */
  panic: () => {
    send('panic');
  },
  /** What the buttons of the deck do, so that some of them also work while the window hangs. */
  buttonsDo: (jobs: readonly (readonly [button: string, command: string])[]) => {
    send('buttons_do', { jobs });
  },
  /** Fails with the reason when another song can't come now. */
  checkLeaving: () => invoke<null>('check_leaving'),
  /** From now on nothing that is changed is saved. */
  playLive: () => invoke<null>('play_live'),
  /** Saves again from now on: what was changed meanwhile, or the song as it was before. */
  endLive: (keeps: boolean) => invoke<Dressed>('end_live', { keeps }),
  /** While it is locked, nothing can be taken away or replaced. */
  lock: (on: boolean) => invoke<null>('lock', { on }),
  save: () => invoke<SavedNow>('save'),
  /** Keeps the song too, and gives its name. */
  exportSound: () => invoke<string>('export_sound'),
  /** Every layer of the song or of the open part, and whether it would get a sound file. */
  layersApart: (whole: boolean) => invoke<readonly LayerApart[]>('layers_apart', { whole }),
  /** Makes them all, which can take minutes. */
  exportApart: (whole: boolean) => invoke<ExportedApart>('export_apart', { whole }),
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
  /** Where somebody can begin to look for a sound file. */
  begins: () => invoke<readonly Begin[]>('begins'),
  folder: (path: string) => invoke<Folder>('folder', { path }),
  /** Plays a file. Nothing of it is kept. */
  tryFile: (path: string) => invoke<Tried>('try_file', { path }),
  /** Opens the microphone, and records for the keys or this pad until `finishSample`. */
  recordSample: (part: number) => invoke<null>('record_sample', { part }),
  /** Keeps what was recorded and plays it from now on. Nothing when nothing was heard. */
  finishSample: () => invoke<Recorded | null>('finish_sample'),
  /** Keeps a copy of a file as a sample, and gives it to a part. */
  useFile: (path: string, name: string, part: number) =>
    invoke<Dressed>('use_file', { path, name, part }),
  /** The samples in the list. */
  own: () => invoke<readonly OwnSample[]>('own'),
  useSample: (id: number, part: number) => invoke<Dressed>('use_sample', { id, part }),
  nameSample: (id: number, name: string) => invoke<Dressed>('name_sample', { id, name }),
  /** Takes it off the list. Its file and the songs with it stay. */
  hideSample: (id: number) => invoke<null>('hide_sample', { id }),
  /** The next time somebody picks this sample, it begins as this part plays it now. */
  keepSettings: (part: number) => invoke<null>('keep_settings', { part }),
  /** The lowest and the highest of a sample, for every line of a picture. */
  outline: (id: number, from: number, to: number, parts: number) =>
    invoke<readonly (readonly [number, number])[]>('outline', { id, from, to, parts }),
  /** Where the pieces of a sample begin, when it is cut at its hits. More sensitivity finds softer ones. */
  hits: (id: number, from: number, to: number, sensitivity: number) =>
    invoke<readonly number[]>('chop', { id, from, to, sensitivity }),
  /** Gives parts other sounds, all in one step for undo. */
  dress: (parts: readonly (readonly [number, Part])[]) => invoke<Dressed>('dress', { parts }),
  /** Lets a part be heard once as it would be. */
  hearAs: (part: number, voice: Part) => {
    send('hear_as', { part, voice });
  },
  kits: () => invoke<readonly string[]>('kits'),
  /** Keeps what the pads play. It only replaces another kit when that is asked for. */
  keepKit: (name: string, replaces: boolean) => invoke<string>('keep_kit', { name, replaces }),
  /** Also says which samples are missing. */
  openKit: (name: string) => invoke<readonly [Dressed, string | null]>('open_kit', { name }),
  hideKit: (name: string) => invoke<null>('hide_kit', { name }),
  /** Keeps what a part plays now, for every song. A name that another one has gets a number. */
  keepSound: (part: number, name: string) => invoke<KeptSound>('keep_sound', { part, name }),
  /** The numbers of the synths in everything that is kept, or a reason why nobody knows. */
  synthsUsed: () => invoke<readonly number[]>('synths_used'),
  keptSounds: () => invoke<readonly KeptSound[]>('kept_sounds'),
  useSound: (id: number, part: number) => invoke<Dressed>('use_sound', { id, part }),
  nameSound: (id: number, name: string) => invoke<KeptSound>('name_sound', { id, name }),
  /** Throws one of them away. Songs that have it keep it. */
  throwSound: (id: number) => invoke<null>('throw_sound', { id }),
  /** Writes down what somebody used. Says whether there was room for it. */
  noteClicks: (notes: readonly ClickNote[]) => invoke<boolean>('note_clicks', { notes }),
  clickNotes: () => invoke<ClickFile>('click_notes'),
  throwClickNotes: () => invoke<null>('throw_click_notes'),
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
