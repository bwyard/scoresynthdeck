import { render, screen, waitFor, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, it } from 'vitest';
import App from './App.svelte';
import { DECKS } from './device/decks';
import { createSession } from './session.svelte';
import { createFakeDeck } from './test/fake-deck';

/** Millimetres on the real screen. The words on a phone are about 2.5 high. */
const LEAST = { words: 2.5, helpers: 2, touch: 7.5, letters: 6.8 } as const;
const REM = 16;
/** What is large enough on the smallest screen is on all of them. */
const SMALLEST = Math.min(...DECKS.map(({ picture, drawn }) => picture.width / drawn.width));

const millimetres = (size: string) =>
  parseFloat(size) * (size.endsWith('rem') ? REM : 1) * SMALLEST;
const hasWords = (element: Element) =>
  [...element.childNodes].some(
    (node) => node.nodeType === Node.TEXT_NODE && node.textContent?.trim(),
  );
const isShown = (element: Element): boolean =>
  getComputedStyle(element).display !== 'none' &&
  (!element.parentElement || isShown(element.parentElement));
const isHelper = (element: Element) => element.matches('small, [role="status"]');
const describeIt = (element: Element, size: string) =>
  `${element.tagName} ${element.textContent.trim().slice(0, 20)}: ${size}`;

it.each([
  'Main',
  'Beat',
  'Sounds',
  'Find a sound',
  'Songs',
  'Settings',
  'Easier playing',
  'Speaker and microphone',
  'Screen and colours',
  'Pads',
  'Buttons',
  'MIDI knobs and pedals',
  'Help',
  'Groups',
  'Theremin',
  'Draw',
  'Open a sample',
  'Record a sample',
  'Drum kits',
  'My sounds',
  'Keep this sound',
  'Change this sample',
  'Give it a name',
  'Cut it up',
  'Pads it stops',
])('can be read and touched on the real screen: %s', async (page) => {
  const session = createSession(createFakeDeck({ device: true }), {
    getItem: () => null,
    setItem: () => undefined,
  });
  render(App, { session });
  const user = userEvent.setup();
  await waitFor(() => {
    expect(session.device).toBe(true);
  });
  const shown = within(await screen.findByRole('region', { name: 'Screen' }));
  const change = ['Sounds', 'My samples', 'Door', 'Change this sample'];
  const ways: Readonly<Record<string, readonly string[]>> = {
    'Find a sound': ['Sounds', page],
    Draw: ['Theremin', page],
    'Open a sample': ['Sounds', 'My samples', page],
    'Record a sample': ['Sounds', 'My samples', page],
    'Drum kits': ['Sounds', 'My samples', page],
    'My sounds': ['Sounds', page],
    'Keep this sound': ['Sounds', 'My sounds', page],
    'Change this sample': change,
    'Give it a name': [...change, 'More', page],
    'Cut it up': [...change, page],
    'Pads it stops': ['Settings', 'Pads', page],
    'Easier playing': ['Settings', 'Easier playing'],
    'Speaker and microphone': ['Settings', 'Speaker and microphone'],
    'Screen and colours': ['Settings', 'Screen and colours'],
    Pads: ['Settings', 'Pads'],
    Buttons: ['Settings', 'Buttons'],
    'MIDI knobs and pedals': ['Settings', 'MIDI knobs and pedals'],
  };
  const way = ways[page] ?? [page];
  await way.reduce(async (before, name) => {
    await before;
    await user.click(await shown.findByRole('button', { name }));
  }, Promise.resolve());

  const all = [...document.querySelectorAll('.device *')];
  const small = all
    .filter((element) => hasWords(element) && isShown(element))
    .map((element) => ({ element, size: getComputedStyle(element).fontSize }))
    .filter(
      ({ element, size }) => millimetres(size) < (isHelper(element) ? LEAST.helpers : LEAST.words),
    );
  expect(small.map(({ element, size }) => describeIt(element, size))).toEqual([]);

  const low = all
    .filter((element) => element.matches('button, input, select'))
    .map((element) => ({ element, size: getComputedStyle(element).minHeight }))
    .filter(
      ({ element, size }) =>
        !(
          millimetres(size) >=
          (element.closest('[aria-label="Letters"]') ? LEAST.letters : LEAST.touch)
        ),
    );
  expect(low.map(({ element, size }) => describeIt(element, size))).toEqual([]);
});
