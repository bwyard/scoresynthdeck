import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { tick } from 'svelte';
import { describe, expect, it } from 'vitest';
import App from './App.svelte';
import type { Store } from './buttons.svelte';
import { find } from './find';
import { DECK_GUIDES, GUIDES } from './help';
import { allEntries, further, type Place } from './ready';
import { createSession } from './session.svelte';
import { STILL } from './movement';
import { PLAIN } from './shape';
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
  await screen.findByRole('region', { name: 'Screen' });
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
    .filter((button) => button.closest('[data-scrolls]') && !button.closest('nav'))
    .map((button) => button.getAttribute('aria-label') ?? button.textContent.trim());

const MARK = 'Favourite';
const isMarked = () => shown().getByRole('button', { name: MARK }).getAttribute('aria-pressed');

const preset = (name: string) => ({ name, sound: 0, knobs: [], shape: PLAIN });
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
  it('are the first group after the way to find a sound, and say how to add one', async () => {
    const { tap } = await open();
    const groups = within(shown().getByRole('navigation', { name: 'Groups of sounds' }));
    expect(groups.getAllByRole('button').map((it) => it.textContent.trim())).toEqual([
      'Find a sound',
      'Favourites',
      'My samples',
      'My sounds',
      'Keys',
      'Drums',
      'Make your own',
    ]);
    await tap('Favourites');
    expect(shown().getByText(/^No favourites yet\. .*press ☆ Favourite\.$/)).toBeVisible();
  });

  it('are added and taken away, and remembered by name', async () => {
    const { tap, store } = await open();
    await tap('Keys');
    await tap('Church organ');
    await tap(MARK);
    expect(kept(store)).toEqual([{ list: 'ready', name: 'Church organ' }]);
    expect(isMarked()).toBe('true');
    expect(shown().getByRole('button', { name: MARK })).toHaveTextContent('★ Favourite');
    await tap('Favourites');
    expect(names()).toEqual(['Church organ, Keys']);
    await tap(MARK);
    expect(names()).toEqual([]);
    expect(kept(store)).toEqual([]);
  });

  it('can be a synth, also one with the name of a ready-made sound', async () => {
    const rain = { name: 'Rain', sound: 2, knobs: [0.1], shape: PLAIN };
    const groups = [{ name: 'Effects', presets: [rain] }];
    const store = favourites(['ready', 'Rain'], ['own', 'Rain']);
    const { tap, deck } = await open(store, { device: true, groups });
    await tap('Favourites');
    expect(names()).toEqual(['Rain, Effects', 'Rain, Make your own']);
    await tap('Rain, Make your own');
    expect(deck.play).toHaveBeenCalledWith({ kind: 'sound', part: 0, sound: 2 });
    await tap(MARK);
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
    await tap(MARK);
    expect(names()).toEqual(['Big kick, Drums']);
    expect(where()).toBe('Piano › Keys › Church organ');
    await tap(MARK);
    expect(names()).toEqual(['Big kick, Drums', 'Church organ, Keys']);
  });

  it('are those of the pad that was hit, and leave the group that is open alone', async () => {
    const { tap, store, deck } = await open();
    deck.tell('live', { kind: 'noteOn', part: 1, note: 33, velocity: 1 });
    await waitFor(() => {
      expect(where()).toMatch(/^Pad 1/);
    });
    await tap('Keys');
    await tap(MARK);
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
    await tap(MARK);
    expect(kept(store)).toEqual([
      { list: 'own', name: 'Organ' },
      { list: 'ready', name: 'Grand piano' },
    ]);
  });
});

describe('the knobs while sounds are shown', () => {
  const setUp = async (start: Partial<Everything> = { device: true }) => {
    const opened = await open(createStore(), start);
    const turn = async (knob: number, by: number) => {
      opened.deck.tell('control', { kind: 'turn', knob, by });
      await tick();
    };
    return { ...opened, turn };
  };
  const said = () =>
    [...document.querySelectorAll('.device .knobs span')]
      .map((label) => label.textContent.trim())
      .filter(Boolean);
  const isOpen = (name: string) =>
    within(shown().getByRole('navigation', { name: 'Groups of sounds' })).getByRole('button', {
      name,
    });

  it('open a group without changing the sound, and then go through it', async () => {
    const { deck, tap, turn } = await setUp();
    await tap('Keys');
    await tap('Church organ');
    deck.play.mockClear();
    await turn(0, 1);
    expect(isOpen('Drums')).toHaveAttribute('aria-current', 'true');
    expect(said()).toEqual(['Group Drums', 'Sound Church organ', 'This sound 50']);
    expect(deck.play).not.toHaveBeenCalled();
    await turn(1, 1);
    expect(deck.play).toHaveBeenCalledWith(expect.objectContaining({ kind: 'ready', sound: 3 }));
    expect(deck.play).toHaveBeenCalledWith(expect.objectContaining({ kind: 'noteOn' }));
    expect(said()).toEqual(['Group Drums', 'Sound Big kick', 'This sound 50']);
  });

  it('stop at the ends', async () => {
    const { deck, turn } = await setUp();
    await turn(0, -9);
    expect(isOpen('Favourites')).toHaveAttribute('aria-current', 'true');
    await turn(1, 1);
    expect(deck.play).not.toHaveBeenCalled();
    await turn(0, 3);
    await turn(1, 9);
    expect(where()).toBe('Piano › Keys › Church organ');
    deck.play.mockClear();
    await turn(1, 1);
    expect(deck.play).not.toHaveBeenCalled();
    await turn(1, -1);
    expect(where()).toBe('Piano › Keys › Grand piano');
  });

  it('do nothing when they have no job, and the last is still the volume', async () => {
    const { deck, turn } = await setUp();
    await turn(2, 1);
    await turn(3, 1);
    expect(deck.play).not.toHaveBeenCalled();
    await turn(4, 1);
    expect(deck.play).toHaveBeenCalledWith({ kind: 'volume', part: 0, value: 0.53 });
  });

  it('change the sound itself again on another page', async () => {
    const { deck, tap, turn } = await setUp();
    await tap('Main');
    expect(said()[1]).toBe('Brightness 50');
    await turn(1, 1);
    expect(deck.play).toHaveBeenLastCalledWith({ kind: 'knob', part: 0, knob: 1, value: 0.53 });
  });

  it('go through what was found, and leave the page with letters', async () => {
    const { tap, turn } = await setUp();
    await tap('Find a sound');
    await tap('K');
    await tap('I');
    expect(said()[0]).toBe('Group Find a sound');
    await turn(1, 2);
    expect(where()).toBe('Piano › Find a sound › Big kick');
    await turn(0, 1);
    expect(isOpen('Favourites')).toHaveAttribute('aria-current', 'true');
  });

  it('are lists with a count on the computer', async () => {
    const { deck, user } = await setUp({});
    const list = (name: string) => screen.getByRole('combobox', { name });
    expect(list('Group')).toHaveDisplayValue(/^Make your own \(\d+\)$/);
    await user.selectOptions(list('Group'), 'Drums (1)');
    expect(list('Group')).toHaveDisplayValue('Drums (1)');
    expect(screen.getByText('1 to pick from')).toBeVisible();
    expect(deck.play).not.toHaveBeenCalled();
    await user.selectOptions(list('Sound'), 'Big kick');
    expect(where()).toBe('Piano › Drums › Big kick');
    expect(list('Sound')).toHaveDisplayValue('Big kick');
  });

  it('are the knobs in the picture of the real deck too', async () => {
    const { user } = await setUp({});
    await user.click(screen.getByRole('button', { name: 'See the real deck' }));
    const knob = (at: number) => screen.getByRole('slider', { name: `Knob ${String(at)}` });
    expect(knob(1)).toHaveAttribute('aria-valuetext', 'Group Make your own');
    knob(1).focus();
    await user.keyboard('{ArrowDown}{ArrowDown}');
    expect(knob(1)).toHaveAttribute('aria-valuetext', 'Group Keys');
    await fireEvent.wheel(knob(2), { deltaY: -1 });
    expect(knob(2)).toHaveAttribute('aria-valuetext', 'Sound Grand piano');
  });
});

it('keeps the group open that somebody looks in while a pad changes', async () => {
  const { deck, tap } = await open();
  await tap('Drums');
  const { parts } = await deck.everything();
  const part = {
    sound: 0,
    knobs: [0.5, 0.6, 0.5, 0.5],
    note: 60,
    volume: 0.6,
    shape: PLAIN,
    movement: STILL,
  };
  deck.tell('parts', parts.with(0, part));
  await waitFor(() => {
    expect(shown().getByText('This sound').textContent).toContain('60');
  });
  expect(names()).toEqual(['Big kick']);
});

it('says news on the page with sounds, where there is no other hint', async () => {
  const { deck } = await open();
  expect(shown().getByRole('status').textContent.trim()).toBe('');
  deck.tell('control', { kind: 'press', button: 'click' });
  await waitFor(() => {
    expect(shown().getByRole('status')).toHaveTextContent('The click is off');
  });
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
    await tap('Clear');
    expect(names()).toHaveLength(8);
    await tap('◀ Groups');
    expect(where()).toBe('Piano › Drums › Big kick');
    expect(shown().getByRole('button', { name: 'Drums' })).toHaveFocus();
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
    await tap(MARK);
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
    await ok(MARK);
    expect(isMarked()).toBe('true');
  });
});

it('is in both lists of help, with the names the buttons have', async () => {
  const { tap } = await open();
  const named = ['Find a sound', 'Favourites', '☆ Favourite'];
  [GUIDES, DECK_GUIDES].forEach((guides) => {
    const text = guides.flatMap(({ steps }) => steps).join(' ');
    named.forEach((name) => {
      expect(text).toContain(name);
    });
  });
  await tap('Favourites');
  expect(shown().getByRole('button', { name: 'Find a sound' })).toBeVisible();
});
