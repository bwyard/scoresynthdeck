import { render, screen, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import App from '../App.svelte';
import type { Store } from '../buttons.svelte';
import type { Unclear } from '../off-screen';
import { createSession } from '../session.svelte';
import type { Everything } from '../types/Everything';
import { createFakeDeck } from './fake-deck';

/** Keeps settings, like the window does. It begins on the page with more to click, unless it says another. */
export const createStore = (kept: Readonly<Record<string, string>> = {}): Store => {
  let all: Readonly<Record<string, string>> = { page: 'controls', ...kept };
  return {
    getItem: (key) => all[key] ?? null,
    setItem: (key, value) => {
      all = { ...all, [key]: value };
    },
  };
};

/** For a test of what is off the screen for now. */
export const ALL_ON_SCREEN: readonly Unclear[] = [];

export const open = async (
  start: Partial<Everything> = {},
  store = createStore(),
  hidden?: readonly Unclear[],
) => {
  const deck = createFakeDeck(start);
  render(App, { session: createSession(deck, store, hidden) });
  await screen.findByRole('button', { name: /^(Step 1|Beat)$/ });
  return { deck, user: userEvent.setup() };
};
/** The window as somebody sees it who opens it for the first time: with the deck itself. */
export const openDrawn = (start: Partial<Everything> = {}, hidden?: readonly Unclear[]) =>
  open(start, createStore({ page: 'deck' }), hidden);
/** The screen has some of the same names as the buttons beside it. Those beside it go first. */
export const button = (name: string | RegExp) => {
  const all = screen.getAllByRole('button', { name });
  const beside = all.filter((it) => !it.closest('.device'));
  const [found, ...more] = beside.length ? beside : all;
  if (!found || more.length) throw new Error(`${String(all.length)} buttons: ${String(name)}`);
  return found;
};
/** What is on the screen of the deck, without the buttons beside it. */
export const onScreen = () => within(screen.getByRole('region', { name: 'Screen' }));
export const buttonOnScreen = (name: string | RegExp) => onScreen().getByRole('button', { name });
/** Presses these in the box behind More, and closes it when it is still there. */
export const inMore = async (
  user: ReturnType<typeof userEvent.setup>,
  ...names: readonly string[]
) => {
  await [...['More'], ...names].reduce(async (before, name) => {
    await before;
    await user.click(button(name));
  }, Promise.resolve());
  const close = screen.queryByRole('button', { name: 'Close' });
  if (close) await user.click(close);
};
export const status = () => screen.getByRole('status');
