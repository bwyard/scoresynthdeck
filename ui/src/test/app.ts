import { render, screen, waitFor, within } from '@testing-library/svelte';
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

export const ALL_ON_SCREEN: readonly Unclear[] = [];

export const open = async (
  start: Partial<Everything> = {},
  store = createStore(),
  hidden?: readonly Unclear[],
) => {
  const deck = createFakeDeck(start);
  render(App, { session: createSession(deck, store, hidden) });
  await screen.findByRole('button', { name: /^(Step 1|Beat grid)$/ });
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
export const inMore = async (user: User, ...names: readonly string[]) => {
  await goBy(user, ['More', ...names]);
  const close = screen.queryByRole('button', { name: 'Close' });
  if (close) await user.click(close);
};
export const KICK = { kind: 'hit', part: 1, at: 0, note: 33 } as const;
export const KICK_STEPS = Array.from({ length: 17 }, (_, part) =>
  Array.from({ length: 16 }, (_, step) => (part === 1 && step === 0 ? 33 : null)),
);
type User = ReturnType<typeof userEvent.setup>;
export const TO_STEPS = ['Beat grid', 'More', 'Steps of this sound'] as const;
export const TO_NOTES = ['More', 'Layers', 'Notes'] as const;
const goBy = async (user: User, way: readonly string[]) => {
  await way.reduce(async (before, name) => {
    await before;
    const [first] = onScreen().getAllByRole('button', { name });
    if (first) await user.click(first);
  }, Promise.resolve());
};
export const openFromMenu = (user: User, name: string) => goBy(user, ['Menu', name]);
export const openInSampler = async (user: User, name: string) => {
  await user.click(buttonOnScreen('Sampler'));
  await waitFor(() => {
    if (buttonOnScreen(name).hasAttribute('disabled')) throw new Error(`${name} is off`);
  });
  await user.click(buttonOnScreen(name));
};
export const openSteps = (user: User) => goBy(user, TO_STEPS);
export const openNotes = (user: User) => goBy(user, TO_NOTES);
export const status = () => screen.getByRole('status');
