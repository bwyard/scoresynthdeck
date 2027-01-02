import { TO_NOTES, TO_STEPS } from './test/app';
import { render, screen, waitFor, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { expect, it } from 'vitest';
import App from './App.svelte';
import { PLANNED_DECK } from './device/decks';
import { createSession } from './session.svelte';
import { ALL_ON_SCREEN } from './test/app';
import { createFakeDeck } from './test/fake-deck';

/** Millimetres on the real screen. A capital letter is about three quarters as high as its font. */
const LEAST = { words: 3.2, helpers: 2, touch: 9 } as const;
const REM = 16;
/** Only the screen that is planned counts. The others are there to compare the cases. */
const SCALE = PLANNED_DECK.picture.width / PLANNED_DECK.drawn.width;

const millimetres = (size: string) => parseFloat(size) * (size.endsWith('rem') ? REM : 1) * SCALE;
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
  'Beat grid',
  'More of Beat grid',
  'Steps of this sound',
  'More of its steps',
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
  'This deck leads',
  'Which sounds show',
  'Help',
  'Groups',
  'Mixer',
  'Whole song',
  'Effects of a sound',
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
  'Quantize',
  'Build',
  'More of Build',
  'Notes',
  'More of Notes',
  'What to show',
])('can be read and touched on the real screen: %s', async (page) => {
  const session = createSession(
    createFakeDeck({ device: true }),
    { getItem: () => null, setItem: () => undefined },
    ALL_ON_SCREEN,
  );
  render(App, { session });
  const user = userEvent.setup();
  await waitFor(() => {
    expect(session.device).toBe(true);
  });
  const shown = within(await screen.findByRole('region', { name: 'Screen' }));
  const change = ['Sounds', 'My samples', 'Door', 'Change this sample'];
  const ways: Readonly<Record<string, readonly (string | RegExp)[]>> = {
    'Find a sound': ['Sounds', page],
    Mixer: ['Song effects', page],
    'Whole song': ['Song effects', 'Mixer', page],
    'Effects of a sound': ['Sounds', 'Effects of this sound', '+ Add effect', 'Delay'],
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
    'More of Beat grid': ['Beat grid', 'More'],
    'Steps of this sound': TO_STEPS,
    'More of its steps': [...TO_STEPS, 'More'],
    'More of Build': ['Build', 'Copy', 'More'],
    Notes: ['Build', ...TO_NOTES],
    'More of Notes': ['Build', ...TO_NOTES, 'More'],
    'What to show': ['Build', ...TO_NOTES, /^What to show/],
    Quantize: ['Build', 'More', 'Layers', page],
    'Easier playing': ['Settings', 'Easier playing'],
    'Speaker and microphone': ['Settings', 'Speaker and microphone'],
    'Screen and colours': ['Settings', 'Screen and colours'],
    Pads: ['Settings', 'Pads'],
    Buttons: ['Settings', 'Buttons'],
    'MIDI knobs and pedals': ['Settings', 'MIDI knobs and pedals'],
    'This deck leads': ['Settings', 'MIDI knobs and pedals', page],
    'Which sounds show': ['Settings', 'Which sounds show'],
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

  const narrow = all
    .filter((element) =>
      element.matches('[aria-label="Previous sound"], [aria-label="Next sound"]'),
    )
    .map((element) => ({ element, size: getComputedStyle(element).minWidth }))
    .filter(({ size }) => !(millimetres(size) >= LEAST.touch));
  expect(narrow.map(({ element, size }) => describeIt(element, size))).toEqual([]);

  // The names of other sounds on Main have more room around them. The test of the real app measures it.
  const low = all
    .filter((element) => element.matches('button, input, select'))
    .filter((element) => !/^(Previous|Next) sound, /.test(element.getAttribute('aria-label') ?? ''))
    .map((element) => ({ element, size: getComputedStyle(element).minHeight }))
    .filter(({ size }) => !(millimetres(size) >= LEAST.touch));
  expect(low.map(({ element, size }) => describeIt(element, size))).toEqual([]);
});
