import { mkdir, writeFile } from 'node:fs/promises';
import { caseModel, paper } from '../ui/src/device/drawings';
import { collisions, deepest, stickingOut, thickness } from '../ui/src/device/fit';
import { ITEMS } from '../ui/src/device/measurements';

const OUT = new URL('./out/', import.meta.url);
const FILES = { 'deck.scad': caseModel(), 'paper.html': paper() };

await mkdir(OUT, { recursive: true });
await Promise.all(Object.entries(FILES).map(([name, text]) => writeFile(new URL(name, OUT), text)));
console.log({
  thickness: thickness(ITEMS),
  thickestBecauseOf: deepest(ITEMS).name,
  stickingOut: stickingOut(ITEMS),
  collisions: collisions(ITEMS),
});
