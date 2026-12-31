import { render, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { afterAll, describe, expect, it } from 'vitest';
import App from './App.svelte';
import { CONTROLS, isSide, nameFor, UNKNOWN } from './click-names';
import { noteName } from './clicks.svelte';
import { createSession } from './session.svelte';
import { createFakeDeck } from './test/fake-deck';
import { FURTHER, recordFor, SCREEN_PAGES } from './test/pages';
import { ALL_ON_SCREEN, onScreen } from './test/app';

const PAGES = [...SCREEN_PAGES.map((page) => ({ page, way: [page] })), ...FURTHER];
/** What the pretend deck has sounds, samples, songs and files of. A real one has names from its owner there. */
const THEIRS = /Kick|kick|Organ|organ|Rain|Door|First kit|2025|KB|samples ▸/;

const ALL_SIDES = Object.keys(CONTROLS).filter(isSide);

describe.each([
  { front: 'the deck', device: true },
  { front: 'the computer', device: false },
])('on the front for $front', ({ device }) => {
  const seen = new Set<string>();
  afterAll(() => {
    // A new page has to be in the list too, or nobody sees that it writes a name of somebody.
    expect(ALL_SIDES.filter((side) => !seen.has(side))).toEqual([]);
  });

  it.each(PAGES)('everything on $page has a name for the notes', async ({ page, way }) => {
    const deck = createFakeDeck({ device });
    const store = { getItem: () => null, setItem: () => undefined };
    const session = createSession(deck, store, ALL_ON_SCREEN);
    render(App, { session });
    await waitFor(() => {
      expect(deck.keyboards).toHaveBeenCalled();
    });
    await recordFor(page, deck, session);
    const shown = onScreen();
    const user = userEvent.setup();
    await way.reduce(async (before, step) => {
      await before;
      await user.click(await shown.findByRole('button', { name: step }));
    }, Promise.resolve());
    seen.add(session.side);
    const all = [...document.querySelectorAll('button:not(.arrow), input, select, [role=slider]')];
    const names = all.map((thing) => noteName(session.side, thing));
    expect(all.filter((_, at) => names[at] === UNKNOWN).map((it) => it.outerHTML)).toEqual([]);
    expect(names.filter((name) => THEIRS.test(name))).toEqual([]);
  });
});

describe('a name that somebody made up', () => {
  const secret = 'Song for Robin';
  const thing = { name: secret, around: [], isOnScreen: true, isTurned: false };

  it.each(ALL_SIDES)('is never written on the page %s', (side) => {
    const names = [
      nameFor(side, thing),
      nameFor(side, { ...thing, isTurned: true }),
      nameFor(side, { ...thing, isOnScreen: false }),
      nameFor(side, { ...thing, name: `${secret}, Hear it` }),
      nameFor(side, { ...thing, around: [secret, 'Sounds'] }),
    ];
    expect(names.join()).not.toContain('Robin');
    expect(names[4]).toBe('One of: Sounds');
  });

  it('is left out of the button that has it', () => {
    expect(nameFor('pads', { ...thing, name: `Previous sound, ${secret}` })).toBe('Previous sound');
    expect(nameFor('loops', { ...thing, name: `Keep ${secret}` })).toBe('Keep …');
    expect(nameFor('files', { ...thing, name: `◀ Out of ${secret}` })).toBe('◀ Out of …');
  });
});

it('says on both fronts that somebody looked at the licences, and not which one', () => {
  const work = { name: 'Thank you', around: ['All licences'], isTurned: false };
  const order = { name: 'By licence', around: ['Order of the list'], isTurned: false };
  [true, false].forEach((isOnScreen) => {
    const side = isOnScreen ? 'licences' : 'pads';
    expect(nameFor(side, { ...work, isOnScreen })).toBe('One of: All licences');
    expect(nameFor(side, { ...order, isOnScreen })).toBe('By licence');
  });
});

it('tells the slider Main from the page Main', () => {
  const main = { name: 'Main', around: [], isOnScreen: false };
  expect(nameFor('pads', { ...main, isTurned: true })).toBe('Slider Main');
  expect(nameFor('pads', { ...main, isTurned: false })).toBe('Main');
});

it('does not say which letter, key, pad or step it was', () => {
  const on = { isTurned: false, isOnScreen: true, around: [] };
  const around = { ...on, isOnScreen: false };
  expect(nameFor('sounds', { ...on, name: 'q', around: ['Letters'] })).toBe('Letters');
  expect(nameFor('beat', { ...on, name: 'Step 5' })).toBe('Steps');
  expect(nameFor('pads', { ...around, name: 'Pad 5' })).toBe('Pads');
  expect(nameFor('pads', { ...around, name: 'C#4', around: ['Piano keys'] })).toBe('Piano keys');
});
