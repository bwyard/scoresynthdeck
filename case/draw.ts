import { mkdir, writeFile } from 'node:fs/promises';
import { DECKS } from '../ui/src/device/decks';
import { collisions, deepest, stickingOut } from '../ui/src/device/fit';
import { measured } from '../ui/src/device/measured';
import { CASE } from '../ui/src/device/measurements';
import { caseModel } from '../ui/src/device/model';
import { paper } from '../ui/src/device/paper';
import * as plan from '../ui/src/device/plan';

const OUT = new URL('./out/', import.meta.url);

const { deck, items, thickness } = plan.PLAN;
const name = `deck-${String(deck.panel.inches)}`;
/** For case/picture.py, which makes pictures in Blender. */
const forPictures = {
  ...deck,
  wall: CASE.wall,
  thickness,
  inside: plan.PARTS,
  sockets: plan.PLAN.inside.filter(({ name }) => plan.PORTS.some((port) => port.name === name)),
  posts: plan.POSTS,
  feet: plan.FEET,
  foot: plan.FOOT,
  wires: plan.WIRES,
  ports: plan.PORTS,
  portDepth: plan.PORT_DEPTH,
  soundHoles: plan.SOUND_HOLES,
  nuts: plan.NUTS,
  modules: plan.MODULES,
  edgeSlots: plan.slotsOf(plan.EDGE_SLOTS),
};
const files = {
  [`${name}.scad`]: caseModel(),
  [`${name}.json`]: JSON.stringify(forPictures, null, 2),
  [`${name}-measured.html`]: measured(),
  ...Object.fromEntries(
    DECKS.map((size) => [`real-size-${String(size.panel.inches)}.html`, paper(size)]),
  ),
};

await mkdir(OUT, { recursive: true });
await Promise.all(Object.entries(files).map(([file, text]) => writeFile(new URL(file, OUT), text)));
console.log({
  case: [deck.width, deck.height, thickness].map((size) => size.toFixed(1)).join(' x '),
  thickestBecauseOf: deepest(items).name,
  stickingOut: stickingOut(items, deck),
  collisions: collisions(items),
});
