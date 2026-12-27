import { vi } from 'vitest';
import { orderOf } from '../arranging';
import type { Deck, Listeners, News } from '../deck';
import { NO_MIX } from '../mixing';
import { STILL } from '../movement';
import { PIANO } from '../parts';
import { PLAIN } from '../shape';
import { EMPTY, STEPS } from '../song';
import type { Arrange } from '../types/Arrange';
import type { Change } from '../types/Change';
import type { DeckEvent } from '../types/DeckEvent';
import type { Everything } from '../types/Everything';
import type { Gear } from '../types/Gear';
import type { Layer } from '../types/Layer';
import type { NoteChange } from '../types/NoteChange';
import type { Part } from '../types/Part';
import type { Place } from '../types/Place';
import type { Song } from '../types/Song';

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

/** The same for one note. */
const withNote = (song: Song, how: NoteChange): Song => {
  if (how.kind === 'step')
    return {
      ...song,
      steps: song.steps.map((steps, part) =>
        part === how.part ? steps.with(how.step, how.note) : steps,
      ),
    };
  if (how.kind === 'moveStep')
    return {
      ...song,
      steps: song.steps.map((steps, part) =>
        part === how.part
          ? steps.with(how.to, steps[how.from] ?? null).with(how.from, null)
          : steps,
      ),
    };
  const layers = song.layers.map((layer, at) => {
    if (at !== how.layer) return layer;
    if (how.kind === 'remove')
      return { ...layer, notes: layer.notes.filter((_, index) => index !== how.index) };
    if (how.kind === 'add') {
      const added = { at: how.at, length: 240, note: how.note, loudness: 0.8, sound: 'Organ' };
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

const sent = (song: Song, { source, output }: Extract<Change, { kind: 'output' }>): Song =>
  source.kind === 'layer'
    ? {
        ...song,
        layers: song.layers.map((layer, at) =>
          at === source.layer ? { ...layer, output } : layer,
        ),
      }
    : { ...song, mix: { ...song.mix, [source.kind]: output } };

/** It goes where the piano keys go, as in the engine. */
const newLayer = ({ mix }: Song): Layer => ({
  muted: false,
  sounds: [],
  notes: [],
  lines: [],
  output: mix.keys,
});

/** The sliders are not in undo. */
const withSetting = (song: Song, change: Change): Song => {
  switch (change.kind) {
    case 'mix': {
      const levels = { ...song.mix.levels, [change.dial]: change.value };
      return { ...song, mix: { ...song.mix, levels } };
    }
    case 'effect':
      return { ...song, effects: { ...song.effects, [change.dial]: change.value } };
    default:
      return { ...song, canUndo: true, ...change };
  }
};

/** A change to the song, as far as these tests need it. The real rules are tested in Rust. */
const changed = (song: Song, change: Change): Song => {
  const next = { ...song, canUndo: true };
  switch (change.kind) {
    case 'step':
      return {
        ...next,
        steps: song.steps.map((steps, part) =>
          part === change.part ? steps.with(change.step, change.note) : steps,
        ),
      };
    case 'note':
      return withNote(next, change.how);
    case 'newLayer':
      return { ...next, layers: [...song.layers, newLayer(song)] };
    case 'mute':
      return {
        ...next,
        layers: song.layers.map((layer, at) =>
          at === change.layer ? { ...layer, muted: change.muted } : layer,
        ),
      };
    case 'clearLines':
      return { ...next, layers: song.layers.filter(({ lines }) => lines.length === 0) };
    case 'arrange':
      return arranged(next, change.how);
    case 'erase':
      return next;
    case 'clear':
      return { ...next, steps: emptySteps(), layers: [] };
    case 'output':
      return sent(next, change);
    default:
      return withSetting(song, change);
  }
};

/** A deck without sound that remembers what it was asked. */
export const createFakeDeck = (start: Partial<Everything> = {}) => {
  let song: Song = { ...EMPTY, steps: emptySteps() };
  let listeners: Listeners | undefined;
  let keysPart = PIANO;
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
  const change = (next: Song) => {
    song = next;
    return Promise.resolve(song);
  };
  const everything = (): Everything => ({
    sounds: SOUNDS,
    groups: GROUPS,
    parts: [...PARTS],
    song,
    problem: null,
    volume: 1,
    device: false,
    ...start,
  });

  return {
    tell,
    /** Goes on with this song. */
    start: (next: Song) => {
      song = next;
      tell('song', song);
    },
    /** What the recorder does when something was played into the loop. */
    addLayer: () => {
      const layer = { muted: false, sounds: ['Organ'], notes: [], lines: [], output: NO_MIX.keys };
      song = { ...song, layers: [...song.layers, layer] };
      tell('song', song);
    },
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
    volume: vi.fn<Deck['volume']>(),
    edit: vi.fn((next: Change) => change(changed(song, next))),
    hear: vi.fn<Deck['hear']>(),
    draw: vi.fn<Deck['draw']>((stroke) =>
      change({
        ...song,
        canUndo: true,
        layers: [
          ...song.layers,
          {
            muted: false,
            sounds: ['Theremin'],
            notes: [],
            lines: [[...stroke]],
            output: song.mix.theremin,
          },
        ],
      }),
    ),
    undo: vi.fn(() => change({ ...song, layers: song.layers.slice(0, -1), canUndo: false })),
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
    stop: vi.fn(() => Promise.resolve(null)),
    save: vi.fn(() => Promise.resolve('song-1766000000')),
    songs: vi.fn(() => Promise.resolve<readonly string[]>(['song-1766000000'])),
    open: vi.fn<Deck['open']>(() => Promise.resolve(everything())),
    begin: vi.fn<Deck['begin']>(() => {
      const hasMusic = song.layers.length > 0 || song.steps.flat().some((note) => note !== null);
      song = { ...song, steps: emptySteps(), layers: [], canUndo: false };
      return Promise.resolve(hasMusic ? 'song-1766000000' : null);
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
