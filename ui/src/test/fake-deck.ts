import { vi } from 'vitest';
import { orderOf } from '../arranging';
import { createFakeSampler } from './fake-sampler';
import { createFakeShow } from './fake-show';
import type { Deck, Listeners, News } from '../deck';
import { NO_MIX } from '../mixing';
import { STILL } from '../movement';
import { PIANO } from '../parts';
import { PLAIN } from '../shape';
import { straightMove } from '../slope';
import { isSameDial } from '../sweep';
import { layerName } from '../layers';
import { AS_MADE, EMPTY, STEP_TICKS, STEPS, TICKS_IN_BAR } from '../song';
import type { Arrange } from '../types/Arrange';
import type { Change } from '../types/Change';
import type { DeckEvent } from '../types/DeckEvent';
import type { Everything } from '../types/Everything';
import type { Gear } from '../types/Gear';
import type { Handle } from '../types/Handle';
import type { BeatState } from '../types/BeatState';
import type { BeatWay } from '../types/BeatWay';
import type { Midi } from '../types/Midi';
import type { SharedBeat } from '../types/SharedBeat';
import type { KeptLoop } from '../types/KeptLoop';
import type { Layer } from '../types/Layer';
import type { Note } from '../types/Note';
import type { NoteChange } from '../types/NoteChange';
import type { Part } from '../types/Part';
import type { Place } from '../types/Place';
import type { Song } from '../types/Song';
import type { Stage } from '../types/Stage';
import type { Span } from '../types/Span';
import type { SpanChange } from '../types/SpanChange';
import type { Track } from '../types/Track';

const SOUNDS = ['Classic synth', 'Organ', 'Rain', 'Kick'].map((name) => ({
  name,
  about: `About ${name}`,
  dials: [
    {
      name: 'Says',
      ends: ['', ''] as [string, string],
      choices: [
        { name: 'Vowels', from: 0, words: [] },
        { name: 'Numbers', from: 0.6, words: ['zero', 'one'] },
      ],
    },
    { name: 'Brightness', ends: ['Dark', 'Bright'] as [string, string], choices: [] },
    { name: 'Vowel', ends: ['First', 'Last'] as [string, string], choices: [] },
  ],
}));
const LOCKED = 'it is locked. Turn the lock off in Settings, Playing live';
const CHANGED =
  'you changed the song while you played live. Turn that off first in Settings, Playing live';
/** What takes something away that somebody made. */
const takesAway = (change: Change) => {
  if (change.kind === 'note') return change.how.kind === 'remove';
  if (change.kind === 'notes') return change.how.kind === 'takeAway';
  if (change.kind === 'arrange') return ['remove', 'asElsewhere'].includes(change.how.kind);
  return ['erase', 'clearLines', 'removeLayer', 'clear'].includes(change.kind);
};
const GROUPS = [
  {
    name: 'Keys',
    presets: [
      { name: 'Grand piano', sound: 1, knobs: [0.3, 0.5, 0.5, 0.5], shape: PLAIN },
      { name: 'Church organ', sound: 1, knobs: [0.9, 0.5, 0.5, 0.5], shape: PLAIN },
    ],
  },
  {
    name: 'Drums',
    presets: [{ name: 'Big kick', sound: 3, knobs: [0.9, 0.5, 0.5, 0.5], shape: PLAIN }],
  },
];
const PARTS: readonly Part[] = Array.from({ length: 17 }, (_, part) => ({
  sound: part === 0 ? 0 : 3,
  knobs: [0.5, 0.5, 0.5, 0.5],
  note: 32 + part,
  volume: 0.5,
  shape: PLAIN,
  movement: STILL,
}));
const emptySteps = () => PARTS.map(() => Array<number | null>(STEPS).fill(null));

const within = (value: number, least: number, most: number) =>
  Math.min(most, Math.max(least, value));

/** A step that is not there stays that way. */
const withStep = (song: Song, part: number, step: number, note: number | null): Song => ({
  ...song,
  steps: song.steps.map((steps, at) =>
    at === part && step < STEPS ? steps.with(step, note) : steps,
  ),
});
const isFree = (song: Song, part: number, step: number) => song.steps[part]?.[step] === null;

/** The same for one note. */
const withNote = (song: Song, how: NoteChange): Song => {
  if (how.kind === 'step') return withStep(song, how.part, how.step, how.note);
  if (how.kind === 'moveStep') {
    const note = song.steps[how.part]?.[how.from] ?? null;
    return isFree(song, how.part, how.to)
      ? withStep(withStep(song, how.part, how.from, null), how.part, how.to, note)
      : song;
  }
  const layers = song.layers.map((layer, at) => {
    if (at !== how.layer) return layer;
    if (how.kind === 'remove')
      return { ...layer, notes: layer.notes.filter((_, index) => index !== how.index) };
    if (how.kind === 'add' || how.kind === 'write') {
      const { at, length, note } = how;
      const loudness = how.kind === 'write' ? how.loudness : 0.8;
      const added = { at, length, note, loudness, sound: 'Organ' };
      const sounds = [...new Set([...layer.sounds, added.sound])];
      return { ...layer, sounds, notes: [...layer.notes, added] };
    }
    const { kind: _kind, layer: _layer, index: changed, ...rest } = how;
    return {
      ...layer,
      notes: layer.notes.map((note, index) => (index === changed ? { ...note, ...rest } : note)),
    };
  });
  return { ...song, layers };
};

/** The notes of a layer or a beat. */
const notesOf = (song: Song, track: Track): readonly Note[] =>
  track.kind === 'layer'
    ? (song.layers[track.layer]?.notes ?? [])
    : (song.steps[track.part] ?? []).flatMap((note, step) =>
        note === null
          ? []
          : [{ at: step * STEP_TICKS, length: 216, note, loudness: 0.8, sound: 'Kick' }],
      );
/** The song with other notes in it. Of the notes for one step of a beat, the first one counts. */
const withNotes = (song: Song, track: Track, notes: readonly Note[]): Song =>
  track.kind === 'layer'
    ? {
        ...song,
        layers: song.layers.map((layer, at) =>
          at === track.layer
            ? { ...layer, notes: [...notes], sounds: [...new Set(notes.map(({ sound }) => sound))] }
            : layer,
        ),
      }
    : {
        ...song,
        steps: song.steps.map((steps, part) =>
          part === track.part
            ? steps.map((_, step) => notes.find(({ at }) => at === step * STEP_TICKS)?.note ?? null)
            : steps,
        ),
      };
const isIn = ({ from, to }: Span, { at }: Note) => at >= from && at < to;
/** With more notes, as far as they are in the loop and not there yet. */
const withMore = (song: Song, track: Track, more: readonly Note[]) => {
  const now = notesOf(song, track);
  const isNew = (note: Note) =>
    note.at < song.bars * TICKS_IN_BAR &&
    !now.some((old) => old.at === note.at && old.note === note.note);
  return withNotes(song, track, [...now, ...more.filter(isNew)]);
};
/** The same for many notes at once. */
const withSpan = (song: Song, how: SpanChange): Song => {
  const { track, from, to } = how.span;
  const turned = (note: Note) => {
    if (how.kind === 'higher') return [{ ...note, note: note.note + how.by }];
    return how.kind === 'louder' ? [{ ...note, loudness: note.loudness + how.by }] : [];
  };
  if (how.kind === 'fill') {
    const { every, length, note } = how;
    const count = Math.ceil((to - from) / every);
    return withMore(
      song,
      track,
      Array.from({ length: count }, (_, nth) => ({
        at: from + nth * every,
        length,
        note,
        loudness: 0.8,
        sound: 'Organ',
      })),
    );
  }
  return withNotes(
    song,
    track,
    notesOf(song, track).flatMap((note) => (isIn(how.span, note) ? turned(note) : [note])),
  );
};

/** A part that is played nowhere any more goes away. One part that is played once has no order. */
const without = (song: Song, order: readonly Place[], place: number): Song => {
  const gone = order[place]?.section ?? 0;
  const rest = order.toSpliced(place, 1);
  if (rest.some(({ section }) => section === gone)) return { ...song, order: rest };
  const moved = (section: number) => section - Number(section > gone);
  const sections = song.sections.toSpliced(gone, 1);
  const next = rest.map((at) => ({ ...at, section: moved(at.section) }));
  const isOne = next.length === 1 && next[0]?.times === 1;
  const open = Math.min(moved(song.open), sections.length - 1);
  return { ...song, sections, open, order: isOne ? [] : next };
};

const onlyHere = (song: Song, order: readonly Place[], at: number): Song => {
  const place = order[at];
  const usual = song.sections[place?.section ?? -1];
  if (!place || !usual) return song;
  const open = song.sections.length;
  return {
    ...song,
    sections: [
      ...song.sections,
      { ...usual, title: `${usual.title}, only here`, of: place.section },
    ],
    order: [...order].with(at, { ...place, section: open }),
    open,
  };
};
/** Only for a part that is the last one. */
const asElsewhere = (song: Song, order: readonly Place[]): Song => {
  const usual = song.sections[song.open]?.of ?? song.open;
  const back = (place: Place) =>
    place.section === song.open ? { ...place, section: usual } : place;
  return {
    ...song,
    sections: song.sections.toSpliced(song.open, 1),
    order: order.map(back),
    open: usual,
  };
};

type ForWhere = Extract<Arrange, { kind: 'here' | 'everywhere' | 'asElsewhere' }>;
type ForPlace = Extract<Arrange, { kind: 'times' | 'ending' }>;
const isForPlace = (how: Arrange): how is ForPlace => ['times', 'ending'].includes(how.kind);
const isWhere = (how: Arrange): how is ForWhere =>
  ['here', 'everywhere', 'asElsewhere'].includes(how.kind);
const forWhere = (song: Song, order: readonly Place[], how: ForWhere): Song => {
  switch (how.kind) {
    case 'here':
      return onlyHere(song, order, how.place);
    case 'everywhere':
      return { ...song, open: song.sections[song.open]?.of ?? song.open };
    case 'asElsewhere':
      return asElsewhere(song, order);
  }
};

const withPlace = (song: Song, order: readonly Place[], how: ForPlace): Song => {
  const now = how.kind === 'times' ? { times: how.times } : { ending: how.ending };
  const places = order.map((place, at) => (at === how.place ? { ...place, ...now } : place));
  const isLoop = places.length === 1 && places[0]?.times === 1 && !places[0].ending;
  return { ...song, order: isLoop ? [] : places };
};

/** Every part has the same beat here. */
const arranged = (song: Song, how: Arrange): Song => {
  const order = orderOf(song);
  if (isWhere(how)) return forWhere(song, order, how);
  if (isForPlace(how)) return withPlace(song, order, how);
  const id = Math.max(...order.map((place) => place.id)) + 1;
  switch (how.kind) {
    case 'open':
      return { ...song, open: how.section };
    case 'copy': {
      const at = song.sections.length;
      const copy = { name: null, title: `Part ${String(at + 1)}`, of: null, bars: song.bars };
      return {
        ...song,
        sections: [...song.sections, copy],
        open: at,
        order: [...order, { id, section: at, times: 1 }],
      };
    }
    case 'name': {
      const title = how.name ?? `Part ${String(song.open + 1)}`;
      const named = { name: how.name, title, of: null, bars: song.bars };
      return { ...song, sections: song.sections.with(song.open, named) };
    }
    case 'again':
      return { ...song, order: [...order, { id, section: how.section, times: 1 }] };
    case 'move': {
      const place = order.slice(how.from, how.from + 1);
      return { ...song, order: order.toSpliced(how.from, 1).toSpliced(how.to, 0, ...place) };
    }
    case 'remove':
      return without(song, order, how.place);
  }
};

export const NEW_LAYER: Layer = {
  ...AS_MADE,
  sounds: [],
  knobs: [],
  sweep: null,
  notes: [],
  lines: [],
  output: NO_MIX.keys,
  bars: null,
  different: false,
};

const sent = (song: Song, { source, output }: Extract<Change, { kind: 'output' }>): Song =>
  source.kind === 'layer'
    ? {
        ...song,
        layers: song.layers.map((layer, at) =>
          at === source.layer ? { ...layer, output } : layer,
        ),
      }
    : { ...song, mix: { ...song.mix, [source.kind]: output } };

const isEmpty = ({ muted, notes, sounds, lines, sweep }: Layer) =>
  !muted && !sweep && notes.length + sounds.length + lines.length === 0;
type LayerChange = Extract<Change, { kind: 'newLayer' | 'removeLayer' | 'clearLines' }>;
const isLayerChange = (change: Change): change is LayerChange =>
  ['newLayer', 'removeLayer', 'clearLines'].includes(change.kind);
const layersAfter = ({ layers, mix }: Song, change: LayerChange): Layer[] => {
  switch (change.kind) {
    case 'newLayer':
      // It goes where the piano keys go, as in the engine. One that is empty is enough.
      return layers.some(isEmpty) ? layers : [...layers, { ...NEW_LAYER, output: mix.keys }];
    case 'removeLayer':
      return layers.toSpliced(change.layer, 1);
    case 'clearLines':
      return layers.filter(({ lines }) => lines.length === 0);
  }
};

type LevelChange = Extract<Change, { kind: 'mute' | 'when' | 'loudness' | 'round' }>;
const isLevelChange = (change: Change): change is LevelChange =>
  ['mute', 'when', 'loudness', 'round'].includes(change.kind);
/** A slow move always says how long it is, and can be longer than its part. */
const roundOfMove = ({ layers, longestMove }: Song, layer: number | null, bars: number | null) =>
  layers[layer ?? -1]?.sweep ? within(bars ?? longestMove, 1, longestMove) : bars;
/** How loud and how long a layer is, or how loud the beat is. */
const levelled = (song: Song, how: LevelChange): Song => {
  const { kind, layer, ...change } =
    how.kind === 'round' ? { ...how, bars: roundOfMove(song, how.layer, how.bars) } : how;
  const level = kind === 'when' ? { ...change, muted: false } : change;
  return layer === null
    ? { ...song, beat: { ...song.beat, ...level } }
    : {
        ...song,
        layers: song.layers.map((one, at) => (at === layer ? { ...one, ...level } : one)),
      };
};

type SweepChange = Extract<Change, { kind: 'sweep' }>;
/** Whose knob it is. A layer of the pretend deck has only its first sound. */
const sweptSound = ({ layers }: Song, { dial, layer }: SweepChange) => {
  if (dial.kind === 'effect') return null;
  return layer === null ? 'Beat' : (layers[layer]?.sounds[0] ?? '');
};
const swept = (song: Song, change: SweepChange): Song => {
  const { dial, from, to } = change;
  const { longestMove: bars } = song;
  const way = {
    from: within(from, 0, 1),
    to: within(to, 0, 1),
    over: within(change.bars, 1, bars),
  };
  const sound = sweptSound(song, change);
  if (sound === '') return song;
  const ticks = bars * TICKS_IN_BAR;
  const sweep = { dial, knob: null, sound, ticks, points: straightMove(way, bars) };
  const isSame = (one: Layer) => one.sweep?.sound === sound && isSameDial(one.sweep.dial, dial);
  const layers = song.layers.some(isSame)
    ? song.layers.map((one) => (isSame(one) ? { ...one, bars, sweep } : one))
    : [...song.layers, { ...NEW_LAYER, bars, sweep }];
  return { ...song, layers };
};

/** A part that plays more than once in a row has room for a longer move. */
const longestMove = ({ bars, order, open }: Song) =>
  bars * Math.max(1, ...order.filter((it) => it.section === open).map(({ times }) => times));

type Setting = Extract<Change, { kind: 'mix' | 'effect' | 'easy' | 'tempo' }>;
/** These are not in undo. */
const isSetting = (change: Change): change is Setting =>
  ['mix', 'effect', 'easy', 'tempo'].includes(change.kind);
const withSetting = (song: Song, change: Setting): Song => {
  switch (change.kind) {
    case 'mix': {
      const levels = { ...song.mix.levels, [change.dial]: within(change.value, 0, 1) };
      return { ...song, mix: { ...song.mix, levels } };
    }
    case 'effect':
      return { ...song, effects: { ...song.effects, [change.dial]: within(change.value, 0, 1) } };
    case 'easy':
      return { ...song, easy: change.easy };
    case 'tempo':
      return { ...song, tempo: within(change.tempo, 40, 240) };
  }
};
/** An older song with the settings of now. */
const withSettingsOf = (song: Song, { tempo, effects, easy, mix }: Song): Song => ({
  ...song,
  tempo,
  effects,
  easy,
  mix: { ...song.mix, levels: mix.levels },
});
/** What stays as it is leaves nothing to undo. */
const isSame = (song: Song, next: Song) => JSON.stringify(song) === JSON.stringify(next);
const isForUndo = (song: Song, next: Song, change: Change) =>
  !isSetting(change) &&
  !(change.kind === 'arrange' && change.how.kind === 'open') &&
  !isSame(song, next);

const written = (
  song: Song,
  change: Exclude<Change, Setting | LayerChange | LevelChange | SweepChange | { kind: 'swing' }>,
): Song => {
  switch (change.kind) {
    case 'step':
      return withStep(song, change.part, change.step, change.note);
    case 'note':
      return withNote(song, change.how);
    case 'notes':
      return withSpan(song, change.how);
    case 'arrange':
      return arranged(song, change.how);
    case 'erase':
    case 'levelEverywhere':
      return song;
    case 'clear':
      return { ...song, swing: 0, steps: emptySteps(), layers: [] };
    case 'output':
      return sent(song, change);
    case 'bars': {
      const bars = within(change.bars, 1, 8);
      const sections = song.sections.map((it, at) => (at === song.open ? { ...it, bars } : it));
      return { ...song, bars, sections };
    }
  }
};

const altered = (song: Song, change: Exclude<Change, Setting>): Song => {
  if (isLayerChange(change)) return { ...song, layers: layersAfter(song, change) };
  if (change.kind === 'swing') return { ...song, swing: within(change.amount, 0, 1) };
  if (change.kind === 'sweep') return swept(song, change);
  return isLevelChange(change) ? levelled(song, change) : written(song, change);
};
/** A change to the song, as far as these tests need it. The real rules are tested in Rust. */
const changed = (song: Song, change: Exclude<Change, Setting>): Song => {
  const next = altered(song, change);
  return { ...next, longestMove: longestMove(next) };
};

export const SAVED = 'song-1766000000';

const JOBS: Midi['jobs'] = [
  { id: 'volume', name: 'Volume', isPress: false },
  { id: 'fade', name: 'Fade', isPress: false },
  { id: 'hold', name: 'Hold notes', isPress: true },
  { id: 'play', name: 'Play', isPress: true },
];
const isSameHandle = (a: Handle, b: Handle | null) =>
  !b || (a.device === b.device && a.kind === b.kind && a.number === b.number);

/** What the knobs do for a sample. */
const SAMPLER = {
  name: 'Sample',
  about: 'A recording, or a piece of one.',
  dials: (
    [
      ['Start', 'At its beginning', 'At its end'],
      ['End', 'At its beginning', 'At its end'],
      ['Comes back to', 'Start', 'End'],
      ['Fades out', 'Quickly', 'Slowly'],
    ] as const
  ).map(([name, ...ends]) => ({ name, ends: [...ends] as [string, string], choices: [] })),
};

/**
 * A deck without sound that remembers what it was asked. What it answers has to be what the real one does:
 * `contract.test.ts` compares them.
 */
export const createFakeDeck = (
  start: Partial<Everything> = {},
  names: readonly string[] = [SAVED],
) => {
  let song: Song = { ...EMPTY, steps: emptySteps(), ...start.song };
  let before: readonly Song[] = [];
  let saved: ReadonlyMap<string, Song | null> = new Map(names.map((name) => [name, null]));
  let listeners: Listeners | undefined;
  let keysPart = PIANO;
  let clip: readonly Note[] = [];
  let loops: readonly KeptLoop[] = [
    {
      name: 'loop-1766000000',
      title: 'Microphone',
      bars: 2,
      tempo: 80,
      hasVoice: true,
      problem: null,
    },
  ];
  let gear: Gear = {
    speakers: [
      { id: 'speakers', name: 'Loudspeakers' },
      { id: 'headphones', name: 'Headphones' },
    ],
    microphones: [{ id: 'webcam', name: 'Webcam' }],
    speaker: null,
    microphone: null,
    problem: null,
  };
  let stage: Stage = { isLive: false, isLocked: false };
  /** The song from before somebody played live. */
  let beforeLive: { readonly song: Song; readonly before: readonly Song[] } | null = null;
  let isRunning = false;
  let waiting: number | null = null;
  const wait = (place: number | null) => {
    if (place === waiting) return;
    waiting = place;
    tell('waiting', place);
  };
  /** Gives the reason when somebody locked this. */
  const whyLocked = () => (stage.isLocked ? LOCKED : undefined);
  const whyNotLeaving = () => {
    const isChanged = beforeLive !== null && !isSame({ ...beforeLive.song, open: song.open }, song);
    return whyLocked() ?? concert.whyShow() ?? (isChanged ? CHANGED : undefined);
  };
  const unless = <Answer>(why: string | undefined, act: () => Answer | Promise<Answer>) =>
    why === undefined ? Promise.resolve(act()) : Promise.reject<Answer>(new Error(why));
  const tell = <Name extends keyof News>(name: Name, news: News[Name]) => {
    const hear: ((news: News[Name]) => void) | undefined = listeners?.[name];
    hear?.(news);
  };
  let midi: Midi = { jobs: JOBS, assigned: [], learning: null };
  const changeMidi = (next: Partial<Midi>) => {
    midi = { ...midi, ...next };
    tell('midi', midi);
  };
  let shared: SharedBeat = {
    way: 'off',
    state: 'off',
    outputs: [],
    output: null,
    source: null,
    tempo: null,
  };
  let isBeatNew = false;
  const beatState = (): BeatState => {
    if (shared.way === 'off') return 'off';
    if (shared.way === 'follows') return 'waits';
    return shared.output && shared.outputs.includes(shared.output) ? 'leads' : 'noDevice';
  };
  const changeBeat = (next: Partial<SharedBeat>) => {
    shared = { ...shared, ...next };
    shared = { ...shared, state: next.state ?? beatState() };
    isBeatNew = true;
    return null;
  };
  /** Goes on with a song that undo can take back. */
  const change = (next: Song) => {
    if (isSame(song, next)) return Promise.resolve(song);
    before = [...before, song];
    song = { ...next, canUndo: true };
    return Promise.resolve(song);
  };
  const {
    calls: sampler,
    parts: partsNow,
    setKept,
  } = createFakeSampler({
    parts: start.parts ?? PARTS,
    song: () => song,
    setSong: (next) => {
      song = next;
    },
  });
  const save = () => {
    saved = new Map([...saved, [SAVED, song]]);
    return SAVED;
  };
  const everything = (): Everything => ({
    sounds: SOUNDS,
    sampler: SAMPLER,
    groups: GROUPS,
    parts: [...partsNow()],
    problem: null,
    trouble: null,
    volume: 1,
    device: false,
    stage,
    ...start,
    song,
    ...(start.parts && { parts: [...partsNow()] }),
  });
  const concert = createFakeShow({
    tell,
    whyLocked,
    open: (name) => {
      song = { ...(saved.get(name) ?? song), canUndo: false };
      before = [];
      beforeLive = { song, before };
      stage = { ...stage, isLive: true };
      return everything();
    },
    end: () => {
      if (beforeLive) ({ song, before } = beforeLive);
      beforeLive = null;
      stage = { ...stage, isLive: false };
      return { parts: [...partsNow()], song };
    },
    isChanged: () => beforeLive !== null && !isSame(beforeLive.song, song),
    setTempo: (tempo) => {
      song = { ...song, tempo };
      tell('song', song);
    },
  });

  return {
    ...sampler,
    ...concert.calls,
    /** What the deck does by itself in a show. */
    showIs: concert.become,
    nextSongBegins: concert.nextSongBegins,
    tell,
    /** What is on the list of kept sounds. */
    setKept,
    /** Goes on with this song. */
    start: (next: Song) => {
      before = [];
      song = next;
      tell('song', song);
    },
    /** What the recorder does when something was played into the loop. */
    addLayer: () => {
      const layer = { ...NEW_LAYER, sounds: ['Organ'] };
      void change({ ...song, layers: [...song.layers, layer] });
      tell('song', song);
    },
    /** What the deck does when something on a MIDI device is touched while it waits for that. */
    touch: (handle: Handle) => {
      if (!midi.learning) return;
      const assigned = { handle, job: midi.learning, isReversed: false, isPlugged: true };
      changeMidi({ assigned: [...midi.assigned, assigned], learning: null });
    },
    unplug: () => {
      changeMidi({ assigned: midi.assigned.map((it) => ({ ...it, isPlugged: false })) });
    },
    midi: vi.fn(() => Promise.resolve(midi)),
    learn: vi.fn((job: string | null) => {
      const learning = JOBS.some(({ id }) => id === job) ? job : null;
      changeMidi({ learning });
    }),
    forget: vi.fn((handle: Handle | null) =>
      unless(whyLocked(), () => {
        changeMidi({ assigned: midi.assigned.filter((it) => !isSameHandle(it.handle, handle)) });
        return null;
      }),
    ),
    turnRound: vi.fn((handle: Handle) => {
      changeMidi({
        assigned: midi.assigned.map((it) =>
          isSameHandle(it.handle, handle) ? { ...it, isReversed: !it.isReversed } : it,
        ),
      });
    }),
    knobsTurn: vi.fn<Deck['knobsTurn']>(),
    /** What the deck does when something about the shared beat changes by itself. */
    changeBeat: (next: Partial<SharedBeat>) => {
      changeBeat(next);
      tell('beat', shared);
    },
    sharedBeat: vi.fn(() => {
      if (isBeatNew) tell('beat', shared);
      isBeatNew = false;
      return Promise.resolve(shared);
    }),
    shareBeat: vi.fn((way: BeatWay) => Promise.resolve(changeBeat({ way }))),
    useOutput: vi.fn((output: string | null) => Promise.resolve(changeBeat({ output }))),
    playsWhole: vi.fn<Deck['playsWhole']>(),
    everything: vi.fn(() => Promise.resolve(everything())),
    keyboards: vi.fn(() => Promise.resolve<readonly string[]>([])),
    play: vi.fn((event: DeckEvent) => {
      const isKey = 'part' in event && event.part === PIANO;
      const isNote = event.kind === 'noteOn' || event.kind === 'noteOff';
      tell('live', isKey && isNote ? { ...event, part: keysPart } : event);
      if (event.kind === 'noteOn' && isKey) tell('key', event.note);
    }),
    keysPlay: vi.fn((part: number) => {
      keysPart = part;
    }),
    click: vi.fn<Deck['click']>(),
    edit: vi.fn((how: Change) =>
      unless(takesAway(how) ? whyLocked() : undefined, () => {
        const next = isSetting(how) ? withSetting(song, how) : changed(song, how);
        if (isForUndo(song, next, how)) return change(next);
        song = next;
        return song;
      }),
    ),
    hear: vi.fn<Deck['hear']>(),
    copy: vi.fn((span: Span) => {
      const copied = notesOf(song, span.track).filter((note) => isIn(span, note));
      clip = copied.map((note) => ({ ...note, at: note.at - span.from }));
      return Promise.resolve(clip.length);
    }),
    paste: vi.fn((track: Track, at: number) =>
      change(
        withMore(
          song,
          track,
          clip.map((note) => ({ ...note, at: note.at + at })),
        ),
      ),
    ),
    volume: vi.fn<Deck['volume']>(),
    draw: vi.fn<Deck['draw']>((stroke) =>
      change({
        ...song,
        layers: [
          ...song.layers,
          { ...NEW_LAYER, sounds: ['Theremin'], lines: [[...stroke]], output: song.mix.theremin },
        ],
      }),
    ),
    undo: vi.fn(() => {
      const last = before.at(-1);
      before = before.slice(0, -1);
      song = last
        ? withSettingsOf({ ...last, canUndo: before.length > 0 }, song)
        : { ...song, canUndo: false };
      return Promise.resolve({ parts: [...partsNow()], song });
    }),
    record: vi.fn<Deck['record']>((on) => unless(on ? whyLocked() : undefined, () => song)),
    pause: vi.fn<Deck['pause']>(() => Promise.resolve(song)),
    microphone: vi.fn<Deck['microphone']>(() => Promise.resolve(null)),
    gear: vi.fn(() => Promise.resolve(gear)),
    useSpeaker: vi.fn<Deck['useSpeaker']>((speaker) => {
      gear = { ...gear, speaker };
      return Promise.resolve(null);
    }),
    useMicrophone: vi.fn<Deck['useMicrophone']>((microphone) => {
      gear = { ...gear, microphone };
      return Promise.resolve(null);
    }),
    tryMicrophone: vi.fn<Deck['tryMicrophone']>(() => Promise.resolve(null)),
    run: vi.fn<Deck['run']>(() => {
      isRunning = true;
      return Promise.resolve(null);
    }),
    runFrom: vi.fn<Deck['runFrom']>(() => Promise.resolve(null)),
    runAround: vi.fn<Deck['runAround']>(() => Promise.resolve(null)),
    playOnly: vi.fn<Deck['playOnly']>(),
    stop: vi.fn<Deck['stop']>(() => {
      isRunning = false;
      wait(null);
      return Promise.resolve(null);
    }),
    next: vi.fn<Deck['next']>((place) => {
      if (isRunning) wait(place);
      return Promise.resolve(null);
    }),
    /** What the deck does when the next bar begins. */
    nextBar: () => {
      if (waiting === null) return;
      const place = waiting;
      wait(null);
      song = { ...song, open: orderOf(song)[place]?.section ?? song.open };
      tell('song', song);
      tell('arrived', place);
    },
    panic: vi.fn<Deck['panic']>(() => {
      tell('live', { kind: 'allOff' });
    }),
    buttonsDo: vi.fn<Deck['buttonsDo']>(),
    checkLeaving: vi.fn<Deck['checkLeaving']>(() => unless(whyNotLeaving(), () => null)),
    playLive: vi.fn<Deck['playLive']>(() => {
      beforeLive ??= { song, before };
      stage = { ...stage, isLive: true };
      return Promise.resolve(null);
    }),
    endLive: vi.fn<Deck['endLive']>((keeps) =>
      unless(whyLocked(), () => {
        if (beforeLive && !keeps) ({ song, before } = beforeLive);
        beforeLive = null;
        stage = { ...stage, isLive: false };
        const parts = [...partsNow()];
        if (!keeps) tell('parts', parts);
        return { parts, song };
      }),
    ),
    lock: vi.fn<Deck['lock']>((isLocked) => {
      stage = { ...stage, isLocked };
      return Promise.resolve(null);
    }),
    save: vi.fn(() => Promise.resolve(save())),
    layersApart: vi.fn<Deck['layersApart']>(() =>
      Promise.resolve([
        ...song.layers.map((layer, at) => ({
          name: `${String(at + 1)} ${layerName(layer)}`,
          isOff: layer.muted,
        })),
        { name: 'Beat', isOff: song.beat.muted },
      ]),
    ),
    saveApart: vi.fn<Deck['saveApart']>(() =>
      Promise.resolve({ folder: 'song-1766000000 layers', files: 2, leftOut: [] }),
    ),
    stopApart: vi.fn<Deck['stopApart']>(),
    keepLoop: vi.fn<Deck['keepLoop']>((layer) => {
      const one = layer === null ? undefined : song.layers[layer];
      const kept = {
        name: `loop-${String(1766000000 + loops.length)}`,
        title: one ? layerName(one) : 'Beat',
        bars: one ? (one.bars ?? song.bars) : 1,
        tempo: song.tempo,
        hasVoice: false,
        problem: null,
      };
      loops = [kept, ...loops];
      return Promise.resolve(kept);
    }),
    keptLoops: vi.fn(() => Promise.resolve(loops)),
    putLoop: vi.fn<Deck['putLoop']>((name) => {
      const sounds = loops.filter((kept) => kept.name === name).map(({ title }) => title);
      return change({
        ...song,
        layers: [...song.layers, { ...NEW_LAYER, sounds }],
      });
    }),
    hearLoop: vi.fn<Deck['hearLoop']>(() => Promise.resolve(true)),
    throwLoop: vi.fn<Deck['throwLoop']>((name) => {
      loops = loops.filter((kept) => kept.name !== name);
      return Promise.resolve(null);
    }),
    songs: vi.fn(() => Promise.resolve<readonly string[]>([...saved.keys()])),
    open: vi.fn<Deck['open']>((name) => {
      song = { ...(saved.get(name) ?? song), canUndo: false };
      before = [];
      return Promise.resolve(everything());
    }),
    begin: vi.fn<Deck['begin']>(() =>
      unless(whyNotLeaving(), () => {
        const hasMusic = song.layers.length > 0 || song.steps.flat().some((note) => note !== null);
        const old = hasMusic ? save() : null;
        song = { ...song, steps: emptySteps(), layers: [], canUndo: false };
        before = [];
        if (beforeLive) beforeLive = { song, before };
        return old;
      }),
    ),
    follow: vi.fn((next: Listeners) => {
      listeners = next;
      return () => {
        listeners = undefined;
      };
    }),
  } satisfies Deck & Record<string, unknown>;
};

export type FakeDeck = ReturnType<typeof createFakeDeck>;
