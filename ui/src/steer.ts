import { inRange } from './notes';

/** The arrows and OK of the deck, which move over its screen without touching it. */
export const ARROWS = ['up', 'left', 'ok', 'right', 'down'] as const;
export type Arrow = (typeof ARROWS)[number];
export const isArrow = (name: string): name is Arrow => ARROWS.some((arrow) => arrow === name);

type Place = Pick<DOMRect, 'left' | 'top' | 'width' | 'height'>;
type Way = readonly [x: number, y: number];

const WAYS: Readonly<Record<Exclude<Arrow, 'ok'>, Way>> = {
  up: [0, -1],
  down: [0, 1],
  left: [-1, 0],
  right: [1, 0],
};
/** Something straight ahead is better than something closer to the side. */
const ASIDE = 3;

const middle = ({ left, top, width, height }: Place) =>
  [left + width / 2, top + height / 2] as const;

const effort = (from: Place, to: Place, [x, y]: Way) => {
  const [fromX, fromY] = middle(from);
  const [toX, toY] = middle(to);
  const ahead = (toX - fromX) * x + (toY - fromY) * y;
  const aside = Math.abs((toX - fromX) * y) + Math.abs((toY - fromY) * x);
  return ahead > 1 ? ahead + aside * ASIDE : Infinity;
};

/** Which place is next in a direction, if there is one. */
export const nextPlace = (from: Place, places: readonly Place[], way: Way) => {
  const efforts = places.map((place) => effort(from, place, way));
  const least = Math.min(...efforts);
  return least < Infinity ? efforts.indexOf(least) : undefined;
};

const changed = (element: HTMLElement, event: 'input' | 'change') => {
  element.dispatchEvent(new Event(event, { bubbles: true }));
};

/** Changes a slider or a list by one place. Says whether it was one. */
const adjust = (element: Element | null, by: number) => {
  if (element instanceof HTMLInputElement && element.type === 'range') {
    const next = element.valueAsNumber + by * Number(element.step || 1);
    element.valueAsNumber = inRange(next, Number(element.min), Number(element.max));
    changed(element, 'input');
    return true;
  }
  if (element instanceof HTMLSelectElement) {
    const next = element.selectedIndex + by;
    if (next >= 0 && next < element.options.length) {
      element.selectedIndex = next;
      changed(element, 'change');
    }
    return true;
  }
  return false;
};

const READ_BY = 60;
/** Moves the text beside a menu, when it is longer than its place. Says whether it could go on. */
const read = (screen: HTMLElement, current: HTMLElement, by: number) => {
  const text = current.closest('[data-scrolls]') && screen.querySelector('[data-reads]');
  if (!text) return false;
  const before = text.scrollTop;
  text.scrollTop = before + by * READ_BY;
  return text.scrollTop !== before;
};

/** A list shows what is chosen, also when a knob or a pad chose it. */
export const comeIntoView = (element: HTMLElement) => {
  element.scrollIntoView({ block: 'nearest' });
};

/** Whether it can be seen, or is in the list somebody already moves through. */
const isInReach = (element: HTMLElement, current: HTMLElement) => {
  const list = element.closest('[data-scrolls]');
  if (!list || list.contains(current)) return true;
  // Coming back to such a list never chooses something else in it.
  const chosen = list.querySelector('[data-chosen]');
  if (chosen) return element === chosen;
  const { top, bottom } = list.getBoundingClientRect();
  const [, y] = middle(element.getBoundingClientRect());
  return top <= y && y <= bottom;
};

const TOUCHED = 'button:not(:disabled), input, select';

/** Moves over everything in `screen` that can be touched, or presses it. */
export const steer = (screen: HTMLElement, arrow: Arrow) => {
  const all = [...screen.querySelectorAll<HTMLElement>(TOUCHED)];
  const current = all.find((element) => element === document.activeElement);
  if (!current) {
    screen.querySelector<HTMLElement>('[aria-current]')?.focus();
    return;
  }
  if (arrow === 'ok') {
    current.click();
    return;
  }
  const way = WAYS[arrow];
  if (way[0] !== 0 && (adjust(current, way[0]) || read(screen, current, way[0]))) return;
  const others = all.filter((element) => element !== current && isInReach(element, current));
  const next = nextPlace(
    current.getBoundingClientRect(),
    others.map((element) => element.getBoundingClientRect()),
    way,
  );
  if (next !== undefined) others[next]?.focus();
};
