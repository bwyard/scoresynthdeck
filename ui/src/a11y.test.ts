import { render, screen, waitFor, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import axe from 'axe-core';
import { beforeEach, describe, expect, it } from 'vitest';
import page from '../index.html?raw';
import App from './App.svelte';
import { createSession } from './session.svelte';
import { createFakeDeck } from './test/fake-deck';

/** Contrast needs a real page with sizes and colours, which the pretend one here does not have. */
const RULES = { 'color-contrast': { enabled: false } };

/** Mistakes that are there today. Take a name away here when it is repaired. */
const NOTES_LABEL = 'aria-prohibited-attr';
const NO_H1 = 'page-has-heading-one';
const NO_MAIN = 'landmark-one-main';
const OUTSIDE = 'region';

const SCREEN_PAGES = [
  { name: 'Main', known: [NOTES_LABEL, NO_H1] },
  { name: 'Beat', known: [NO_H1] },
  { name: 'Sounds', known: [NO_H1] },
  { name: 'Songs', known: [NO_H1] },
  { name: 'Settings', known: [NO_H1] },
  { name: 'Help', known: [] },
] as const;
const PC_PAGES = [
  { name: 'See the real deck', known: [NOTES_LABEL, NO_MAIN, NO_H1, OUTSIDE] },
  { name: 'Licences', known: [NO_MAIN] },
] as const;

const open = async (device: boolean) => {
  const deck = createFakeDeck({ device });
  const store = { getItem: () => null, setItem: () => undefined };
  render(App, { session: createSession(deck, store) });
  await waitFor(() => {
    expect(deck.keyboards).toHaveBeenCalled();
  });
  const shown = within(screen.getByRole('region', { name: 'Screen' }));
  deck.addLayer();
  return { shown, user: userEvent.setup() };
};

const mistakes = async () => {
  const { violations } = await axe.run(document, { rules: RULES });
  return violations.map(({ id }) => id);
};

beforeEach(() => {
  const real = new DOMParser().parseFromString(page, 'text/html');
  document.documentElement.lang = real.documentElement.lang;
  document.title = real.title;
});

describe.each([
  { front: 'the deck', device: true },
  { front: 'the computer', device: false },
])('the screen on $front has no new accessibility mistakes', ({ device }) => {
  it.each(SCREEN_PAGES)('on the page $name', async ({ name, known }) => {
    const { shown, user } = await open(device);
    await user.click(shown.getByRole('button', { name }));
    expect(shown.getByRole('button', { name, current: 'page' })).toBeVisible();
    expect(await mistakes()).toEqual(known);
  });
});

describe('the window has no new accessibility mistakes', () => {
  it.each(PC_PAGES)('on the page behind $name', async ({ name, known }) => {
    const { user } = await open(false);
    await user.click(screen.getByRole('button', { name }));
    expect(screen.getByRole('button', { name: 'Back' })).toBeVisible();
    expect(await mistakes()).toEqual(known);
  });

  it('in help, and while a guide is shown', async () => {
    const { user } = await open(false);
    await user.keyboard('[F1]');
    expect(await mistakes()).toEqual([NO_MAIN, OUTSIDE]);
    await user.click(screen.getByRole('button', { name: 'Show me on the deck' }));
    expect(screen.getByRole('complementary', { name: 'Step by step' })).toBeVisible();
    expect(await mistakes()).toEqual([NOTES_LABEL, NO_H1]);
  });
});
