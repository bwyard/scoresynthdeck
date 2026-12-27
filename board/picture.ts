import { BLOCKS, HOLES, MARKS, SIZE } from './converter';
import { type Item, onBoard, roomOf } from './item';
import type { Box } from './parts';

/** The picture of docs/audio-board-why.md: every part with its name and contact 1, in the colour of its group. */
const SCALE = 10;
const EDGE = 2;
const LIST = 47;
const [WIDE, HIGH] = [SIZE.width + 2 * EDGE + LIST, SIZE.height + 2 * EDGE];
const at = (x: number, y: number) =>
  [(x + SIZE.width / 2 + EDGE) * SCALE, (SIZE.height / 2 + EDGE - y) * SCALE] as const;
const n = (value: number) => String(Math.round(value * 10) / 10);
const safe = (words: string) => words.replaceAll('&', '&amp;').replaceAll('<', '&lt;');

/** Neighbours in the list are far from each other in colour. */
const hueOf = (i: number) => (i * 137) % 360;
const pale = (i: number) => `hsl(${String(hueOf(i))} 75% 86%)`;
const dark = (i: number) => `hsl(${String(hueOf(i))} 80% 27%)`;

type Shape = Readonly<{ fill: string; line: string; thick: number }>;
const rectangle = ([l, b, r, t]: Box, { fill, line, thick }: Shape) => {
  const [x, y] = at(l, t);
  return `<rect x="${n(x)}" y="${n(y)}" width="${n((r - l) * SCALE)}" height="${n((t - b) * SCALE)}" rx="2" fill="${fill}" stroke="${line}" stroke-width="${String(thick)}"/>`;
};
const circle = (x: number, y: number, radius: number, fill: string) => {
  const [cx, cy] = at(x, y);
  return `<circle cx="${n(cx)}" cy="${n(cy)}" r="${n(radius * SCALE)}" fill="${fill}"/>`;
};
type Words = Readonly<{
  size: number;
  colour: string;
  turn?: boolean;
  anchor?: 'start' | 'middle';
}>;
const write = (words: string, [x, y]: readonly [number, number], look: Words) => {
  const { size, colour, turn = false, anchor = 'middle' } = look;
  const [px, py] = at(x, y);
  const turned = turn ? ` transform="rotate(-90 ${n(px)} ${n(py)})"` : '';
  return `<text x="${n(px)}" y="${n(py)}" font-size="${n(size * SCALE)}" fill="${colour}" text-anchor="${anchor}" dominant-baseline="central"${turned}>${safe(words)}</text>`;
};

const nameSize = (name: string, long: number, short: number) =>
  Math.min(short * 0.72, long / (name.length * 0.66), 2.4);
/** Only a large chip has room for its number too. */
const isLarge = ({ name, part }: Item) => /^[UX]/.test(name) && part.pins.length > 13;
const wordsOf = (item: Item) => {
  const { name, part, says = '' } = item;
  if (name.startsWith('TP')) return says;
  if (name.startsWith('J')) return `${name} ${says}`;
  return isLarge(item) ? `${name} ${part.number}` : name;
};
const drawPart = (item: Item, i: number) => {
  const box = roomOf(item);
  const [l, b, r, t] = box;
  const [w, h] = [r - l, t - b];
  const isTurned = h > w;
  const words = wordsOf(item);
  const [, x, y] = item.part.pads[0] ?? ['1', 0, 0, 0, 0];
  const [px, py] = onBoard(item.at, [x, y]);
  const isShown = item.part.isPolar === true || item.part.pins.length > 2;
  return [
    rectangle(box, { fill: pale(i), line: dark(i), thick: 1 }),
    ...(isShown ? [circle(px, py, 0.3, '#c00')] : []),
    write(words, [(l + r) / 2, (b + t) / 2], {
      ...{ size: nameSize(words, Math.max(w, h), Math.min(w, h)), colour: '#111', turn: isTurned },
    }),
  ].join('');
};

const TITLE = `The converter board from above, ${String(SIZE.width)} x ${String(SIZE.height)} mm`;
export const GROUPS = Object.keys(BLOCKS);
const biggest = (items: readonly Item[]) =>
  items
    .map(roomOf)
    .toSorted((a, b) => (b[2] - b[0]) * (b[3] - b[1]) - (a[2] - a[0]) * (a[3] - a[1]))[0];
/** The number of the group sits at the corner of its largest part. */
const badge = (items: readonly Item[], i: number) => {
  const [l, , , t] = biggest(items) ?? [0, 0, 0, 0];
  return [
    circle(l - 0.3, t + 0.3, 1.25, dark(i)),
    write(String(i + 1), [l - 0.3, t + 0.3], { size: 1.6, colour: '#fff' }),
  ].join('');
};
const inList = (name: string, i: number) => {
  const [x, y] = [SIZE.width / 2 + 5, SIZE.height / 2 - 6 - i * 3.7];
  return [
    circle(x, y, 1.4, dark(i)),
    write(String(i + 1), [x, y], { size: 1.7, colour: '#fff' }),
    write(name, [x + 2.6, y], { size: 2.1, colour: dark(i), anchor: 'start' }),
  ].join('');
};
export const picture = () => {
  const [w, h] = [SIZE.width / 2, SIZE.height / 2];
  const groups = Object.values(BLOCKS) as readonly (readonly Item[])[];
  const holes = [-1, 1].flatMap((a) => [-1, 1].map((b) => [a * HOLES.x, b * HOLES.y] as const));
  const notes = ['Red dot: contact 1', 'Black: screw holes, M2.5', 'Orange: marks for the machine'];
  return [
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${n(WIDE * SCALE)} ${n(HIGH * SCALE)}" font-family="sans-serif">`,
    `<title>${TITLE}</title>`,
    '<rect width="100%" height="100%" fill="#fff"/>',
    rectangle([-w, -h, w, h], { fill: '#f4f7f4', line: '#222', thick: 3 }),
    ...groups.flatMap((items, i) => items.map((item) => drawPart(item, i))),
    ...holes.map(([x, y]) => circle(x, y, HOLES.diameter / 2, '#111')),
    ...MARKS.map(([x, y]) => circle(x, y, 0.8, '#e08000')),
    ...groups.map(badge),
    write('Groups', [w + 3.6, h - 1.5], { size: 2.6, colour: '#111', anchor: 'start' }),
    ...GROUPS.map(inList),
    ...notes.map((note, i) =>
      write(note, [w + 3.6, -h + 7 - i * 2.8], { size: 1.8, colour: '#111', anchor: 'start' }),
    ),
    '</svg>',
    '',
  ].join('\n');
};
