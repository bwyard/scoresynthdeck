import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { tick } from 'svelte';
import App from '../App.svelte';
import type { Store } from '../buttons.svelte';
import { STILL } from '../movement';
import { createSession } from '../session.svelte';
import { type Arrow, steer } from '../steer';
import type { Everything } from '../types/Everything';
import type { Part } from '../types/Part';
import { createStore } from './app';
import { createFakeDeck } from './fake-deck';
import { PRESETS, REAL } from './real-sounds';

export const shown = () => within(screen.getByRole('region', { name: 'Screen' }));
export const press = async (name: string | RegExp) => {
  await fireEvent.click(shown().getByRole('button', { name }));
};
export const where = () => shown().getByRole('heading', { level: 2 }).textContent.trim();
export const status = () => shown().getByRole('status').textContent.trim();

export const open = async (
  start: Partial<Everything> = REAL,
  store: Store = createStore(),
  synthsUsed: () => Promise<readonly number[]> = () => Promise.resolve([]),
) => {
  const deck = createFakeDeck({ device: true, ...start });
  deck.synthsUsed.mockImplementation(synthsUsed);
  const session = createSession(deck, store);
  const { unmount } = render(App, { session });
  await screen.findByRole('region', { name: 'Screen' });
  await waitFor(() => {
    if (session.parts.length === 0) throw new Error('nothing is loaded');
  });
  // By then it is known which switches are on.
  await new Promise((then) => {
    setTimeout(then);
  });
  const turn = async (knob: number, by: number) => {
    deck.tell('control', { kind: 'turn', knob, by });
    await tick();
  };
  return { deck, session, store, turn, unmount };
};
export const openSounds = async (...how: Parameters<typeof open>) => {
  const opened = await open(...how);
  await press('Sounds');
  return opened;
};

/** The sounds of the group that is open. */
export const list = () => {
  const found = document.querySelector<HTMLElement>('.device :not(nav) > [data-scrolls]');
  if (!found) throw new Error('there is no list');
  return found;
};
export const buttonsIn = (part: ParentNode) => [...part.querySelectorAll<HTMLElement>('button')];
export const labelOf = (button: HTMLElement) =>
  button.getAttribute('aria-label') ?? button.textContent.trim();
const shownWith = (attribute: string) => {
  const found = document.querySelector<HTMLElement>('.device :not(nav) > [data-scrolls]');
  return found ? buttonsIn(found).filter((it) => it.hasAttribute(attribute)) : [];
};
export const soundsShown = () => shownWith('aria-pressed').map(labelOf);
export const familiesShown = () => shownWith('aria-expanded').map(labelOf);

/** One after another, because there is only one window. */
export const inTurn = <Item, Answer>(
  items: readonly Item[],
  then: (item: Item) => Promise<Answer>,
): Promise<readonly Answer[]> =>
  items.reduce<Promise<readonly Answer[]>>(
    async (before, item) => [...(await before), await then(item)],
    Promise.resolve([]),
  );

/** What a pad has that plays this ready-made sound. */
export const part = (name: string, more: Partial<Part> = {}): Part => {
  const preset = PRESETS.find((one) => one.name === name);
  if (!preset) throw new Error(`no ${name}`);
  const { sound, knobs, shape } = preset;
  return { sound, knobs, shape, note: 60, volume: 0.5, movement: STILL, ...more };
};
export const playing = (...parts: readonly Part[]) =>
  Array.from({ length: 17 }, (_, at) => parts[at] ?? part('Grand piano'));

const [WIDE, HIGH, TOP] = [100, 20, 100];
type Laid = {
  readonly at: number;
  readonly all: readonly (readonly [Element, DOMRect])[];
};
const lay = ({ at, all }: Laid, child: Element): Laid => {
  const isWide = child.tagName !== 'BUTTON';
  const from = isWide ? Math.ceil(at / 3) * 3 : at;
  const top = TOP + Math.floor(from / 3) * HIGH;
  const rect = new DOMRect(200 + (from % 3) * WIDE, top, isWide ? 3 * WIDE : WIDE, HIGH);
  const inner = isWide ? buttonsIn(child).map((it) => [it, rect] as const) : [];
  return { at: from + (isWide ? 3 : 1), all: [...all, [child, rect], ...inner] };
};
/** Where everything is: the groups in one column, and the sounds in rows of three. Nothing has a size in the tests. */
export const laidOut = () => {
  const nav = document.querySelector('.device nav [data-scrolls]') ?? document.body;
  const groups = buttonsIn(nav).map(
    (button, at) => [button, new DOMRect(0, TOP + at * HIGH, WIDE, HIGH)] as const,
  );
  const high = (count: number) => count * HIGH;
  const sounds = [...list().children].reduce(lay, { at: 0, all: [] });
  return new Map<Element, DOMRect>([
    ...groups,
    ...sounds.all,
    [nav, new DOMRect(0, TOP, WIDE, high(groups.length))],
    [list(), new DOMRect(200, TOP, 3 * WIDE, high(Math.ceil(sounds.at / 3)))],
  ]);
};

const ARROWS: readonly Arrow[] = ['up', 'down', 'left', 'right'];
/** Every button that somebody comes to who presses arrows, from this one on. */
export const reachable = (from: HTMLElement) => {
  const seen = new Set<Element>([from]);
  const visit = (button: HTMLElement) => {
    ARROWS.forEach((arrow) => {
      button.focus();
      steer(screen.getByRole('region', { name: 'Screen' }), arrow);
      const to = document.activeElement;
      if (!(to instanceof HTMLElement) || seen.has(to)) return;
      seen.add(to);
      visit(to);
    });
  };
  visit(from);
  return seen;
};
