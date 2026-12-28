import { vi } from 'vitest';
import type { Deck } from '../deck';
import { STILL } from '../movement';
import { PIANO } from '../parts';
import { cutOf, SAMPLE } from '../samples';
import { PLAIN } from '../shape';
import type { Folder } from '../types/Folder';
import type { KeptSound } from '../types/KeptSound';
import type { OwnSample } from '../types/OwnSample';
import type { Part } from '../types/Part';
import type { Song } from '../types/Song';

type Around = {
  readonly parts: readonly Part[];
  readonly song: () => Song;
  readonly setSong: (song: Song) => void;
};

const ROOT = 60;
const SECONDS = 2;
const FIRST_RECORDING = 100;
type Between = readonly [from: number, to: number];
const ALL: Between = [0, 1];
/** Where the sound is in every pretend recording. */
const BETWEEN: Between = [0.25, 0.75];
const FOLDERS: Readonly<Record<string, Folder>> = {
  '/songs': {
    name: 'songs',
    path: '/songs',
    up: '/',
    entries: [
      { isFile: false, name: 'samples', path: '/songs/samples', bytes: 0 },
      { isFile: true, name: 'microphone-1766000000123.wav', path: '/songs/mic', bytes: 384_000 },
    ],
    more: 0,
    others: 0,
  },
  '/music': {
    name: 'music',
    path: '/music',
    up: '/',
    entries: [
      { isFile: true, name: 'Rain drop.wav', path: '/music/rain', bytes: 1_500_000 },
      { isFile: true, name: 'Bell.mp3', path: '/music/bell', bytes: 240_000 },
      { isFile: true, name: 'broken.wav', path: '/music/broken', bytes: 12 },
    ],
    more: 0,
    others: 2,
  },
};

/** The part of a pretend deck that has samples and kits. The real rules are tested in Rust. */
export const createFakeSampler = ({ parts: first, song, setSong }: Around) => {
  let parts = first;
  let own: readonly OwnSample[] = [{ id: 7, name: 'Door' }];
  let kits: Readonly<Record<string, readonly Part[]>> = { 'First kit': first.slice(1) };

  let mine: readonly KeptSound[] = [];
  const dressed = () => Promise.resolve({ parts: [...parts], song: song() });
  const wear = (changes: readonly (readonly [number, Part])[]) => {
    parts = changes.reduce((all, [at, part]) => all.with(at, part), parts);
    const used = new Set(parts.flatMap((part) => cutOf(part)?.id ?? []));
    const known = new Map(song().samples.map((sample) => [sample.id, sample]));
    const samples = own
      .filter(({ id }) => used.has(id))
      .map(
        (sample) =>
          known.get(sample.id) ?? {
            ...sample,
            seconds: SECONDS,
            isMissing: false,
            isChanged: false,
          },
      );
    setSong({ ...song(), samples, canUndo: true });
    return dressed();
  };
  /** Dressing a pad does not look for a sample in the folder. */
  const isInSong = (part: Part) => {
    const id = cutOf(part)?.id;
    return id === undefined || song().samples.some((sample) => sample.id === id);
  };
  const use = (id: number, at: number, [from, to] = ALL) => {
    const before = parts[at];
    if (!before) throw new Error('no such part');
    return wear([
      [
        at,
        {
          ...before,
          sound: SAMPLE,
          knobs: [from, to, 0, 0.2],
          note: ROOT,
          shape: PLAIN,
          movement: STILL,
          sample: {
            id,
            root: ROOT,
            fine: 0,
            play: at === PIANO ? 'held' : 'once',
            backwards: false,
            piece: 0,
          },
          stops: at === PIANO ? 0 : 1 << (at - 1),
        },
      ],
    ]);
  };

  let recordingFor: number | undefined;
  let recordings = 0;

  const calls = {
    recordSample: vi.fn<Deck['recordSample']>((part) => {
      recordingFor = part;
      return Promise.resolve(null);
    }),
    finishSample: vi.fn<Deck['finishSample']>(async () => {
      if (recordingFor === undefined) return null;
      const part = recordingFor;
      recordingFor = undefined;
      recordings += 1;
      const name = `Recording ${String(recordings)}`;
      const id = FIRST_RECORDING + recordings;
      own = [...own, { id, name }];
      return { part, name, dressed: await use(id, part, BETWEEN), problem: null };
    }),
    begins: vi.fn<Deck['begins']>(() =>
      Promise.resolve([
        { name: 'Recordings of this deck', path: '/songs' },
        { name: 'Music', path: '/music' },
      ]),
    ),
    folder: vi.fn<Deck['folder']>((path) => {
      const folder = FOLDERS[path];
      return folder ? Promise.resolve(folder) : Promise.reject(new Error('it is gone'));
    }),
    tryFile: vi.fn<Deck['tryFile']>((path) =>
      path === '/music/broken'
        ? Promise.reject(new Error('this is no WAV, MP3, FLAC or AIFF file, or it is damaged'))
        : Promise.resolve({ seconds: SECONDS, outline: [[-0.5, 0.5]] }),
    ),
    useFile: vi.fn<Deck['useFile']>((_, name, part) => {
      own = [...own, { id: 8, name }];
      return use(8, part);
    }),
    own: vi.fn<Deck['own']>(() => Promise.resolve(own)),
    useSample: vi.fn<Deck['useSample']>((id, part) => use(id, part)),
    nameSample: vi.fn<Deck['nameSample']>((id, name) => {
      own = own.map((sample) => (sample.id === id ? { ...sample, name } : sample));
      const samples = song().samples.map((it) => (it.id === id ? { ...it, name } : it));
      setSong({ ...song(), samples });
      return dressed();
    }),
    hideSample: vi.fn<Deck['hideSample']>((id) => {
      own = own.filter((sample) => sample.id !== id);
      return Promise.resolve(null);
    }),
    keepSettings: vi.fn<Deck['keepSettings']>(() => Promise.resolve(null)),
    outline: vi.fn<Deck['outline']>(() =>
      Promise.resolve([
        [-0.5, 0.5],
        [-0.1, 0.1],
      ]),
    ),
    hits: vi.fn<Deck['hits']>(() => Promise.resolve([0, 0.25, 0.5])),
    dress: vi.fn<Deck['dress']>((changes) =>
      changes.every(([, part]) => isInSong(part))
        ? wear(changes)
        : Promise.reject(new Error('the song does not have this sample')),
    ),
    hearAs: vi.fn<Deck['hearAs']>(),
    kits: vi.fn<Deck['kits']>(() => Promise.resolve(Object.keys(kits))),
    keepKit: vi.fn<Deck['keepKit']>((name) => {
      kits = { ...kits, [name]: parts.slice(1) };
      return Promise.resolve(name);
    }),
    openKit: vi.fn<Deck['openKit']>(async (name) => {
      const pads = kits[name] ?? [];
      return [await wear(pads.map((part, at) => [at + 1, part])), null];
    }),
    hideKit: vi.fn<Deck['hideKit']>((name) => {
      kits = Object.fromEntries(Object.entries(kits).filter(([kit]) => kit !== name));
      return Promise.resolve(null);
    }),
    keepSound: vi.fn<Deck['keepSound']>((at, name) => {
      const part = parts[at] ?? null;
      const kept = { id: Math.max(1, ...mine.map(({ id }) => id)) + 1, name, part, problem: null };
      mine = [...mine, kept];
      return Promise.resolve(kept);
    }),
    keptSounds: vi.fn<Deck['keptSounds']>(() => Promise.resolve(mine)),
    useSound: vi.fn<Deck['useSound']>((id, at) => {
      const part = mine.find((kept) => kept.id === id)?.part;
      return part
        ? wear([[at, part]])
        : Promise.reject(new Error('that sound is not there any more'));
    }),
    nameSound: vi.fn<Deck['nameSound']>((id, name) => {
      mine = mine.map((kept) => (kept.id === id ? { ...kept, name } : kept));
      const kept = mine.find((one) => one.id === id);
      return kept ? Promise.resolve(kept) : Promise.reject(new Error('it is gone'));
    }),
    throwSound: vi.fn<Deck['throwSound']>((id) => {
      mine = mine.filter((kept) => kept.id !== id);
      return Promise.resolve(null);
    }),
  } satisfies Partial<Deck>;
  return {
    calls,
    parts: () => parts,
    setPart: (at: number, change: (part: Part) => Part) => {
      parts = parts.map((part, n) => (n === at ? change(part) : part));
    },
    setKept: (next: readonly KeptSound[]) => {
      mine = next;
    },
  };
};
