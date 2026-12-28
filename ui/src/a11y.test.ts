import { render, screen, waitFor, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import axe from 'axe-core';
import { beforeEach, describe, expect, it } from 'vitest';
import page from '../index.html?raw';
import App from './App.svelte';
import { createSession } from './session.svelte';
import { jump } from './steer';
import { createFakeDeck } from './test/fake-deck';

/** Contrast needs a real page with sizes and colours, which the pretend one here does not have. */
const RULES = { 'color-contrast': { enabled: false } };

const SCREEN_PAGES = ['Main', 'Beat', 'Sounds', 'Songs', 'Build', 'Settings', 'Help'] as const;
const OWN = ['Sounds', 'My samples'] as const;
const MINE = ['Sounds', 'My sounds'] as const;
const CHANGE = [...OWN, 'Door', 'Change this sample'] as const;
/** What is one or more buttons further than Main, and the name of what is there then. */
const FURTHER = [
  { page: 'Shape', way: ['Shape'], there: 'Start' },
  { page: 'Move', way: ['Shape', 'Shape'], there: 'How much' },
  { page: 'Effects', way: ['Effects'], there: 'Reverb' },
  { page: 'Groups', way: ['Groups'], there: 'Group 1' },
  { page: 'Speakers of the groups', way: ['Groups', 'Speakers'], there: 'Fade' },
  { page: 'Find a sound', way: ['Sounds', 'Find a sound'], there: 'Group' },
  { page: 'My samples', way: ['Sounds', 'My samples'], label: 'My samples' },
  { page: 'My sounds', way: MINE, label: 'My sounds' },
  { page: 'Name of a sound', way: [...MINE, 'Keep this sound'], label: 'Letters' },
  { page: 'Open a sample', way: [...OWN, 'Open a sample'], label: 'Places' },
  { page: 'Record a sample', way: [...OWN, 'Record a sample'], label: 'What the microphone hears' },
  { page: 'Drum kits', way: [...OWN, 'Drum kits'], label: 'Kits' },
  { page: 'Change this sample', way: CHANGE, label: 'How it plays' },
  { page: 'Name of a sample', way: [...CHANGE, 'More', 'Give it a name'], label: 'Letters' },
  { page: 'Cut it up', way: [...CHANGE, 'Cut it up'], label: 'Piece' },
  { page: 'Pads it stops', way: ['Settings', 'Pads', 'Pads it stops'], label: 'Pads it stops' },
  { page: 'Easier playing', way: ['Settings', 'Easier playing'], there: 'Scale' },
  {
    page: 'Speaker and microphone',
    way: ['Settings', 'Speaker and microphone'],
    label: 'Speaker to use',
  },
  { page: 'Screen and colours', way: ['Settings', 'Screen and colours'], label: 'Background' },
  { page: 'Pads', way: ['Settings', 'Pads'], label: 'Which pad' },
  { page: 'Which sounds show', way: ['Settings', 'Which sounds show'], label: 'Which sounds show' },
  { page: 'Buttons', way: ['Settings', 'Buttons'], label: 'What it does' },
  { page: "What's new", way: ['Settings', "What's new"], label: 'Versions' },
  { page: 'More of Beat', way: ['Beat', 'More'], label: 'A step is' },
  { page: 'Notes', way: ['Build', 'Notes'], label: 'Steps' },
  { page: 'More of Notes', way: ['Build', 'Notes', 'More'], label: 'Lines' },
  { page: 'What to show', way: ['Build', 'Notes', /^What to show/], label: 'What to show' },
  { page: 'Licences', way: ['Settings', 'Licences'], label: 'All licences' },
  { page: 'Layers apart', way: ['Songs', 'Save its layers apart'], label: 'Files of this song' },
  { page: 'Layers', way: ['Build', 'More', 'Layers'], label: 'Beat' },
  { page: 'Kept loops', way: ['Build', 'More', 'Layers', 'Kept loops'], there: 'Kept loop' },
  {
    page: 'Pull into time',
    way: ['Build', 'More', 'Layers', 'Pull into time'],
    label: 'To the nearest',
  },
  { page: 'MIDI', way: ['Settings', 'MIDI knobs and pedals'], label: 'Jobs' },
  {
    page: 'Shared beat',
    way: ['Settings', 'MIDI knobs and pedals', 'This deck leads'],
    label: 'Device that follows',
  },
  { page: 'Theremin', way: ['Theremin'], label: 'Play the theremin here' },
  { page: 'Draw', way: ['Theremin', 'Draw'], label: 'Draw for the theremin here' },
] as const;
const PC_PAGES = [
  { name: 'Try layouts and sizes', out: 'Done' },
  { name: 'Licences', out: 'Back' },
] as const;

const open = async (device: boolean) => {
  const deck = createFakeDeck({ device });
  const store = { getItem: () => null, setItem: () => undefined };
  const session = createSession(deck, store);
  render(App, { session });
  await waitFor(() => {
    expect(deck.keyboards).toHaveBeenCalled();
  });
  const shown = within(screen.getByRole('region', { name: 'Screen' }));
  deck.addLayer();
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

  it.each(FURTHER)('with $page open', async ({ way, ...found }) => {
    const { session, shown, user } = await open(device);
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
