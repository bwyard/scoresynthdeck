import { type Area, CASE, type Item } from './measurements';
import {
  BOTTOM_SLOTS,
  EDGE_SLOTS,
  depthOf,
  HOOK,
  type Nut,
  type Plan,
  type Port,
  PORT_DEPTH,
  slotsOf,
} from './plan';

/** Between a part and the edge of its hole. */
const GAP = 0.3;
/** How thin the front is where it covers a part, such as the border of the screen, and how far its edge slopes. */
const COVER = 1.2;
const SLOPE = 0.8;
/** For screws of 3 mm: through the back, into a brass nut that is melted into the post. */
const SCREW = { through: 3.4, head: 6.5, headDepth: 1.5, nut: 4, nutDepth: 8 } as const;
/** A little past a surface, so that nothing thin is left. */
const PAST = 1;

const list = (...numbers: readonly number[]) => `[${numbers.map((x) => x.toFixed(2)).join(', ')}]`;
const lines = (all: readonly string[]) => all.join('\n    ');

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
const pin = ([x, y]: readonly [number, number], z: number, across: number, depth: number) =>
  `translate(${list(x, y, z)}) cylinder(d = ${across.toFixed(2)}, h = ${depth.toFixed(2)});`;

/** A hole for the part that shows, with a sloping edge, and room behind the front for the rest. */
const covered = (item: Item, window: Area) =>
  lines([
    `hull() { ${block(window, SLOPE, -0.01, 0.01)} ${block(window, 0, SLOPE, 0.01)} }`,
    block(window, 0, 0, CASE.wall),
    `${block(item, GAP, COVER, CASE.wall)} // ${item.name}`,
  ]);
const open = (item: Item) =>
  `translate(${list(item.x - GAP, item.y - GAP, -1)}) ${outline({ ...item, depth: CASE.wall + 2 }, GAP)} // ${item.name}`;
const hole = (item: Item) => (item.window ? covered(item, item.window) : open(item));

const middleOf = ({ x, y, width, height }: Area) => [x + width / 2, y + height / 2] as const;

const post = (item: Item) => {
  const nut = item.depth - SCREW.nutDepth + CASE.wall;
  return `difference() { ${outlineAt(item)} ${pin(middleOf(item), nut, SCREW.nut, SCREW.nutDepth + PAST)} } // ${item.name}`;
};
const outlineAt = (item: Item) =>
  `translate(${list(item.x, item.y, item.z + CASE.wall)}) ${outline(item)}`;

/** Bends in behind the wall and goes into a slot of it. */
const hook = (at: number) => {
  const { width, z, height } = HOOK;
  const [x, wall] = [at - width / 2, CASE.wall];
  return lines([
    block({ x, y: wall + GAP, width, height: 1.7 }, 0, wall, z + height),
    block({ x, y: wall - 1.3, width, height: 3 + GAP }, 0, wall + z, height),
  ]);
};
const hookSlot = (at: number) => {
  const { width, z, height } = HOOK;
  const slot = { x: at - width / 2 - GAP, y: CASE.wall - 1.6, width: width + 2 * GAP };
  return block({ ...slot, height: 1.6 + PAST }, 0, CASE.wall + z - GAP, height + 2 * GAP);
};

/** A hole through an edge. The shape is drawn as if the edge lay flat. */
const throughEdge = (
  { deck }: Plan,
  { edge }: Pick<Port, 'edge'>,
  shape: string,
  deep: number = CASE.wall + PAST,
) => {
  const extruded = `linear_extrude(${(deep + PAST).toFixed(2)}) ${shape}`;
  if (edge === 'back') return `translate(${list(0, deep, 0)}) rotate([90, 0, 0]) ${extruded}`;
  if (edge === 'front')
    return `translate(${list(0, deck.height + PAST, 0)}) rotate([90, 0, 0]) ${extruded}`;
  const x = edge === 'left' ? -PAST : deck.width - deep;
  return `translate(${list(x, 0, 0)}) rotate([90, 0, 90]) ${extruded}`;
};
const nutHole = (plan: Plan, { edge, at }: Nut) =>
  throughEdge(
    plan,
    { edge },
    `translate(${list(at, PORT_DEPTH + CASE.wall)}) circle(d = ${SCREW.nut.toFixed(2)});`,
    SCREW.nutDepth,
  );
const socket = (plan: Plan, port: Port) => {
  const { name, at, opening, isRound, screws, plate } = port;
  const z = depthOf(port) + CASE.wall;
  const main = isRound
    ? `translate(${list(at, z)}) circle(d = ${opening[0].toFixed(2)});`
    : `translate(${list(at, z)}) square(${list(...opening)}, center = true);`;
  const beside = screws
    ? [-1, 1].map((side) => `translate(${list(at + (side * screws) / 2, z)}) circle(d = 3.4);`)
    : [];
  const corners = plate
    ? [-0.5, 0.5].map((side) => {
        const [across, down] = plate.screws;
        return `translate(${list(at + side * across, z + side * down)}) circle(d = 3.4);`;
      })
    : [];
  return `${lines([main, ...beside, ...corners].map((shape) => throughEdge(plan, port, shape)))} // ${name}`;
};
const screwHole = ({ thickness }: Plan, item: Item) => {
  const [x, y] = middleOf(item);
  const through = pin([x, y], thickness - CASE.wall - PAST, SCREW.through, CASE.wall + 2 * PAST);
  return `${through} ${pin([x, y], thickness - SCREW.headDepth, SCREW.head, SCREW.headDepth + PAST)}`;
};
const airHolesOf = ({ thickness }: Plan) => [
  ...slotsOf(EDGE_SLOTS).map(({ x, width, height }) =>
    block(
      { x, y: -PAST, width, height: CASE.wall + 2 * PAST },
      0,
      CASE.wall + PORT_DEPTH - height / 2,
      height,
    ),
  ),
  ...slotsOf(BOTTOM_SLOTS).map((slot) =>
    block(slot, 0, thickness - CASE.wall - PAST, CASE.wall + 2 * PAST),
  ),
];

/** Goes a little into the wall, so that both are one piece. */
const nutBlock = (item: Item) => block(item, 0.5, item.z + CASE.wall, item.depth);

/** The case and everything in it, for OpenSCAD. `show` picks "all", "front" or "back". */
export const caseModel = (plan: Plan) => {
  const { deck, thickness, posts, nuts, hooks, ports } = plan;
  const { width, height, front } = deck;
  const soundHoles = plan.soundHoles.map(({ x, y, across }) =>
    pin([x, y], -PAST, across, CASE.wall + 2 * PAST),
  );
  const { wall, corner } = CASE;
  const printed: readonly Item[] = [...posts, ...nuts];
  const parts = plan.inside.filter((item) => !printed.includes(item));
  return `// The deck with a screen of ${String(deck.panel.inches)} inch.
// Made by \`pnpm case\` from ui/src/device. Change the sizes there, not here.
// Millimetres. z = 0 is the outside of the front.
show = "all";
$fn = 32;

module rounded(size, r) {
  translate([r, r, 0]) linear_extrude(size[2]) offset(r) square([size[0] - 2 * r, size[1] - 2 * r]);
}
module front() {
  difference() {
    rounded(${list(width, height, wall)}, ${String(corner)});
    ${lines(front.map(hole))}
    ${lines(soundHoles)}
  }
  ${lines([...posts.map(post), ...hooks.map(hook)])}
}
module back() {
  difference() {
    union() {
      difference() {
        translate([0, 0, ${wall.toFixed(2)}]) rounded(${list(width, height, thickness - wall)}, ${String(corner)});
        translate(${list(wall, wall, 0)}) rounded(${list(width - 2 * wall, height - 2 * wall, thickness - wall)}, ${String(corner - wall)});
      }
      ${lines(nuts.map(nutBlock))}
    }
    ${lines([...nuts.map((nut) => nutHole(plan, nut)), ...ports.map((port) => socket(plan, port)), ...airHolesOf(plan), ...hooks.map(hookSlot), ...posts.map((item) => screwHole(plan, item))])}
  }
}
module shown_parts() {
  ${front.map((item) => solid({ ...item, z: item.z - wall + (item.window ? COVER : 0) })).join('\n  ')}
}
module hidden_parts() {
  ${parts.map(solid).join('\n  ')}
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
