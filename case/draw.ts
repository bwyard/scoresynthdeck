import { mkdir, writeFile } from 'node:fs/promises';
import { DECKS } from '../ui/src/device/decks';
import { collisions, deepest, stickingOut } from '../ui/src/device/fit';
import { measured } from '../ui/src/device/measured';
import { CASE } from '../ui/src/device/measurements';
import { caseModel } from '../ui/src/device/model';
import { paper } from '../ui/src/device/paper';
import { PLANS } from '../ui/src/device/designs';
import * as device from '../ui/src/device/plan';

const OUT = new URL('./out/', import.meta.url);

const nameOf = ({ id, deck }: device.Plan) => `deck-${String(deck.panel.inches)}-${id}`;
/** For case/picture.py, which makes pictures in Blender. */
const forPictures = (plan: device.Plan) => ({
  ...plan.deck,
  wall: CASE.wall,
  thickness: plan.thickness,
  inside: plan.parts,
  sockets: plan.sockets,
  posts: plan.posts,
  feet: plan.feet,
  foot: device.FOOT,
  wires: plan.wires,
  ports: plan.ports,
  portDepth: device.PORT_DEPTH,
  soundHoles: plan.soundHoles,
  nuts: plan.nuts,
  modules: plan.modules,
  edgeSlots: device.slotsOf(device.EDGE_SLOTS),
});
const filesOf = (plan: device.Plan) => ({
  [`${nameOf(plan)}.scad`]: caseModel(plan),
  [`${nameOf(plan)}.json`]: JSON.stringify(forPictures(plan), null, 2),
  [`${nameOf(plan)}-measured.html`]: measured(plan),
});
const files = {
  ...Object.fromEntries(PLANS.flatMap((plan) => Object.entries(filesOf(plan)))),
  ...Object.fromEntries(
    DECKS.map((size) => [`real-size-${String(size.panel.inches)}.html`, paper(size)]),
  ),
};

await mkdir(OUT, { recursive: true });
await Promise.all(Object.entries(files).map(([file, text]) => writeFile(new URL(file, OUT), text)));
console.log(
  PLANS.map(({ id, deck, items, thickness }) => ({
    id,
    case: [deck.width, deck.height, thickness].map((size) => size.toFixed(1)).join(' x '),
    thickestBecauseOf: deepest(items).name,
    stickingOut: stickingOut(items, deck),
    collisions: collisions(items),
  })),
);
