import { vi } from 'vitest';
import { orderOf } from '../arranging';
import { pointsUsed, RACK, withEffects } from './fake-effects';
import { createFakeSampler } from './fake-sampler';
import { createFakeShow } from './fake-show';
import type { Deck, Listeners, News } from '../deck';
import { NO_MIX } from '../mixing';
import { STILL } from '../movement';
import { beatOf } from '../hits';
import { ALWAYS } from '../listing';
import { PIANO } from '../parts';
import { PLAIN } from '../shape';
import { straightMove } from '../slope';
import { isSameDial } from '../sweep';
import { layerName } from '../layers';
import { isPartOff, NO_STRIP } from '../strip';
import { AS_MADE, EMPTY, roundOf, STEP_TICKS, STEPS, TICKS_IN_BAR } from '../song';
import type { Arrange } from '../types/Arrange';
import type { Change } from '../types/Change';
import type { ClickNote } from '../types/ClickNote';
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
import type { Preset } from '../types/Preset';
import type { Sent } from '../types/Sent';
import type { SectionName } from '../types/SectionName';
import type { Song } from '../types/Song';
import type { Stage } from '../types/Stage';
import type { Span } from '../types/Span';
import type { SpanChange } from '../types/SpanChange';
import type { Switch } from '../types/Switch';
import type { Through } from '../types/Through';
import type { Track } from '../types/Track';

const SWITCHES: readonly Switch[] = [
  { id: 'waves', name: 'Old waves', about: 'Leads and chords', startsOn: true },
  { id: 'weather', name: 'Weather', about: 'Wind and rain', startsOn: true },
  { id: 'drums', name: 'Drum machines', about: 'Kicks', startsOn: true },
];
const SOUNDS = (
  [
    ['Classic synth', 'waves'],
    ['Organ', 'waves'],
    ['Rain', 'weather'],
    ['Kick', 'drums'],
  ] as const
).map(([name, switchId]) => ({
  name,
  switchId,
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
  if (change.kind === 'effects') return ['ready', 'takeOut'].includes(change.how.kind);
  if (change.kind === 'note')
    return ['remove', 'chance', 'hitChance', 'sound'].includes(change.how.kind);
  if (change.kind === 'notes') return change.how.kind === 'takeAway';
  if (change.kind === 'arrange') return ['remove', 'asElsewhere'].includes(change.how.kind);
  return [
    'erase',
    'clearLines',
    'removeLayer',
    'clear',
    'pull',
    'stripEverywhere',
    'split',
  ].includes(change.kind);
};
/** A ready-made sound that shows at once. */
export const starter = (name: string, sound: number, knob: number, family: string): Preset => ({
  name,
  sound,
  knobs: [knob, 0.5, 0.5, 0.5],
  shape: PLAIN,
  family,
  isStarter: true,
});
const GROUPS = [
  {
    name: 'Keys',
    presets: [starter('Grand piano', 1, 0.3, 'Pianos'), starter('Church organ', 1, 0.9, 'Organs')],
  },
  { name: 'Drums', presets: [starter('Big kick', 3, 0.9, 'Kicks')] },
];
const PIANO_PART: Part = {
  sound: 0,
  knobs: [0.5, 0.5, 0.5, 0.5],
  note: 32,
  volume: 0.5,
  shape: PLAIN,
  movement: STILL,
};
const PARTS: readonly Part[] = Array.from({ length: 17 }, (_, part) => ({
  ...PIANO_PART,
  sound: part === 0 ? 0 : 3,
  note: part === PIANO ? 60 : 32 + part,
}));
const emptySteps = () => PARTS.map(() => Array<number | null>(STEPS).fill(null));

const within = (value: number, least: number, most: number) =>
  Math.min(most, Math.max(least, value));

/** How often a step of the beat plays, when that is not always. Without a note there is nothing to keep. */
const withChance = (
  song: Song,
  { part, at }: { part: number; at: number },
  chance: number,
): Song => {
  const others = song.special.filter((one) => one.part !== part || one.at !== at);
  const isThere = beatOf(song, part).some((one) => one.at === at);
  const extra = { chance: within(chance, 1, ALWAYS) };
  const all = isThere && extra.chance !== ALWAYS ? [...others, { part, at, extra }] : others;
  return {
    ...song,
    special: all.toSorted((one, other) => one.at - other.at || one.part - other.part),
  };
};

/** A step that is not there stays that way. */
const withStep = (song: Song, part: number, step: number, note: number | null): Song => ({
  ...song,
  special: song.special.filter(
    (one) => note !== null || one.part !== part || one.at !== step * STEP_TICKS,
  ),
  steps: song.steps.map((steps, at) =>
    at === part && step < STEPS ? steps.with(step, note) : steps,
  ),
});
/** The finest steps a beat can have, straight and in triplets. */
const FINEST = [60, 80];
/** The same at any moment of the bar. Where no step can be, nothing changes. */
const withHit = (song: Song, part: number, at: number, note: number | null): Song => {
  if (at % STEP_TICKS === 0) return withStep(song, part, at / STEP_TICKS, note);
  const canBe = at >= 0 && at < TICKS_IN_BAR && FINEST.some((finest) => at % finest === 0);
  if (!canBe || part >= song.steps.length) return song;
  const others = song.between.filter((hit) => hit.part !== part || hit.at !== at);
  const all = note === null ? others : [...others, { part, at, note }];
  return {
    ...song,
    special: song.special.filter((one) => note !== null || one.part !== part || one.at !== at),
    between: all.toSorted((one, other) => one.at - other.at || one.part - other.part),
  };
};
const beatenAt = (song: Song, part: number, at: number) =>
  beatOf(song, part).find((one) => one.at === at);
const noteAt = (song: Song, part: number, at: number) => beatenAt(song, part, at)?.note ?? null;
/** With a note at another moment, unless that has one already. */
const withMoved = (song: Song, part: number, [from, to]: readonly [number, number]) => {
  const note = noteAt(song, part, from);
  const isFree = noteAt(song, part, to) === null;
  const there = withHit(song, part, to, note);
  // Where no step can be, it is not there now either.
  const isThere = noteAt(there, part, to) !== null;
  const { chance = ALWAYS } = beatenAt(song, part, from) ?? {};
  return isFree && isThere
    ? withChance(withHit(there, part, from, null), { part, at: to }, chance)
    : song;
};

type BeatChange = Extract<Change, { kind: 'step' | 'hit' }>;
type InBeat = Extract<
  NoteChange | BeatChange,
  { kind: 'step' | 'moveStep' | 'hit' | 'moveHit' | 'hitChance' }
>;
const isInBeat = (how: NoteChange | BeatChange): how is InBeat =>
  ['step', 'moveStep', 'hit', 'moveHit', 'hitChance'].includes(how.kind);
const withBeaten = (song: Song, how: InBeat): Song => {
  if (how.kind === 'step') return withStep(song, how.part, how.step, how.note);
  if (how.kind === 'moveStep')
    return withMoved(song, how.part, [how.from * STEP_TICKS, how.to * STEP_TICKS]);
  if (how.kind === 'hit') return withHit(song, how.part, how.at, how.note);
  if (how.kind === 'hitChance') return withChance(song, how, how.chance);
  return withMoved(song, how.part, [how.from, how.to]);
};
type Adding = Extract<NoteChange, { kind: 'add' | 'write' | 'like' }>;
const isAdding = (how: NoteChange): how is Adding => ['add', 'write', 'like'].includes(how.kind);
const addedTo = (layer: Layer, how: Adding): Note | undefined => {
  const { at, length, note } = how;
  if (how.kind === 'like') {
    const other = layer.notes[how.index];
    return other && { ...other, at, length, note, chance: ALWAYS };
  }
  const loudness = how.kind === 'write' ? how.loudness : 0.8;
  const waiting =
    how.part === PIANO && layer.voice && layer.notes.length === 0 ? layer.sounds[0] : undefined;
  const sound = waiting ?? (how.part === 16 ? 'Bell' : 'Organ');
  return { at, length, note, loudness, sound, part: how.part, chance: ALWAYS };
};
const withAdded = (song: Song, layer: Layer, how: Adding): Layer => {
  const added = addedTo(layer, how);
  const isInLoop = how.at >= 0 && how.at < roundOf(layer, song) * TICKS_IN_BAR;
  if (!added || !isInLoop) return layer;
  const sounds = [...new Set([...layer.sounds, added.sound])];
  return { ...layer, sounds, notes: [...layer.notes, added] };
};
/** What is turned about a note of a layer. */
const turnedIn = (how: Exclude<NoteChange, InBeat | Adding | { kind: 'remove' }>) => {
  const { kind, layer: _layer, index: _index, ...rest } = how;
  if (kind === 'sound') {
    const to = PARTS[how.part];
    // Only the real deck knows the old pitch, for when it goes back to the piano.
    const own = how.part === 0 || !to ? {} : { note: to.note };
    return { ...rest, ...own, sound: SOUNDS[to?.sound ?? -1]?.name ?? '' };
  }
  return kind === 'chance' ? { chance: within(how.chance, 1, ALWAYS) } : rest;
};
/** The same for one note. */
const withNote = (song: Song, how: NoteChange | BeatChange): Song => {
  if (isInBeat(how)) return withBeaten(song, how);
  const layers = song.layers.map((layer, at) => {
    if (at !== how.layer) return layer;
    if (how.kind === 'remove')
      return { ...layer, notes: layer.notes.filter((_, index) => index !== how.index) };
    if (isAdding(how)) return withAdded(song, layer, how);
    if (how.kind === 'sound' && how.part >= PARTS.length) return layer;
    const notes = layer.notes.map((note, index) =>
      index === how.index ? { ...note, ...turnedIn(how) } : note,
    );
    const isOther = how.kind === 'sound';
    return {
      ...layer,
      notes,
      sounds: isOther ? [...new Set(notes.map(({ sound }) => sound))] : layer.sounds,
    };
  });
  return { ...song, layers };
};

/** The notes of a layer or a beat. */
const notesOf = (song: Song, track: Track): readonly Note[] =>
  track.kind === 'layer'
    ? (song.layers[track.layer]?.notes ?? [])
    : beatOf(song, track.part).map(({ at, note, chance = ALWAYS }) => ({
        at,
        length: 216,
        note,
        loudness: 0.8,
        sound: 'Kick',
        part: track.part,
        chance,
      }));
/** The song with other notes in it. Of the notes for one moment of a beat, the first one counts. */
const withNotes = (song: Song, track: Track, notes: readonly Note[]): Song =>
  track.kind === 'layer'
    ? {
        ...song,
        layers: song.layers.map((layer, at) =>
          at === track.layer
            ? {
                ...layer,
                notes: [...notes],
                sounds:
                  notes.length === 0 && layer.voice
                    ? layer.sounds
                    : [...new Set(notes.map(({ sound }) => sound))],
              }
            : layer,
        ),
      }
    : notes.toReversed().reduce(
        (before, { at, note, chance }) =>
          withChance(withHit(before, track.part, at, note), { part: track.part, at }, chance),
        beatOf(song, track.part).reduce(
          (before, { at }) => withHit(before, track.part, at, null),
          song,
        ),
      );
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
    const { every, length, note, part } = how;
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
        part,
        chance: ALWAYS,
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

type ForNew = Extract<Arrange, { kind: 'copy' | 'add' }>;
const isForNew = (how: Arrange): how is ForNew => ['copy', 'add'].includes(how.kind);
const nextId = (order: readonly Place[]) => Math.max(...order.map((place) => place.id)) + 1;
/** A copy goes to the end, an empty part right after its place. */
const withNew = (song: Song, order: readonly Place[], how: ForNew): Song => {
  const at = song.sections.length;
  const part = { name: null, title: 'New part', of: null, bars: song.bars };
  const isEmpty = how.kind === 'add';
  const place = isEmpty ? how.place + 1 : order.length;
  return {
    ...song,
    ...(isEmpty ? { layers: [], steps: emptySteps() } : {}),
    sections: [...song.sections, part],
    open: at,
    order: order.toSpliced(place, 0, { id: nextId(order), section: at, times: 1 }),
  };
};

const shownName = (name: SectionName | null) =>
  (typeof name === 'object' ? name?.Own : name) ?? 'New part';

/** Every part has the same beat here. */
const arranged = (song: Song, how: Arrange): Song => {
  const order = orderOf(song);
  if (isWhere(how)) return forWhere(song, order, how);
  if (isForPlace(how)) return withPlace(song, order, how);
  if (isForNew(how)) return withNew(song, order, how);
  const id = nextId(order);
  switch (how.kind) {
    case 'open':
      return { ...song, open: how.section };
    case 'name': {
      const title = shownName(how.name);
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
  sung: null,
  output: NO_MIX.keys,
  strip: NO_STRIP,
  bars: null,
  different: false,
  splits: false,
};

const sent = (song: Song, { source, output }: Extract<Change, { kind: 'output' }>): Song =>
  source.kind === 'layer'
    ? {
        ...song,
        layers: song.layers.map((layer, at) =>
          at === source.layer
            ? {
                ...layer,
                output,
                // One of the two says where it is.
                strip:
                  layer.output.speakers === output.speakers
                    ? layer.strip
                    : { ...layer.strip, place: NO_STRIP.place },
              }
            : layer,
        ),
      }
    : { ...song, mix: { ...song.mix, [source.kind]: output } };

const isEmpty = ({ muted, notes, sounds, lines, sweep }: Layer) =>
  !muted && !sweep && notes.length + sounds.length + lines.length === 0;
type LayerChange = Extract<
  Change,
  { kind: 'newLayer' | 'newSound' | 'removeLayer' | 'clearLines' | 'split' }
>;
const isLayerChange = (change: Change): change is LayerChange =>
  ['newLayer', 'newSound', 'removeLayer', 'clearLines', 'split'].includes(change.kind);
/** Here two notes with the same name have the same sound. */
const withSplits = (layer: Layer): Layer => ({
  ...layer,
  splits: new Set(layer.notes.map(({ sound }) => sound)).size + Number(layer.lines.length > 0) > 1,
});
const splitUp = (layer: Layer): readonly Layer[] => {
  const heard = layer.notes.toSorted((a, b) => a.at - b.at).map(({ sound }) => sound);
  const played = [...new Set(heard)].map((sound) => ({
    ...layer,
    sounds: [sound],
    notes: layer.notes.filter((note) => note.sound === sound),
    lines: [],
  }));
  const theremin = { ...layer, sounds: ['Theremin'], notes: [] };
  return layer.lines.length > 0 ? [...played, theremin] : played;
};
const layersAfter = ({ layers, mix }: Song, change: LayerChange): Layer[] => {
  switch (change.kind) {
    case 'newLayer':
      // It goes where the piano keys go, as in the engine. One that is empty is enough.
      return layers.some(isEmpty) ? layers : [...layers, { ...NEW_LAYER, output: mix.keys }];
    case 'newSound': {
      const { voice } = change;
      const sounds = [SOUNDS[voice.sound]?.name ?? ''];
      return [...layers, { ...NEW_LAYER, output: mix.keys, sounds, voice }];
    }
    case 'removeLayer':
      return layers.toSpliced(change.layer, 1);
    case 'split':
      return layers.flatMap((layer, at) =>
        at === change.layer && layer.splits ? splitUp(layer) : [layer],
      );
    case 'clearLines':
      return layers.filter(({ lines }) => lines.length === 0);
  }
};

const withVoice = ({ voice: given, ...layer }: Layer): Layer => {
  const [name, ...others] = new Set(layer.notes.map(({ sound }) => sound));
  const isNew = layer.notes.length + layer.lines.length === 0 && !layer.sung && !layer.sweep;
  if (given && isNew) return { ...layer, voice: given };
  if (name === undefined || others.length > 0) return layer;
  const sound = SOUNDS.findIndex((it) => it.name === name);
  return { ...layer, voice: given ?? { ...PIANO_PART, sound: Math.max(sound, 0) } };
};
const voiced = (song: Song, how: Extract<Change, { kind: 'voice' }>): Song => {
  const { name = '' } = SOUNDS[how.voice.sound] ?? {};
  const given = (layer: Layer) => ({
    ...layer,
    voice: how.voice,
    sounds: [name],
    notes: layer.notes.map((note) => ({ ...note, sound: name })),
  });
  const after = (layer: Layer): Layer => {
    if (!layer.voice) return layer;
    if (how.knob === null) return given(layer);
    const knobs = layer.voice.knobs.map((value, knob) =>
      knob === how.knob ? (how.voice.knobs[knob] ?? value) : value,
    );
    return { ...layer, voice: { ...layer.voice, knobs } };
  };
  const layers = song.layers.map((layer, at) => (at === how.layer ? after(layer) : layer));
  return { ...song, layers };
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

type StripChange = Extract<Change, { kind: 'strip' | 'stripEverywhere' | 'off' }>;
const isStripChange = (change: Change): change is StripChange =>
  ['strip', 'stripEverywhere', 'off'].includes(change.kind);
/** The mixer, for one layer or one pad. */
const stripped = (song: Song, change: StripChange): Song => {
  switch (change.kind) {
    case 'stripEverywhere':
      return song;
    case 'off': {
      const bit = 2 ** change.part;
      const rest = song.mixer.off - (isPartOff(song.mixer, change.part) ? bit : 0);
      return { ...song, mixer: { ...song.mixer, off: rest + (change.off ? bit : 0) } };
    }
    case 'strip': {
      const layers = song.layers.map((layer, at) => {
        if (at !== change.layer) return layer;
        const strip = { ...layer.strip, [change.dial]: within(change.value, 0, 1) };
        const isPlaced = change.dial === 'place';
        const output = isPlaced ? { ...layer.output, speakers: 'both' as const } : layer.output;
        return { ...layer, strip, output };
      });
      return { ...song, layers };
    }
  }
};

type Setting = Extract<
  Change,
  { kind: 'mix' | 'effect' | 'easy' | 'tempo' | 'mixer' | 'makeRoom' | 'kick' }
>;
/** These are not in undo. */
const isSetting = (change: Change): change is Setting =>
  ['mix', 'effect', 'easy', 'tempo', 'mixer', 'makeRoom', 'kick'].includes(change.kind);
const withSetting = (song: Song, change: Setting): Song => {
  switch (change.kind) {
    case 'mix': {
      const levels = { ...song.mix.levels, [change.dial]: within(change.value, 0, 1) };
      return { ...song, mix: { ...song.mix, levels } };
    }
    case 'effect':
      return { ...song, effects: { ...song.effects, [change.dial]: within(change.value, 0, 1) } };
    case 'mixer':
      return { ...song, mixer: { ...song.mixer, [change.dial]: within(change.value, 0, 1) } };
    case 'makeRoom':
      return { ...song, mixer: { ...song.mixer, isMakingRoom: change.on, kick: song.kick } };
    case 'kick':
      return { ...song, kick: change.part, mixer: { ...song.mixer, kick: change.part } };
    case 'easy':
      return { ...song, easy: change.easy };
    case 'tempo':
      return { ...song, tempo: within(change.tempo, 40, 240) };
  }
};
/** The pads of a new deck that have a kick. */
const KICKS = [1, 2];
/** The kick that somebody chose, or else the first that plays in the beat. */
const withKick = (song: Song): Song => {
  const played = KICKS.find((pad) => song.steps[pad]?.some((note) => note !== null));
  return { ...song, kick: song.mixer.kick ?? played ?? 1 };
};
/** An older song with the settings of now. */
const withSettingsOf = (song: Song, { tempo, effects, easy, mix, mixer }: Song): Song =>
  withKick({
    ...song,
    tempo,
    effects,
    easy,
    mix: { ...song.mix, levels: mix.levels },
    mixer: { ...mixer, off: song.mixer.off },
  });
/** What stays as it is leaves nothing to undo. */
const isSame = (song: Song, next: Song) => JSON.stringify(song) === JSON.stringify(next);
const isForUndo = (song: Song, next: Song, change: Change) =>
  !isSetting(change) &&
  !(change.kind === 'arrange' && change.how.kind === 'open') &&
  !isSame(song, next);

/** The nearest step, or half of the way to it. The loop goes round. */
const pulled = (song: Song, { layer, pull }: Extract<Change, { kind: 'pull' }>): Song => {
  const beats = { quarter: 1, eighth: 2, sixteenth: 4, thirtySecond: 8 }[pull.grid.length];
  const step = (TICKS_IN_BAR / 4 / beats) * (pull.grid.triplet ? 2 / 3 : 1);
  const moved = (at: number) => {
    const nearest = Math.floor((at + step / 2) / step) * step;
    const to = at + Math.trunc(((nearest - at) * pull.howFar) / 100);
    return to % (song.bars * TICKS_IN_BAR);
  };
  const layers = song.layers.map((one, at) =>
    at === layer
      ? { ...one, notes: one.notes.map((note) => ({ ...note, at: moved(note.at) })) }
      : one,
  );
  return { ...song, layers };
};

const written = (
  song: Song,
  change: Exclude<
    Change,
    | Setting
    | LayerChange
    | LevelChange
    | SweepChange
    | StripChange
    | { kind: 'swing' | 'pull' | 'step' | 'hit' | 'voice' }
  >,
): Song => {
  switch (change.kind) {
    case 'note':
      return withNote(song, change.how);
    case 'notes':
      return withSpan(song, change.how);
    case 'arrange':
      return arranged(song, change.how);
    case 'clear':
      return { ...song, swing: 0, steps: emptySteps(), between: [], special: [], layers: [] };
    case 'output':
      return sent(song, change);
    case 'bars': {
      const bars = within(change.bars, 1, 8);
      const sections = song.sections.map((it, at) => (at === song.open ? { ...it, bars } : it));
      return { ...song, bars, sections };
    }
    // Not needed by any test. No page does these.
    default:
      return song;
  }
};
const withBars = (song: Song, bars: number): Song => {
  const next = written(song, { kind: 'bars', bars });
  return { ...next, longestMove: longestMove(next) };
};

const LONGEST = 8;
const hasMusic = (song: Song) =>
  song.layers.some((layer) => !isEmpty({ ...layer, muted: false })) ||
  song.steps.some((_, part) => beatOf(song, part).length > 0);
/** Whether a note would not be heard any more in a loop of so many bars. */
const isCutBy = (song: Song, bars: number) =>
  song.layers.some(({ notes, bars: own }) => {
    const round = Math.min(own ?? song.bars, song.bars) * TICKS_IN_BAR;
    return notes.some(({ at }) => at >= bars * TICKS_IN_BAR && at < round);
  });
const isCut = (song: Song, change: Change) => change.kind === 'bars' && isCutBy(song, change.bars);

const altered = (song: Song, change: Exclude<Change, Setting>): Song => {
  if (isLayerChange(change)) return { ...song, layers: layersAfter(song, change) };
  if (change.kind === 'swing') return { ...song, swing: within(change.amount, 0, 1) };
  if (change.kind === 'sweep') return swept(song, change);
  if (change.kind === 'voice') return voiced(song, change);
  if (change.kind === 'pull') return pulled(song, change);
  if (change.kind === 'step' || change.kind === 'hit') return withNote(song, change);
  if (isStripChange(change)) return stripped(song, change);
  return isLevelChange(change) ? levelled(song, change) : written(song, change);
};
/** A change to the song, as far as these tests need it. The real rules are tested in Rust. */
const changed = (song: Song, change: Exclude<Change, Setting>): Song => {
  const next = altered(song, change);
  return { ...next, layers: next.layers.map(withVoice), longestMove: longestMove(next) };
};

export const SAVED = 'song-1766000000';

const JOBS: Midi['jobs'] = [
  { id: 'volume', name: 'Volume', isPress: false },
  { id: 'fade', name: 'Crossfader', isPress: false },
  { id: 'hold', name: 'Sustain', isPress: true },
  { id: 'play', name: 'Play', isPress: true },
];
const isSameHandle = (a: Handle, b: Handle | null) =>
  !b || (a.device === b.device && a.kind === b.kind && a.number === b.number);

/** What the knobs do for a sample. */
const SAMPLER = {
  name: 'Sample',
  about: 'A recording, or a piece of one.',
  switchId: null,
  dials: (
    [
      ['Start', 'At its beginning', 'At its end'],
      ['End', 'At its beginning', 'At its end'],
      ['Comes back to', 'Start', 'End'],
      ['Fades out', 'Quickly', 'Slowly'],
    ] as const
  ).map(([name, ...ends]) => ({ name, ends: [...ends] as [string, string], choices: [] })),
};

/** A song that undo goes back to, and whether somebody had said by then how long the loop is. */
type Before = {
  readonly song: Song;
  readonly isPicked: boolean;
  /** When the change was for the sound of a pad or the keys too. */
  readonly parts?: readonly Part[] | undefined;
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
  let before: readonly Before[] = [];
  /** Somebody said how long the loop is, so no recording does. */
  let isPicked = false;
  /** How it was before the first recording, which says how long the loop is. */
  let first: { readonly bars: number; readonly before: readonly Before[] } | null = null;
  /** How long that is by now. */
  let grown = 1;
  const endFirst = (bars: number) => {
    if (!first) return;
    const ended = (it: Song) => ({
      ...withBars(it, hasMusic(it) || !first ? bars : first.bars),
      grows: false,
    });
    const since = before.map((it) => ({ ...it, song: ended(it.song) }));
    before = [...first.before, ...since];
    song = { ...ended(song), canUndo: before.length > 0 };
    first = null;
  };
  const record = (on: boolean) => {
    if (!on) {
      endFirst(grown);
      return song;
    }
    grown = 1;
    if (isPicked || hasMusic(song) || song.order.length > 0) return song;
    first = { bars: song.bars, before };
    before = [];
    song = { ...withBars(song, LONGEST), grows: true, canUndo: false };
    return song;
  };
  let saved: ReadonlyMap<string, Song | null> = new Map(names.map((name) => [name, null]));
  let listeners: Listeners | undefined;
  let keysPart = PIANO;
  let clip: readonly Note[] = [];
  let noted: readonly ClickNote[] = [];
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
  let beforeLive: { readonly song: Song; readonly before: readonly Before[] } | null = null;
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
  let midi: Midi = { jobs: JOBS, assigned: [], learning: null, bend: 2 };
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
  const waysIn = ({ layers, mixer }: Song) => [
    ...partsNow().map(({ strip }) => strip?.through),
    ...layers.map(({ strip }) => strip.through),
    mixer.through,
  ];
  /** Goes on with a song that undo can take back. */
  const change = (wanted: Song, wasPicked = isPicked, parts?: readonly Part[]) => {
    const points =
      wanted.layers.length < song.layers.length
        ? pointsUsed(wanted.rigs, waysIn(wanted))
        : wanted.points;
    const next = { ...wanted, points, layers: wanted.layers.map(withSplits) };
    if (isSame(song, next)) return Promise.resolve(song);
    before = [...before, { song, isPicked: wasPicked, parts }];
    song = { ...withKick(next), canUndo: true };
    return Promise.resolve(song);
  };
  const addLayer = (layer: Layer) => {
    void change({ ...song, layers: [...song.layers, layer] });
    tell('song', song);
  };
  const {
    calls: sampler,
    parts: partsNow,
    setPart,
    setKept,
  } = createFakeSampler({
    parts: start.parts ?? PARTS,
    song: () => song,
    setSong: (next) => {
      song = next;
    },
  });
  const play = (event: DeckEvent) => {
    const isKey = 'part' in event && event.part === PIANO;
    const isNote = event.kind === 'noteOn' || event.kind === 'noteOff';
    tell('live', isKey && isNote ? { ...event, part: keysPart } : event);
    if (event.kind === 'noteOn' && isKey) tell('key', event.note);
    if (event.kind === 'strip') {
      const { dial, value } = event;
      setPart(event.part, (part) => ({
        ...part,
        strip: { ...NO_STRIP, ...part.strip, [dial]: within(value, 0, 1) },
      }));
      tell('parts', [...partsNow()]);
    }
  };
  /** Another side in Groups puts pads and keys back in the middle. */
  const placeAnew = (how: Change) => {
    if (how.kind !== 'output' || how.source.kind === 'layer' || how.source.kind === 'theremin')
      return;
    const { kind } = how.source;
    if (song.mix[kind].speakers === how.output.speakers) return;
    const { place } = NO_STRIP;
    [...partsNow()].forEach(({ strip }, part) => {
      const isTheirs = (part === PIANO) === (kind === 'keys');
      if (!isTheirs || !strip || strip.place === place) return;
      play({ kind: 'strip', part, dial: 'place', value: place });
    });
  };
  /** The window has to hear of the sounds that are not as they were. */
  const tellParts = (old: readonly Part[]) => {
    partsNow().forEach((to, part) => {
      if (JSON.stringify(old[part]) !== JSON.stringify(to))
        tell('live', { kind: 'part', part, to });
    });
    tell('parts', [...partsNow()]);
  };
  const setWay = (sent: Sent, through: Through | undefined) => {
    const going = <Of extends { through?: Through }>(of: Of): Of => {
      const next = { ...of };
      delete next.through;
      return through ? { ...next, through } : next;
    };
    const strip = (of: Part | Layer) => going({ ...NO_STRIP, ...of.strip });
    if (sent.kind === 'part') {
      const old = [...partsNow()];
      setPart(sent.part, (part) => {
        const next = { ...part, strip: strip(part) };
        // The deck does not write down a strip that does nothing.
        if (JSON.stringify(next.strip) !== JSON.stringify(NO_STRIP)) return next;
        const bare: Part = { ...part };
        delete bare.strip;
        return bare;
      });
      tellParts(old);
    }
    if (sent.kind === 'song') song = { ...song, mixer: going(song.mixer) };
    if (sent.kind !== 'layer') return;
    const layers = song.layers.map((one, at) =>
      at === sent.layer ? { ...one, strip: strip(one) } : one,
    );
    song = { ...song, layers };
  };
  const wayOf = (sent: Sent) => {
    if (sent.kind === 'part') return partsNow()[sent.part]?.strip?.through;
    return sent.kind === 'layer' ? song.layers[sent.layer]?.strip.through : song.mixer.through;
  };
  const changeEffects = ({ what, how }: Extract<Change, { kind: 'effects' }>) => {
    const old = wayOf(what);
    const done = withEffects(song, old, how, waysIn(song));
    if (!done)
      return Promise.reject(
        new Error(
          'there is no room for that. First take out a layer, or an effect of this or another sound',
        ),
      );
    const { song: next, way } = done;
    const isMoved = old?.rig !== way?.rig;
    if (isSame(song, next) && !isMoved) return Promise.resolve(song);
    void change(next, isPicked, isMoved ? [...partsNow()] : undefined);
    if (isMoved) setWay(what, way);
    return Promise.resolve(song);
  };
  const save = () => {
    saved = new Map([...saved, [SAVED, song]]);
    return SAVED;
  };
  const everything = (): Everything => ({
    sounds: SOUNDS,
    sampler: SAMPLER,
    groups: GROUPS,
    rack: RACK,
    switches: [...SWITCHES],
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
    /** Everything that was written down about what somebody used. */
    noted: () => noted,
    /** What the panel says when one of its buttons is only tapped. */
    tapButton: (button: string) => {
      tell('control', { kind: 'press', button });
      tell('control', { kind: 'release', button });
    },
    /** What is on the list of kept sounds. */
    setKept,
    /** The recording comes to this bar. */
    recordsUntil: (bar: number) => {
      grown = bar;
    },
    /** Goes on with this song. */
    start: (next: Song) => {
      before = [];
      isPicked = !hasMusic(next) && next.bars !== EMPTY.bars;
      first = null;
      song = next;
      tell('song', song);
    },
    /** What the recorder does when something was played into the loop. */
    addLayer: () => {
      addLayer({ ...NEW_LAYER, sounds: ['Organ'] });
    },
    putLayer: addLayer,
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
    bend: vi.fn((notes: number) => {
      changeMidi({ bend: Math.min(Math.max(notes, 1), 12) });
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
    synthsUsed: vi.fn<Deck['synthsUsed']>(() => Promise.resolve([])),
    keyboards: vi.fn(() => Promise.resolve<readonly string[]>([])),
    play: vi.fn(play),
    keysPlay: vi.fn((part: number) => {
      keysPart = part;
    }),
    playOnce: vi.fn<Deck['playOnce']>((event) => {
      play(event);
    }),
    repeat: vi.fn<Deck['repeat']>(),
    nextWords: vi.fn<Deck['nextWords']>(),
    pullRecorded: vi.fn<Deck['pullRecorded']>(),
    click: vi.fn<Deck['click']>(),
    edit: vi.fn((how: Change) =>
      unless(takesAway(how) || isCut(song, how) ? whyLocked() : undefined, () => {
        if (how.kind === 'effects') return changeEffects(how);
        const wasPicked = isPicked;
        if (how.kind === 'bars') {
          isPicked = true;
          endFirst(song.bars);
        }
        const next = isSetting(how) ? withSetting(song, how) : changed(song, how);
        placeAnew(how);
        if (isForUndo(song, next, how)) return change(next, wasPicked);
        song = withKick(next);
        return song;
      }),
    ),
    solo: vi.fn<Deck['solo']>(),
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
      isPicked = last?.isPicked ?? isPicked;
      song = last
        ? withSettingsOf({ ...last.song, canUndo: before.length > 0 }, song)
        : { ...song, canUndo: false };
      if (last?.parts) {
        const old = [...partsNow()];
        last.parts.forEach((part, at) => {
          setPart(at, () => part);
        });
        tellParts(old);
      }
      return Promise.resolve({ parts: [...partsNow()], song });
    }),
    record: vi.fn<Deck['record']>((on) => unless(on ? whyLocked() : undefined, () => record(on))),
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
    exportSound: vi.fn(() => Promise.resolve(save())),
    layersApart: vi.fn<Deck['layersApart']>(() =>
      Promise.resolve([
        ...song.layers.map((layer, at) => ({
          name: `${String(at + 1)} ${layerName(layer)}`,
          isOff: layer.muted,
        })),
        { name: 'Beat', isOff: song.beat.muted },
      ]),
    ),
    exportApart: vi.fn<Deck['exportApart']>(() =>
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
    noteClicks: vi.fn<Deck['noteClicks']>((notes) => {
      noted = [...noted, ...notes];
      return Promise.resolve(true);
    }),
    clickNotes: vi.fn(() =>
      Promise.resolve({ path: '/music/click-notes.jsonl', bytes: noted.length * 100 }),
    ),
    throwClickNotes: vi.fn(() =>
      unless(whyLocked(), () => {
        noted = [];
        return null;
      }),
    ),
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
      isPicked = !hasMusic(song) && song.bars !== EMPTY.bars;
      return Promise.resolve(everything());
    }),
    begin: vi.fn<Deck['begin']>(() =>
      unless(whyNotLeaving(), () => {
        const old = song.layers.length > 0 || hasMusic(song) ? save() : null;
        const next = {
          ...song,
          steps: emptySteps(),
          between: [],
          special: [],
          layers: [],
          canUndo: false,
        };
        song = isPicked ? next : withBars(next, EMPTY.bars);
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
