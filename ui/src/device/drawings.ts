import { thickness } from './fit';
import { type Area, CASE, FRONT, ITEMS, type Item } from './measurements';

const GAP = 0.3;
/** How thin the front is where it covers the border of the screen, and how far its edge slopes. */
const COVER = 1.2;
const SLOPE = 0.8;
const PAPER = { width: 279.4, height: 215.9 } as const;
const RULER = 100;

const list = (...numbers: readonly number[]) => `[${numbers.map((x) => x.toFixed(2)).join(', ')}]`;

const outline = ({ shape, width, height, depth }: Item, gap = 0) => {
  const size = [width + 2 * gap, height + 2 * gap] as const;
  return shape === 'round'
    ? `translate(${list(size[0] / 2, size[1] / 2, 0)}) cylinder(d = ${size[0].toFixed(2)}, h = ${depth.toFixed(2)});`
    : `cube(${list(...size, depth)});`;
};
const solid = (item: Item) =>
  `translate(${list(item.x, item.y, item.z + CASE.wall)}) ${outline(item)} // ${item.name}`;
const block = ({ x, y, width, height }: Area, around: number, z: number, depth: number) =>
  `translate(${list(x - around, y - around, z)}) cube(${list(width + 2 * around, height + 2 * around, depth)});`;
/** A hole for the part that shows, with a sloping edge, and room behind the front for the rest. */
const covered = (item: Item, window: Area) =>
  [
    `hull() { ${block(window, SLOPE, -0.01, 0.01)} ${block(window, 0, SLOPE, 0.01)} }`,
    block(window, 0, 0, CASE.wall),
    `${block(item, GAP, COVER, CASE.wall)} // ${item.name}`,
  ].join('\n    ');
const open = (item: Item) =>
  `translate(${list(item.x - GAP, item.y - GAP, -1)}) ${outline({ ...item, depth: CASE.wall + 2 }, GAP)} // ${item.name}`;
const hole = (item: Item) => (item.window ? covered(item, item.window) : open(item));

/** The case and everything in it, for OpenSCAD. `show` picks "all", "front" or "back". */
export const caseModel = () => {
  const thick = thickness(ITEMS);
  const shown = ITEMS.filter(({ opening }) => opening === 'front');
  const hidden = ITEMS.filter(({ opening }) => opening === 'none');
  return `// Made by \`pnpm case\` from ui/src/device/measurements.ts. Change that file, not this one.
// Millimetres. z = 0 is the outside of the front.
show = "all";
$fn = 48;

module rounded(size, r) {
  translate([r, r, 0]) linear_extrude(size[2]) offset(r) square([size[0] - 2 * r, size[1] - 2 * r]);
}
module front() {
  difference() {
    rounded(${list(CASE.width, CASE.height, CASE.wall)}, ${String(CASE.corner)});
    ${shown.map(hole).join('\n    ')}
  }
}
module back() {
  difference() {
    translate([0, 0, ${CASE.wall.toFixed(2)}]) rounded(${list(CASE.width, CASE.height, thick - CASE.wall)}, ${String(CASE.corner)});
    translate(${list(CASE.wall, CASE.wall, 0)}) rounded(${list(CASE.width - 2 * CASE.wall, CASE.height - 2 * CASE.wall, thick - CASE.wall)}, ${String(CASE.corner - CASE.wall)});
  }
}
module shown_parts() {
  ${shown.map((item) => solid({ ...item, z: item.z - CASE.wall + (item.window ? COVER : 0) })).join('\n  ')}
}
module hidden_parts() {
  ${hidden.map(solid).join('\n  ')}
}

if (show != "back") color("#3a3642") front();
if (show == "back") back();
if (show == "all") {
  color("#ff9d5c") shown_parts();
  color("#5c9dff") hidden_parts();
  %back();
}
`;
};

const drawn = ({ name, shape, window, ...whole }: Item) => {
  const { x, y, width, height } = window ?? whole;
  const middle = { x: x + width / 2, y: y + height / 2 };
  const edge =
    shape === 'round'
      ? `<circle cx="${String(middle.x)}" cy="${String(middle.y)}" r="${String(width / 2)}"/>`
      : `<rect x="${String(x)}" y="${String(y)}" width="${String(width)}" height="${String(height)}" rx="1.5"/>`;
  const text = name.replace(/^(Key|Pad|Knob) /, '');
  return `${edge}<text x="${String(middle.x)}" y="${String(middle.y + 1)}">${text}</text>`;
};

const dashed = ({ x, y, width, height }: Area) =>
  `<rect class="covered" x="${String(x)}" y="${String(y)}" width="${String(width)}" height="${String(height)}"/>`;

/** The front at its real size on a sheet of Letter paper, with a ruler to check the printer. */
export const paper = () => {
  const left = (PAPER.width - CASE.width) / 2;
  return `<!doctype html>
<meta charset="utf-8" />
<title>Synth deck, real size</title>
<style>
  @page { size: ${String(PAPER.width)}mm ${String(PAPER.height)}mm; margin: 0; }
  body { margin: 0; }
  svg { display: block; width: ${String(PAPER.width)}mm; height: ${String(PAPER.height)}mm; }
  rect, circle, path { fill: none; stroke: #000; stroke-width: 0.3; }
  .covered { stroke-dasharray: 2 1; }
  text { font: 2.6px sans-serif; text-anchor: middle; }
  .note { font-size: 4px; text-anchor: start; }
</style>
<svg viewBox="0 0 ${String(PAPER.width)} ${String(PAPER.height)}">
  <g transform="translate(${left.toFixed(2)} 12)">
    <rect width="${String(CASE.width)}" height="${String(CASE.height)}" rx="${String(CASE.corner)}"/>
    ${FRONT.map(drawn).join('\n    ')}
    ${FRONT.filter(({ window }) => window)
      .map(dashed)
      .join('\n    ')}
    <path d="M0 ${String(CASE.height + 12)}v6m0-3h${String(RULER)}m0-3v6"/>
    <text class="note" x="0" y="${String(CASE.height + 25)}">This line is ${String(RULER / 10)} cm. If it is not, print again at 100% ("actual size").</text>
    <text class="note" x="0" y="${String(CASE.height + 31)}">Real thickness: about ${(thickness(ITEMS) / 10).toFixed(1)} cm. The dashed line is the border of the screen, which the front covers.</text>
  </g>
</svg>
`;
};
