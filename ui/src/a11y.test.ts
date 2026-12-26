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

const SCREEN_PAGES = ['Main', 'Beat', 'Sounds', 'Songs', 'Settings', 'Help'] as const;
const PC_PAGES = ['See the real deck', 'Licences'] as const;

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
])('the screen on $front has no accessibility mistakes', ({ device }) => {
  it.each(SCREEN_PAGES)('on the page %s', async (name) => {
    const { shown, user } = await open(device);
    await user.click(shown.getByRole('button', { name }));
    expect(shown.getByRole('button', { name, current: 'page' })).toBeVisible();
    expect(await mistakes()).toEqual([]);
  });
});

describe('the window has no accessibility mistakes', () => {
  it.each(PC_PAGES)('on the page behind %s', async (name) => {
    const { user } = await open(false);
    await user.click(screen.getByRole('button', { name }));
    expect(screen.getByRole('button', { name: 'Back' })).toBeVisible();
    expect(await mistakes()).toEqual([]);
  });

  it('while a bank card is held to the screen', async () => {
    const { user } = await open(false);
    await user.click(screen.getByRole('button', { name: 'See the real deck' }));
    await user.click(screen.getByRole('button', { name: 'True size' }));
    expect(screen.getByRole('button', { name: 'It fits' })).toBeVisible();
    expect(await mistakes()).toEqual([]);
  });

  it.each(['Shape', 'Theremin'])('with %s open', async (name) => {
    const { shown, user } = await open(false);
    await user.click(shown.getByRole('button', { name }));
    expect(await mistakes()).toEqual([]);
  });

  it('in help, and while a guide is shown', async () => {
    const { user } = await open(false);
    await user.keyboard('[F1]');
    expect(await mistakes()).toEqual([]);
    await user.click(screen.getByRole('button', { name: 'Show me on the deck' }));
    expect(screen.getByRole('complementary', { name: 'Step by step' })).toBeVisible();
    expect(await mistakes()).toEqual([]);
  });
});
