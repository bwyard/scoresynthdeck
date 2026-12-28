import { isSame, type Place, type Shelf } from './ready';
import { cutOf } from './samples';
import { isSameShape } from './shape';
import { stripOf } from './strip';
import type { Cut } from './types/Cut';
import type { KeptSound } from './types/KeptSound';
import type { Movement } from './types/Movement';
import type { Part } from './types/Part';
import type { Strip } from './types/Strip';

/** How far a knob may be from its place and still be the same sound. */
const CLOSE = 0.002;

const MOVEMENT: readonly (keyof Movement)[] = ['what', 'amount', 'speed', 'kind'];
const CUT: readonly (keyof Cut)[] = ['id', 'root', 'fine', 'play', 'backwards'];

const STRIP: readonly (keyof Strip)[] = ['place', 'echo', 'reverb'];

const isSameStrip = (a: Strip, b: Strip) => STRIP.every((dial) => a[dial] === b[dial]);
const isSameMovement = (a: Movement, b: Movement) => MOVEMENT.every((dial) => a[dial] === b[dial]);
const isSameCut = (a: Cut | undefined, b: Cut | undefined) =>
  CUT.every((setting) => a?.[setting] === b?.[setting]);

/** Whether two parts sound the same, apart from how loud they are and which note a pad has. */
export const isSameSound = (a: Part, b: Part) =>
  a.sound === b.sound &&
  a.knobs.every((value, at) => Math.abs(value - (b.knobs[at] ?? 0)) < CLOSE) &&
  isSameShape(a.shape, b.shape) &&
  isSameMovement(a.movement, b.movement) &&
  isSameStrip(stripOf(a), stripOf(b)) &&
  isSameCut(cutOf(a), cutOf(b));

/** The kept sound in a place, as far as it is there and can be used. */
export const keptAt = ({ mine = [] }: Shelf, place: Place | undefined): KeptSound | undefined =>
  place?.list === 'mine'
    ? mine.find(({ id, problem }) => id === place.at && problem === null)
    : undefined;

/** Whether a part can still be called after this kept sound. Another synth or sample is another sound. */
export const isMadeOf = (kept: KeptSound | undefined, part: Part | undefined) =>
  kept?.part?.sound === part?.sound && cutOf(kept?.part ?? undefined)?.id === cutOf(part)?.id;

/** The kept sound that a part plays exactly. A song does not say where its sounds came from. */
export const placeInMine = ({ mine = [] }: Shelf, part: Part): Place | undefined => {
  const same = mine.find(
    (kept) => kept.problem === null && kept.part && isSameSound(kept.part, part),
  );
  return same && { list: 'mine', at: same.id };
};

/** What a part played before it got a kept sound, and where that came from. */
export type Before = { readonly part: Part; readonly place: Place | undefined };

/** Where the sound of a part was picked. After Undo that is where it was before. */
export const pickedNow = (
  shelf: Shelf,
  part: Part | undefined,
  picked: Place | undefined,
  before: Before | undefined,
): Place | undefined => {
  if (picked?.list !== 'mine' || !part) return picked;
  if (before && !isSame(before.place, picked) && isSameSound(before.part, part))
    return before.place;
  return isMadeOf(keptAt(shelf, picked), part) ? picked : undefined;
};
