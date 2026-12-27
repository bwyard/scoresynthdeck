import { vi } from 'vitest';
import { orderOf } from '../arranging';
import type { Deck, Listeners, News } from '../deck';
import { NO_MIX } from '../mixing';
import { STILL } from '../movement';
import { PIANO } from '../parts';
import { PLAIN } from '../shape';
import { EMPTY, STEP_TICKS, STEPS, TICKS_IN_BAR } from '../song';
import type { Arrange } from '../types/Arrange';
import type { Change } from '../types/Change';
import type { DeckEvent } from '../types/DeckEvent';
import type { Everything } from '../types/Everything';
import type { Gear } from '../types/Gear';
import type { Handle } from '../types/Handle';
import type { Midi } from '../types/Midi';
import type { Layer } from '../types/Layer';
import type { Note } from '../types/Note';
import type { NoteChange } from '../types/NoteChange';
import type { Part } from '../types/Part';
import type { Place } from '../types/Place';
import type { Song } from '../types/Song';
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

/** Every part has the same beat here. */
const arranged = (song: Song, how: Arrange): Song => {
  const order = orderOf(song);
  const id = Math.max(...order.map((place) => place.id)) + 1;
  switch (how.kind) {
    case 'open':
      return { ...song, open: how.section };
    case 'copy': {
      const at = song.sections.length;
      const copy = { name: null, title: `Part ${String(at + 1)}`, bars: song.bars };
      return {
        ...song,
        sections: [...song.sections, copy],
        open: at,
        order: [...order, { id, section: at, times: 1 }],
      };
    }
    case 'name': {
      const title = how.name ?? `Part ${String(song.open + 1)}`;
      const named = { name: how.name, title, bars: song.bars };
      return { ...song, sections: song.sections.with(song.open, named) };
    }
    case 'again':
      return { ...song, order: [...order, { id, section: how.section, times: 1 }] };
    case 'move': {
      const place = order.slice(how.from, how.from + 1);
      return { ...song, order: order.toSpliced(how.from, 1).toSpliced(how.to, 0, ...place) };
    }
    case 'times':
      return {
        ...song,
        order: order.map((place, at) =>
          at === how.place ? { ...place, times: how.times } : place,
        ),
      };
    case 'remove':
      return without(song, order, how.place);
  }
};

export const NEW_LAYER: Layer = {
  muted: false,
  sounds: [],
  notes: [],
  lines: [],
  output: NO_MIX.keys,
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

const isEmpty = ({ muted, notes, sounds, lines }: Layer) =>
  !muted && notes.length + sounds.length + lines.length === 0;
type LayerChange = Extract<Change, { kind: 'newLayer' | 'mute' | 'clearLines' }>;
const isLayerChange = (change: Change): change is LayerChange =>
  ['newLayer', 'mute', 'clearLines'].includes(change.kind);
const layersAfter = ({ layers, mix }: Song, change: LayerChange): Layer[] => {
  switch (change.kind) {
    case 'newLayer':
      // It goes where the piano keys go, as in the engine. One that is empty is enough.
      return layers.some(isEmpty) ? layers : [...layers, { ...NEW_LAYER, output: mix.keys }];
    case 'mute':
      return layers.map((layer, at) =>
        at === change.layer ? { ...layer, muted: change.muted } : layer,
      );
    case 'clearLines':
      return layers.filter(({ lines }) => lines.length === 0);
  }
};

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
/** Parts, layers and notes that stay as they are leave nothing to undo. */
const isSame = (song: Song, next: Song, { kind }: Change) =>
  ['arrange', 'newLayer', 'note', 'notes', 'clearLines'].includes(kind) &&
  JSON.stringify(song) === JSON.stringify(next);
const isForUndo = (song: Song, next: Song, change: Change) =>
  !isSetting(change) &&
  !(change.kind === 'arrange' && change.how.kind === 'open') &&
  !isSame(song, next, change);

/** A change to the song, as far as these tests need it. The real rules are tested in Rust. */
const changed = (song: Song, change: Exclude<Change, Setting>): Song => {
  if (isLayerChange(change)) return { ...song, layers: layersAfter(song, change) };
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
      return song;
    case 'clear':
      return { ...song, steps: emptySteps(), layers: [] };
    case 'output':
      return sent(song, change);
    case 'bars': {
      const bars = within(change.bars, 1, 8);
      const sections = song.sections.map((it, at) => (at === song.open ? { ...it, bars } : it));
      return { ...song, bars, sections };
    }
  }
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

/**
 * A deck without sound that remembers what it was asked. What it answers has to be what the real one does:
 * `contract.test.ts` compares them.
 */
export const createFakeDeck = (
  start: Partial<Everything> = {},
  names: readonly string[] = [SAVED],
) => {
  let song: Song = { ...EMPTY, steps: emptySteps() };
  let before: readonly Song[] = [];
  let saved: ReadonlyMap<string, Song | null> = new Map(names.map((name) => [name, null]));
  let listeners: Listeners | undefined;
  let keysPart = PIANO;
  let clip: readonly Note[] = [];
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
  const tell = <Name extends keyof News>(name: Name, news: News[Name]) => {
    const hear: ((news: News[Name]) => void) | undefined = listeners?.[name];
    hear?.(news);
  };
  let midi: Midi = { jobs: JOBS, assigned: [], learning: null };
  const changeMidi = (next: Partial<Midi>) => {
    midi = { ...midi, ...next };
    tell('midi', midi);
  };
  /** Goes on with a song that undo can take back. */
  const change = (next: Song) => {
    before = [...before, song];
    song = { ...next, canUndo: true };
    return Promise.resolve(song);
  };
  const save = () => {
    saved = new Map([...saved, [SAVED, song]]);
    return SAVED;
  };
  const everything = (): Everything => ({
    sounds: SOUNDS,
    groups: GROUPS,
    parts: [...PARTS],
    song,
    problem: null,
    trouble: null,
    volume: 1,
    device: false,
    ...start,
  });

  return {
    tell,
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
    forget: vi.fn((handle: Handle | null) => {
      changeMidi({ assigned: midi.assigned.filter((it) => !isSameHandle(it.handle, handle)) });
    }),
    turnRound: vi.fn((handle: Handle) => {
      changeMidi({
        assigned: midi.assigned.map((it) =>
          isSameHandle(it.handle, handle) ? { ...it, isReversed: !it.isReversed } : it,
        ),
      });
    }),
    knobsTurn: vi.fn<Deck['knobsTurn']>(),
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
    edit: vi.fn((how: Change) => {
      const next = isSetting(how) ? withSetting(song, how) : changed(song, how);
      if (isForUndo(song, next, how)) return change(next);
      song = next;
      return Promise.resolve(song);
    }),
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
      return Promise.resolve(song);
    }),
    record: vi.fn(() => Promise.resolve(song)),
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
    run: vi.fn(() => Promise.resolve(null)),
    runFrom: vi.fn<Deck['runFrom']>(() => Promise.resolve(null)),
    playOnly: vi.fn<Deck['playOnly']>(),
    stop: vi.fn(() => Promise.resolve(null)),
    save: vi.fn(() => Promise.resolve(save())),
    songs: vi.fn(() => Promise.resolve<readonly string[]>([...saved.keys()])),
    open: vi.fn<Deck['open']>((name) => {
      song = { ...(saved.get(name) ?? song), canUndo: false };
      before = [];
      return Promise.resolve(everything());
    }),
    begin: vi.fn<Deck['begin']>(() => {
      const hasMusic = song.layers.length > 0 || song.steps.flat().some((note) => note !== null);
      const old = hasMusic ? save() : null;
      song = { ...song, steps: emptySteps(), layers: [], canUndo: false };
      before = [];
      return Promise.resolve(old);
    }),
    follow: vi.fn((next: Listeners) => {
      listeners = next;
      return () => {
        listeners = undefined;
      };
    }),
  } satisfies Deck & Record<string, unknown>;
};

export type FakeDeck = ReturnType<typeof createFakeDeck>;
