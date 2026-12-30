import { type Area, DRAWN_WIDTH } from './device/measurements';

/** Puts something at its place on the case. */
export type Placer = (area: Area) => string;

/** From millimetres to a style. `scale` is how many pixels a millimetre has. */
export const placer =
  (scale: number): Placer =>
  ({ x, y, width, height }) => {
    const [left, top, wide, high] = [x, y, width, height].map((it) => `${String(it * scale)}px`);
    return `position: absolute; box-sizing: border-box; left: ${left ?? ''}; top: ${top ?? ''}; width: ${wide ?? ''}; height: ${high ?? ''}`;
  };

/** A part of a whole, from 0 to 1, for a style. */
export const percent = (part: number) => `${String(part * 100)}%`;

/** The same place for something that lies down, and is then turned up around its middle. */
export const lying = ({ x, y, width, height }: Area): Area => ({
  x: x + (width - height) / 2,
  y: y + (height - width) / 2,
  width: height,
  height: width,
});

/** How large a deck is drawn: as large as fits in the window, but never too small for a finger. */
export const scaleFor = (
  deck: Pick<Area, 'width' | 'height'>,
  room: Pick<Area, 'width' | 'height'>,
  least = 0,
) => Math.max(least, Math.min(room.width / deck.width, room.height / deck.height));

type Size = Pick<Area, 'width' | 'height'>;
/** On a picture with fewer pixels than this, words would be too small to read. */
const READABLE = 560;
/** How large the screen is drawn on a computer. In a small window it is drawn as for a small screen. */
export const drawnFor = (drawn: Size, pixels: number): Size => {
  const width = pixels < READABLE ? Math.min(DRAWN_WIDTH.small, drawn.width) : drawn.width;
  return { width, height: (drawn.height * width) / drawn.width };
};
