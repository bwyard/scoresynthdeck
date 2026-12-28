import { render, screen, waitFor, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import axe from 'axe-core';
import { beforeEach, describe, expect, it } from 'vitest';
import page from '../index.html?raw';
import App from './App.svelte';
import { createSession } from './session.svelte';
import { jump } from './steer';
import { createFakeDeck } from './test/fake-deck';
import { FURTHER, recordFor, SCREEN_PAGES } from './test/pages';

/** Contrast needs a real page with sizes and colours, which the pretend one here does not have. */
const RULES = { 'color-contrast': { enabled: false } };

const PC_PAGES = [
  { name: 'Try layouts and sizes', out: 'Done' },
  { name: 'Licences', out: 'Back' },
] as const;

const open = async (device: boolean, page = '') => {
  const deck = createFakeDeck({ device });
  const store = { getItem: () => null, setItem: () => undefined };
  const session = createSession(deck, store);
  render(App, { session });
  await waitFor(() => {
    expect(deck.keyboards).toHaveBeenCalled();
  });
  const shown = within(screen.getByRole('region', { name: 'Screen' }));
  await recordFor(page, deck, session);
  return { session, shown, user: userEvent.setup() };
};

const mistakes = async () => {
  const { violations } = await axe.run(document, { rules: RULES });
  return violations.map(({ id }) => id);
};

/** What the groups of a page are called, from the top bar to the last one. */
const groupsOf = (screenOfDeck: HTMLElement, found: readonly string[] = []): readonly string[] => {
  const before = document.activeElement;
  const name = jump(screenOfDeck, found.length > 0 ? 'down' : 'ok') ?? 'no name';
  return found.length > 0 && document.activeElement === before
    ? found
    : groupsOf(screenOfDeck, [...found, name]);
};
/** Everything has a group with a name of its own, so that a voice can say where somebody is. */
const expectNamedGroups = () => {
  const groups = groupsOf(screen.getByRole('region', { name: 'Screen' }));
  expect(groups[0]).toBe('Top bar');
  expect(groups.length).toBeGreaterThan(1);
  expect(groups).not.toContain('no name');
  expect(new Set(groups).size).toBe(groups.length);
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
    expectNamedGroups();
  });

  it.each(FURTHER)('with $page open', async ({ page, way, ...found }) => {
    const { session, shown, user } = await open(device, page);
    await way.reduce(async (before, step) => {
      await before;
      await user.click(await shown.findByRole('button', { name: step }));
    }, Promise.resolve());
    if ('there' in found) expect(session.dials.map(({ name }) => name)).toContain(found.there);
    else expect(await shown.findByLabelText(found.label)).toBeVisible();
    expect(await mistakes()).toEqual([]);
    expectNamedGroups();
  });
});

describe('the window has no accessibility mistakes', () => {
  it.each(PC_PAGES)('on the page behind $name', async ({ name, out }) => {
    const { user } = await open(false);
    await user.click(screen.getByRole('button', { name }));
    expect(screen.getByRole('button', { name: out })).toBeVisible();
    expect(await mistakes()).toEqual([]);
  });

  it('on the page with more controls', async () => {
    const { user } = await open(false);
    await user.click(screen.getByRole('button', { name: 'More controls' }));
    expect(screen.getByRole('button', { name: 'Back to the deck' })).toBeVisible();
    expect(await mistakes()).toEqual([]);
  });

  it('while a bank card is held to the screen', async () => {
    const { user } = await open(false);
    await user.click(screen.getByRole('button', { name: 'Try layouts and sizes' }));
    await user.click(screen.getByRole('button', { name: 'True size' }));
    expect(screen.getByRole('button', { name: 'It fits' })).toBeVisible();
    expect(await mistakes()).toEqual([]);
  });

  it.each(['7 inch', '8 inch', 'Buttons A', 'Buttons B', 'Buttons C'])(
    'while %s is tried',
    async (name) => {
      const { user } = await open(false);
      await user.click(screen.getByRole('button', { name: 'Try layouts and sizes' }));
      await user.click(screen.getByRole('button', { name }));
      expect(screen.getByRole('button', { name, pressed: true })).toBeVisible();
      expect(await mistakes()).toEqual([]);
    },
  );

  it('in help, and while a guide is shown', async () => {
    const { user } = await open(false);
    await user.keyboard('[F1]');
    expect(await mistakes()).toEqual([]);
    await user.click(screen.getByRole('button', { name: 'Show me on the deck' }));
    expect(screen.getByRole('complementary', { name: 'Step by step' })).toBeVisible();
    expect(await mistakes()).toEqual([]);
  });
});
