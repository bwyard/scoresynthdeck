import type { DeckSize } from './decks';
import type { Area, Item } from './measurements';

/** Letter. */
const PAPER = { long: 279.4, short: 215.9 } as const;
/** A home printer leaves this much of every edge white. */
const WHITE = 6;
const TOP = 12;
/** How far each of two sheets goes past the line where they are joined. */
const PAST = 10;
const RULER = 100;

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

type Sheet = Pick<Area, 'width' | 'height'> & {
  /** What of the front is on this sheet. */
  readonly from: number;
  readonly to: number;
};
/** One sheet, or two to join when the deck is wider than the paper. */
const sheets = (width: number): readonly Sheet[] => {
  if (width + 2 * WHITE <= PAPER.long)
    return [{ width: PAPER.long, height: PAPER.short, from: 0, to: width }];
  const [middle, sheet] = [width / 2, { width: PAPER.short, height: PAPER.long }];
  return [
    { ...sheet, from: 0, to: middle + PAST },
    { ...sheet, from: middle - PAST, to: width },
  ];
};

/** The front at its real size on Letter paper, with a ruler to check the printer. */
export const paper = (deck: DeckSize) => {
  const { width, height, corner, front } = deck;
  const pages = sheets(width);
  const [first] = pages;
  const isJoined = pages.length > 1;
  const join = `<path class="covered" d="M${String(width / 2)} -5v${String(height + 10)}"/>`;
  const drawing = `<g id="front">
    <rect width="${String(width)}" height="${String(height)}" rx="${String(corner)}"/>
    ${front.map(drawn).join('\n    ')}
    ${front
      .filter(({ window }) => window)
      .map(dashed)
      .join('\n    ')}
    ${isJoined ? join : ''}
  </g>`;
  const notes = [
    `This line is ${String(RULER / 10)} cm. If it is not, print again at 100% ("actual size").`,
    'The dashed line around the screen and the sliders is what the front covers.',
    ...(isJoined
      ? ['Cut one sheet at the dashed line in the middle and lay it on the other.']
      : []),
  ];
  const page = (sheet: Sheet, at: number) => {
    const left = (sheet.width - (sheet.to - sheet.from)) / 2 - sheet.from;
    return `<svg viewBox="0 0 ${String(sheet.width)} ${String(sheet.height)}">
  <clipPath id="sheet${String(at)}"><rect x="${String(sheet.from - 1)}" y="-6" width="${String(sheet.to - sheet.from + 2)}" height="${String(height + 12)}"/></clipPath>
  <g transform="translate(${left.toFixed(2)} ${String(TOP)})">
    <g clip-path="url(#sheet${String(at)})">${at === 0 ? drawing : '<use href="#front"/>'}</g>
    <path d="M${String(sheet.from + 2)} ${String(height + 12)}v6m0-3h${String(RULER)}m0-3v6"/>
    ${notes.map((note, line) => `<text class="note" x="${String(sheet.from + 2)}" y="${String(height + 25 + line * 6)}">${note}</text>`).join('\n    ')}
  </g>
</svg>`;
  };
  return `<!doctype html>
<meta charset="utf-8" />
<title>Synth deck with a screen of ${String(deck.panel.inches)} inch, real size</title>
<style>
  @page { size: ${String(first?.width)}mm ${String(first?.height)}mm; margin: 0; }
  body { margin: 0; }
  svg { display: block; width: ${String(first?.width)}mm; height: ${String(first?.height)}mm; break-after: page; }
  rect, circle, path { fill: none; stroke: #000; stroke-width: 0.3; }
  .covered { stroke-dasharray: 2 1; }
  text { font: 2.6px sans-serif; text-anchor: middle; }
  .note { font-size: 4px; text-anchor: start; }
</style>
${pages.map(page).join('\n')}
`;
};
