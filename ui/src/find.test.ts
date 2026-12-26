import { render, screen, waitFor, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { describe, expect, it } from 'vitest';
import App from './App.svelte';
import type { Store } from './buttons.svelte';
import { find, onPage, pagesOf, pageWith } from './find';
import { DECK_GUIDES, GUIDES } from './help';
import { allEntries, further, type Place } from './ready';
import { createSession } from './session.svelte';
import { createFakeDeck } from './test/fake-deck';
import type { Everything } from './types/Everything';

const createStore = (kept: Readonly<Record<string, string>> = {}): Store => {
  let all = kept;
  return {
    getItem: (key) => all[key] ?? null,
    setItem: (key, value) => {
      all = { ...all, [key]: value };
    },
  };
};
const favourites = (...kept: readonly (readonly [string, string])[]) =>
  createStore({ favourites: JSON.stringify(kept.map(([list, name]) => ({ list, name }))) });

const open = async (store = createStore(), start: Partial<Everything> = { device: true }) => {
  const deck = createFakeDeck(start);
  render(App, { session: createSession(deck, store) });
  const user = userEvent.setup();
  await shown().findByRole('button', { name: 'Beat' });
  await user.click(shown().getByRole('button', { name: 'Sounds' }));
  const tap = (name: string) => user.click(shown().getByRole('button', { name }));
  return { deck, user, tap, store };
};
const shown = () => within(screen.getByRole('region', { name: 'Screen' }));
const where = () => shown().getByRole('heading', { level: 2 }).textContent.trim();
const kept = (store: Store): unknown => JSON.parse(store.getItem('favourites') ?? '[]');
const names = () =>
  shown()
    .queryAllByRole('button')
    .filter((button) => button.closest('.sounds') && !button.closest('.tools'))
    .map((button) => button.getAttribute('aria-label') ?? button.textContent.trim());

const ADD = '☆ Add to favourites';
const REMOVE = '★ Remove favourite';

const preset = (name: string) => ({ name, sound: 0, knobs: [] });
const shelf = {
  groups: [
    { name: 'Bells and bars', presets: ['Marimba', 'Big bell', 'Bells'].map(preset) },
    { name: 'Bass', presets: ['Deep bass', 'Rubber bass'].map(preset) },
  ],
  sounds: [{ name: 'Bells', about: '', dials: [] }],
};

describe('finding', () => {
  const found = (text: string) =>
    find(allEntries(shelf), text).map(({ name, group }) => `${name}, ${group}`);

  it('puts names that begin with it first, and the rest of a group last', () => {
    expect(found('be')).toEqual([
      'Bells, Bells and bars',
      'Bells, Make your own',
      'Big bell, Bells and bars',
      'Rubber bass, Bass',
      'Marimba, Bells and bars',
    ]);
  });

  it('does not mind capitals or spaces, because the screen has no key for those', () => {
    expect(found('BIGB')).toEqual(['Big bell, Bells and bars']);
    expect(found(' Big  bell ')).toEqual(['Big bell, Bells and bars']);
  });

  it('gives everything without letters, and nothing when nothing fits', () => {
    expect(found('')).toHaveLength(6);
    expect(found('xyz')).toEqual([]);
  });

  it('puts what does not fit on more pages, with every sound on one of them', () => {
    const items = Array.from({ length: 24 }, (_, at) => at);
    expect([pagesOf(0, 22), pagesOf(22, 22), pagesOf(23, 22)]).toEqual([1, 1, 2]);
    expect([0, 1].flatMap((page) => onPage(items, 22, page))).toEqual(items);
    expect([0, 20, 21].map((at) => pageWith(at, 24, 22))).toEqual([0, 0, 1]);
  });
});

describe('going on from a favourite', () => {
  const from = (at: number, list: Place['list'] = 'ready'): Place => ({
    list,
    at,
    inFavourites: true,
  });
  const liked = { ...shelf, favourites: [from(4), from(0, 'own'), from(1)] };

  it('stays in the favourites, round and round', () => {
    expect(further(liked, from(4), 1)).toEqual(from(0, 'own'));
    expect(further(liked, from(1), 1)).toEqual(from(4));
    expect(further(liked, from(4), -1)).toEqual(from(1));
  });

  it('goes on in the list of the sound when it is no favourite any more', () => {
    expect(further(liked, from(2), 1)).toEqual({ list: 'ready', at: 3 });
    expect(further(shelf, from(2), 1)).toEqual({ list: 'ready', at: 3 });
  });

  it('does not go through the favourites when the sound was picked in its group', () => {
    expect(further(liked, { list: 'ready', at: 4 }, 1)).toEqual({ list: 'ready', at: 0 });
  });
});

describe('favourites', () => {
  it('are the first group, which says how to add one', async () => {
    const { tap } = await open();
    const groups = within(shown().getByRole('navigation', { name: 'Groups of sounds' }));
    expect(groups.getAllByRole('button').map((it) => it.textContent.trim())).toEqual([
      'Favourites',
      'Keys',
      'Drums',
      'Make your own',
    ]);
    await tap('Favourites');
    expect(shown().getByText(/^No favourites yet\. .*press ☆ Add to favourites\.$/)).toBeVisible();
  });

  it('are added and taken away, and remembered by name', async () => {
    const { tap, store } = await open();
    await tap('Keys');
    await tap('Church organ');
    await tap(ADD);
    expect(kept(store)).toEqual([{ list: 'ready', name: 'Church organ' }]);
    await tap('Favourites');
    expect(names()).toEqual(['Church organ, Keys']);
    await tap(REMOVE);
    expect(names()).toEqual([]);
    expect(kept(store)).toEqual([]);
  });

  it('can be a synth, also one with the name of a ready-made sound', async () => {
    const groups = [{ name: 'Effects', presets: [{ name: 'Rain', sound: 2, knobs: [0.1] }] }];
    const store = favourites(['ready', 'Rain'], ['own', 'Rain']);
    const { tap, deck } = await open(store, { device: true, groups });
    await tap('Favourites');
    expect(names()).toEqual(['Rain, Effects', 'Rain, Make your own']);
    await tap('Rain, Make your own');
    expect(deck.play).toHaveBeenCalledWith({ kind: 'sound', part: 0, sound: 2 });
    await tap(REMOVE);
    expect(kept(store)).toEqual([{ list: 'ready', name: 'Rain' }]);
  });

  it('are what the next sound goes through after one was picked there', async () => {
    const store = favourites(['ready', 'Big kick'], ['own', 'Organ']);
    const { tap, user } = await open(store, {});
    await tap('Favourites');
    await tap('Big kick, Drums');
    expect(where()).toBe('Piano › Favourites › Big kick');
    await user.click(screen.getByRole('button', { name: 'Next sound' }));
    expect(where()).toBe('Piano › Favourites › Organ');
    await user.click(screen.getByRole('button', { name: 'Next sound' }));
    expect(where()).toBe('Piano › Favourites › Big kick');
  });

  it('stay on the screen when the last one that was picked is taken away', async () => {
    const { tap } = await open(favourites(['ready', 'Big kick'], ['ready', 'Church organ']));
    await tap('Favourites');
    await tap('Church organ, Keys');
    await tap(REMOVE);
    expect(names()).toEqual(['Big kick, Drums']);
    expect(where()).toBe('Piano › Keys › Church organ');
    await tap(ADD);
    expect(names()).toEqual(['Big kick, Drums', 'Church organ, Keys']);
  });

  it('are those of the pad that was hit, and leave the group that is open alone', async () => {
    const { tap, store, deck } = await open();
    deck.tell('live', { kind: 'noteOn', part: 1, note: 33, velocity: 1 });
    await waitFor(() => {
      expect(where()).toMatch(/^Pad 1/);
    });
    await tap('Keys');
    await tap(ADD);
    expect(names()).toEqual(['Grand piano', 'Church organ']);
    expect(kept(store)).toEqual([{ list: 'own', name: 'Kick' }]);
  });

  it.each([
    '{',
    '7',
    'null',
    '{}',
    '[null,3,"Organ",{"list":"ready"},{"list":"x","name":"Organ"}]',
  ])('are empty when what was kept is damaged: %s', async (text) => {
    const { tap } = await open(createStore({ favourites: text }));
    await tap('Favourites');
    expect(names()).toEqual([]);
  });

  it('forget a sound that is gone, and one that was kept twice', async () => {
    const store = favourites(['ready', 'Gone'], ['own', 'Organ'], ['own', 'Organ']);
    const { tap } = await open(store);
    await tap('Favourites');
    expect(names()).toEqual(['Organ, Make your own']);
    await tap('Keys');
    await tap('Grand piano');
    await tap(ADD);
    expect(kept(store)).toEqual([
      { list: 'own', name: 'Organ' },
      { list: 'ready', name: 'Grand piano' },
    ]);
  });

  it('go on to another page when there are many', async () => {
    const presets = Array.from({ length: 20 }, (_, at) => ({
      ...preset(`Sound ${String(at)}`),
      knobs: [at / 20],
    }));
    const store = favourites(...presets.map(({ name }) => ['ready', name] as const));
    const { tap } = await open(store, { device: true, groups: [{ name: 'Many', presets }] });
    await tap('Favourites');
    expect(names()).toHaveLength(15);
    await tap('More page 1 of 2');
    expect(names()).toHaveLength(5);
    await tap('More page 2 of 2');
    expect(names()[0]).toBe('Sound 0, Many');
  });
});

it('keeps the group open that somebody looks in while a knob is turned', async () => {
  const { deck, tap } = await open();
  await tap('Drums');
  const { parts } = await deck.everything();
  const part = { sound: 0, knobs: [0.5, 0.6, 0.5, 0.5], note: 60, volume: 0.5 };
  deck.tell('parts', parts.with(0, part));
  await waitFor(() => {
    expect(shown().getByText('Brightness').textContent).toContain('60');
  });
  expect(names()).toEqual(['Big kick']);
});

describe('the page to find a sound', () => {
  it('narrows with every letter that is tapped, and goes back again', async () => {
    const { tap, deck } = await open();
    await tap('Find a sound');
    expect(where()).toMatch(/^Piano › Find a sound › /);
    await tap('K');
    await tap('I');
    expect(names()).toEqual(['Kick, Make your own', 'Big kick, Drums']);
    await tap('Big kick, Drums');
    expect(deck.play).toHaveBeenCalledWith(expect.objectContaining({ kind: 'ready', sound: 3 }));
    expect(where()).toBe('Piano › Find a sound › Big kick');
    await tap('X');
    expect(shown().getByText(/^No sound has these letters/)).toBeVisible();
    await tap('Delete');
    expect(names()).toHaveLength(2);
    await tap('Start again');
    expect(names()).toHaveLength(7);
    await tap('Back to groups');
    expect(where()).toBe('Piano › Drums › Big kick');
    expect(shown().getByRole('button', { name: 'Find a sound' })).toHaveFocus();
  });

  it('can be typed in on a computer, which plays nothing until a sound is picked', async () => {
    const { deck, user, tap } = await open(createStore(), {});
    await tap('Find a sound');
    await user.keyboard('gra');
    await tap('N');
    await user.keyboard('d 1{Backspace}');
    expect(deck.play).not.toHaveBeenCalled();
    expect(deck.record).not.toHaveBeenCalled();
    expect(shown().getByRole('textbox')).toHaveValue('graNd ');
    expect(names()).toEqual(['Grand piano, Keys']);
    await tap('Grand piano, Keys');
    deck.play.mockClear();
    await user.keyboard('a');
    expect(deck.play).toHaveBeenCalledWith(expect.objectContaining({ kind: 'noteOn', note: 48 }));
  });

  it('gives the computer keys back with Enter or Escape', async () => {
    const { deck, user, tap } = await open(createStore(), {});
    await tap('Find a sound');
    await user.keyboard('{Enter}a');
    expect(deck.play).toHaveBeenCalledWith(expect.objectContaining({ kind: 'noteOn' }));
    await user.click(shown().getByRole('textbox'));
    await user.keyboard('{Escape}');
    expect(shown().getByRole('textbox')).not.toHaveFocus();
  });

  it('stays open for another pad, and can add a favourite', async () => {
    const { deck, tap, store } = await open();
    await tap('Find a sound');
    deck.tell('live', { kind: 'noteOn', part: 2, note: 34, velocity: 1 });
    await waitFor(() => {
      expect(where()).toMatch(/^Pad 2 › Find a sound/);
    });
    await tap('Rain, Make your own');
    await tap(ADD);
    expect(kept(store)).toEqual([{ list: 'own', name: 'Rain' }]);
  });

  it('is used with OK alone', async () => {
    const { deck } = await open();
    const ok = async (name: string) => {
      shown().getByRole('button', { name }).focus();
      deck.tell('control', { kind: 'press', button: 'ok' });
      await Promise.resolve();
    };
    await ok('Find a sound');
    await ok('C');
    await ok('H');
    await ok('Church organ, Keys');
    expect(where()).toBe('Piano › Find a sound › Church organ');
    await ok(ADD);
    expect(shown().getByRole('button', { name: REMOVE })).toHaveFocus();
  });
});

it('is in both lists of help, with the names the buttons have', async () => {
  const { tap } = await open();
  const named = ['Find a sound', 'Favourites', ADD.slice(2)];
  [GUIDES, DECK_GUIDES].forEach((guides) => {
    const text = guides.flatMap(({ steps }) => steps).join(' ');
    named.forEach((name) => {
      expect(text).toContain(name);
    });
  });
  await tap('Favourites');
  expect(shown().getByRole('button', { name: 'Find a sound' })).toBeVisible();
});
