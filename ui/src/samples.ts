import type { Side } from './session.svelte';
import { savedAt } from './song';
import type { Cut } from './types/Cut';
import type { Part } from './types/Part';
import type { Play } from './types/Play';
import type { Sample } from './types/Sample';

/** The number of the sound that plays a sample. The engine has the same. */
export const SAMPLE = 255;

/** Every page that is about samples. */
export const SAMPLE_PAGES: readonly Side[] = ['files', 'record', 'sample', 'stops', 'kits', 'chop'];

export const WAYS: readonly { readonly play: Play; readonly name: string }[] = [
  { play: 'once', name: 'Plays once' },
  { play: 'held', name: 'While held' },
  { play: 'round', name: 'Goes round' },
  { play: 'toggle', name: 'Round until hit again' },
];

/** How a part plays its sample, if it plays one. */
export const cutOf = (part: Part | undefined): Cut | undefined =>
  part?.sound === SAMPLE ? part.sample : undefined;

/** A pad plays the key at which the sample is as it was recorded, unless it was tuned. */
export const withCut = (part: Part, next: Partial<Cut>): Part =>
  part.sample ? { ...part, sample: { ...part.sample, ...next } } : part;

/** What a sample is called for the part that plays it: with the number of its piece, and whether it is there. */
export const sampleName = (part: Part | undefined, samples: readonly Sample[]) => {
  const cut = cutOf(part);
  if (!cut) return undefined;
  const sample = samples.find(({ id }) => id === cut.id);
  const piece = cut.piece > 0 ? ` ${String(cut.piece)}` : '';
  return `${sample?.name ?? 'Sample'}${piece}${sample?.isMissing ? ' (missing)' : ''}`;
};

const SONG = /^song-\d+\.wav$/;
const MICROPHONE = /^microphone-(\d+)\.wav$/;
const MILLISECONDS = 1000;

export const baseName = (name: string) => name.replace(/\.(wav|mp3|flac|aif[fc]?)$/i, '');

/** The recordings of the app itself have a time as their name. */
export const friendly = (name: string) => {
  if (SONG.test(name)) return `Song ${savedAt(baseName(name))}`;
  const at = MICROPHONE.exec(name)?.[1];
  return at === undefined
    ? name
    : `Microphone ${savedAt(`song-${String(Number(at) / MILLISECONDS)}`)}`;
};

const KILO = 1000;
/** How large a file is, in the words that people know. */
export const sizeText = (bytes: number) =>
  bytes < KILO * KILO
    ? `${String(Math.max(Math.round(bytes / KILO), 1))} KB`
    : `${(bytes / KILO / KILO).toFixed(1)} MB`;

const MINUTE = 60;
/** 0.35 s, 12.4 s or 2:05. */
export const secondsText = (seconds: number) => {
  if (seconds >= MINUTE) {
    const rest = String(Math.floor(seconds % MINUTE)).padStart(2, '0');
    return `${String(Math.floor(seconds / MINUTE))}:${rest}`;
  }
  return `${seconds.toFixed(seconds < 10 ? 2 : 1)} s`;
};

/** Whether hitting this pad ends that one. */
export const isStopped = (part: Part | undefined, pad: number) =>
  ((part?.stops ?? 0) & (1 << (pad - 1))) !== 0;
