import { type Area, CASE, type Item } from './measurements';
import { depthOf, FOOT, type Plan, type Port, PORT_DEPTH } from './plan';

/** Tabloid, on its side. It can be printed smaller: the numbers are what counts. */
const SHEET = { width: 431.8, height: 279.4 } as const;

const say = (size: number) => String(Math.round(size * 10) / 10);
const at = (size: number) => size.toFixed(2);
const text = (x: number, y: number, words: string, kind = 'words') =>
  `<text class="${kind}" x="${at(x)}" y="${at(y)}">${words}</text>`;
const box = ({ x, y, width, height }: Area, kind = 'edge', corner = 1) =>
  `<rect class="${kind}" x="${at(x)}" y="${at(y)}" width="${at(width)}" height="${at(height)}" rx="${String(corner)}"/>`;
const ring = (x: number, y: number, size: number, kind = 'edge') =>
  `<circle class="${kind}" cx="${at(x)}" cy="${at(y)}" r="${at(size / 2)}"/>`;

const TICK = 1.6;
/** Too short for its number, which then stands higher when the one before it is short too. */
const SHORT = 8;
/** Sizes in a row, from place to place, on a line at `y`. */
const across = (places: readonly number[], y: number) =>
  places
    .slice(1)
    .map((to, index) => {
      const from = places[index] ?? 0;
      const ticks = [from, to].map((x) => `M${at(x)} ${at(y - TICK)}v${at(2 * TICK)}`).join('');
      const lift = to - from < SHORT && index % 2 ? 4 : 1;
      return `<path class="thin" d="M${at(from)} ${at(y)}H${at(to)}${ticks}"/>${text((from + to) / 2, y - lift, say(to - from), 'size')}`;
    })
    .join('\n');
/** The same from top to bottom, on a line at `x`. It is read from the right. */
const down = (places: readonly number[], x: number, length: number) =>
  `<g transform="translate(${at(x)} ${at(length)}) rotate(-90)">${across(
    places.map((place) => length - place).toReversed(),
    0,
  )}</g>`;

const shown = (item: Item) => item.window ?? item;
const middleOf = ({ x, y, width, height }: Area) => [x + width / 2, y + height / 2] as const;
/** These lie right below another part, so their names stand lower. */
const LOWER: readonly string[] = ['Heat sink', 'USB hub', 'Insulation'];
const wordsAt = (item: Item) => {
  const [x, y] = middleOf(item);
  return [x, LOWER.includes(item.name) ? y + 11 : y] as const;
};
const label = (item: Item) => {
  const [x, y] = wordsAt(item);
  return text(x, y + 1, item.name.replace(/^(Key|Pad|Knob|Screw) /, ''), 'name');
};
const drawn = (item: Item, kind = 'edge') =>
  item.shape === 'round' ? ring(...middleOf(item), item.width, kind) : box(shown(item), kind);
const inOrder = (places: readonly number[]) =>
  [...new Set(places.map((place) => Math.round(place * 100) / 100))].toSorted((a, b) => a - b);
const columns = (items: readonly Item[]) => inOrder(items.map((item) => middleOf(item)[0]));
const rows = (items: readonly Item[]) => inOrder(items.map((item) => middleOf(item)[1]));

const outsideOf = ({ deck: { width, height } }: Plan) =>
  box({ x: 0, y: 0, width, height }, 'case', CASE.corner);

const front = (plan: Plan) => {
  const { deck, soundHoles } = plan;
  const { width, height } = deck;
  const { glass, pads, knobs, keys, buttons, arrows, sliders, scroll } = deck;
  const pressed = [...buttons, ...(scroll ? [scroll] : [])];
  const lowest = Math.max(...keys.map(({ y }) => y));
  const upright = sliders.filter((slider) => slider.height > slider.width);
  const sides = [glass.x, glass.x + glass.width];
  const ends = [glass.y, glass.y + glass.height];
  return [
    outsideOf(plan),
    ...deck.front.map((item) => drawn(item)),
    ...sliders.map((item) => box(item, 'dashed')),
    ...deck.front.filter(({ window }) => !window).map(label),
    ...sliders.map((item) => text(middleOf(item)[0], item.y - 1.5, item.name, 'name')),
    ...soundHoles.map((hole) => ring(hole.x, hole.y, hole.across)),
    text(...middleOf(glass), `Hole for the screen: ${say(glass.width)} x ${say(glass.height)}`),
    across([0, width], -17),
    across([0, ...sides, ...columns([...pressed, ...arrows]), width], -8),
    across(
      [0, ...columns([...knobs, ...sliders.slice(0, 1)]), ...columns(upright), width],
      height + 9,
    ),
    across([0, ...columns(keys.filter(({ y }) => y === lowest)), width], height + 18),
    down([0, height], -21, height),
    down([0, ...ends, ...rows([...knobs, ...keys]), height], -11, height),
    down([0, ...rows(pressed), ...rows(pads), ...rows(upright), height], width + 13, height),
  ].join('\n');
};

/** Where somebody sees it who looks at that edge. From behind, the left of the deck is on the right, and from the right its back is. */
const seenAt = ({ deck }: Plan, { edge: side, at: place }: Pick<Port, 'edge' | 'at'>) => {
  if (side === 'left' || side === 'front') return place;
  return (side === 'back' ? deck.width : deck.height) - place;
};
type Plate = NonNullable<Port['plate']>;
const plateAt = (x: number, y: number, { width: wide, height: high, screws }: Plate, way: number) =>
  [
    box({ x: x - wide / 2, y: y - high / 2, width: wide, height: high }, 'dashed'),
    ...[-0.5, 0.5].map((side) => ring(x + way * side * screws[0], y + side * screws[1], 3.4)),
  ].join('');
const socket = (plan: Plan, port: Port) => {
  const [x, y, [wide, high]] = [seenAt(plan, port), depthOf(port) + CASE.wall, port.opening];
  const { screws = 0, plate } = port;
  const mirrored = port.edge === 'left' ? 1 : -1;
  return [
    port.isRound
      ? ring(x, y, wide)
      : box({ x: x - wide / 2, y: y - high / 2, width: wide, height: high }),
    ...(plate ? [plateAt(x, y, plate, mirrored)] : []),
    ...(screws ? [-1, 1].map((side) => ring(x + (side * screws) / 2, y, 3.4)) : []),
    text(x, plan.thickness + 5, port.name, 'name'),
  ].join('');
};
const air = ({ deck, thickness, edgeSlots }: Plan) => {
  const slots = edgeSlots.map((slot) => ({
    ...slot,
    x: deck.width - slot.x - slot.width,
    y: CASE.wall + PORT_DEPTH - slot.height / 2,
  }));
  const xs = slots.map(({ x }) => x);
  const middle = (Math.min(...xs) + Math.max(...slots.map((slot) => slot.x + slot.width))) / 2;
  return [...slots.map((slot) => box(slot)), text(middle, thickness + 5, 'Air', 'name')].join('');
};
const edge = (plan: Plan, side: Port['edge'], length: number) => {
  const { thickness } = plan;
  const ports = plan.ports.filter((port) => port.edge === side);
  const nuts = plan.nuts.filter((nut) => nut.edge === side);
  const middle = PORT_DEPTH + CASE.wall;
  return [
    box({ x: 0, y: 0, width: length, height: thickness }, 'case', 1.2),
    `<path class="thin" d="M0 ${String(CASE.wall)}H${at(length)}"/>`,
    side === 'back' ? air(plan) : '',
    ...ports.map((port) => socket(plan, port)),
    ...nuts.map((nut) => ring(seenAt(plan, nut), middle, 4)),
    across([0, ...inOrder([...ports, ...nuts].map((item) => seenAt(plan, item))), length], -5),
    down(
      [0, ...inOrder([middle, ...ports.map((port) => depthOf(port) + CASE.wall)]), thickness],
      -7,
      thickness,
    ),
    down([0, thickness], -15, thickness),
  ].join('\n');
};

const inside = (plan: Plan) => {
  const { deck, parts, posts } = plan;
  const { width, height } = deck;
  const nuts: readonly Item[] = plan.nuts;
  const rooms = plan.inside.filter((item) => ![...posts, ...nuts].includes(item));
  const large = rooms.filter((item) => parts.includes(item) && item.height > 34);
  const { wall, corner } = CASE;
  const walls = { x: wall, y: wall, width: width - 2 * wall, height: height - 2 * wall };
  return [
    outsideOf(plan),
    box(walls, 'thin', corner - wall),
    ...rooms.map((item) => drawn(item, parts.includes(item) ? 'part' : 'room')),
    ...[...posts, ...nuts].map((item) => drawn(item, 'post')),
    box(deck.screen, 'dashed'),
    text(105, 121, 'The screen lies above this', 'name'),
    ...[...rooms, ...posts].map(label),
    ...large.map((item) => {
      const [x, y] = wordsAt(item);
      return text(x, y + 5, [item.width, item.height, item.depth].map(say).join(' x '), 'name');
    }),
    across([0, width], -8),
    across([0, ...columns(posts), width], height + 9),
    down([0, height], width + 23, height),
    down([0, ...rows(posts), height], width + 13, height),
  ].join('\n');
};

const COLUMNS = [0, 34, 122, 146, 246] as const;
const row = (cells: readonly string[], y: number, kind = 'cell') =>
  cells.map((cell, column) => text(COLUMNS[column] ?? 0, y, cell, kind)).join('');
const holeOf = ({ opening, isRound, screws, nuts, plate }: Port) =>
  [
    isRound ? `round, ${say(opening[0])}` : opening.map(say).join(' x '),
    ...(screws ? [`screws ${say(screws)} apart`] : []),
    ...(plate ? [`plate ${say(plate.width)} x ${say(plate.height)}`] : []),
    ...(nuts ? [`nuts ${say(nuts)} apart`] : []),
  ].join(', ');
const table = ({ ports }: Plan) =>
  [
    row(['Socket', 'For', 'Edge', 'Hole', 'Room behind the wall'], 0, 'cell strong'),
    ...ports.map((port, index) =>
      row(
        [port.name, port.use, port.edge, holeOf(port), port.room.map(say).join(' x ')],
        (index + 1) * 8,
      ),
    ),
  ].join('\n');

type Drawing = readonly [x: number, y: number, title: string, body: string];
const notesOf = ({ deck: { width, height }, thickness }: Plan) => [
  `Millimetres. The case is ${say(width)} x ${say(height)} x ${say(thickness)}, of aluminium, its walls are ${say(CASE.wall)}. Below it are rubber feet of ${say(FOOT.height)}. Distances go to the middle of each part.`,
  'The screen, the sliders, the Pico and the speakers have the sizes their makers give. All others are guesses until the real parts are here.',
];
const sheet = (plan: Plan, name: string, drawings: readonly Drawing[]) =>
  `<svg viewBox="0 0 ${String(SHEET.width)} ${String(SHEET.height)}">
${text(14, 14, `Synth deck, ${String(plan.deck.panel.inches)} inch screen. ${plan.title}: ${name}`, 'heading')}
${notesOf(plan)
  .map((note, index) => text(14, SHEET.height - 12 + index * 5, note, 'cell'))
  .join('\n')}
${drawings
  .map(
    ([x, y, title, body]) =>
      `<g transform="translate(${String(x)} ${String(y)})">${text(0, -25, title, 'title')}${body}</g>`,
  )
  .join('\n')}
</svg>`;

/** The case with all its measurements, on four sheets. */
export const measured = (plan: Plan) => `<!doctype html>
<meta charset="utf-8" />
<title>Synth deck, measurements</title>
<style>
  @page { size: ${String(SHEET.width)}mm ${String(SHEET.height)}mm; margin: 0; }
  body { margin: 0; }
  svg { display: block; width: ${String(SHEET.width)}mm; height: ${String(SHEET.height)}mm; break-after: page; }
  rect, circle, path { fill: none; stroke: #222; stroke-width: 0.3; }
  .case { stroke-width: 0.6; }
  .thin { stroke: #2463a8; stroke-width: 0.18; }
  .dashed { stroke-dasharray: 2 1; stroke: #777; }
  .part { fill: #dcebd9; }
  .room { fill: #e3e9f7; }
  .post { fill: #f2d9c4; }
  text { font-family: sans-serif; font-size: 3.6px; text-anchor: middle; fill: #222; }
  .size { font-size: 2.7px; fill: #2463a8; }
  .name { font-size: 2.6px; }
  .cell { font-size: 3.4px; text-anchor: start; }
  .title { font-size: 4.4px; text-anchor: start; }
  .heading { font-size: 6px; text-anchor: start; }
  .strong, .title, .heading { font-weight: bold; }
</style>
${sheet(plan, 'the front', [[70, 52, 'From above', front(plan)]])}
${sheet(plan, 'the edges', [
  [70, 52, 'The back edge, seen from behind. The front is up', edge(plan, 'back', plan.deck.width)],
  [70, 126, 'The front edge, as the player sees it', edge(plan, 'front', plan.deck.width)],
  [
    24,
    200,
    'The left edge. The back of the deck is on the left',
    edge(plan, 'left', plan.deck.height),
  ],
  [
    232,
    200,
    'The right edge. The back of the deck is on the right',
    edge(plan, 'right', plan.deck.height),
  ],
])}
${sheet(plan, 'the sockets', [[24, 52, 'All sockets', table(plan)]])}
${sheet(plan, 'inside', [[56, 52, 'From above, without the front', inside(plan)]])}
`;
