import { fireEvent, waitFor } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { OWN } from './ready';
import { createStore, onScreen } from './test/app';
import {
  buttonsIn,
  familiesShown,
  inTurn,
  labelOf,
  laidOut,
  list,
  open,
  openSounds,
  part,
  playing,
  press,
  reachable,
  soundsShown,
  where,
} from './test/choosing';
import { PRESETS, REAL, startingOff } from './test/real-sounds';

/** Every sound is looked at, one after another. */
const LONG = { timeout: 120_000 };

const namesIn = (off: readonly string[], group?: string) =>
  PRESETS.filter((one) => !off.includes(one.switchId) && (!group || one.group === group)).map(
    ({ name }) => name,
  );

afterEach(() => {
  vi.restoreAllMocks();
});

describe.each([
  ['every switch on', []],
  ['two switches off', ['beepbox', 'games']],
] as const)('with %s', (_, off) => {
  const start = { ...startingOff(...off), parts: playing() };

  it('every sound that is on shows once, by touch', LONG, async () => {
    await openSounds(start);
    const seen = await inTurn(REAL.groups, async ({ name, presets }) => {
      await press(name);
      const starters = soundsShown();
      expect(starters.length).toBeGreaterThan(3);
      const inFamilies = await inTurn(familiesShown(), async (family) => {
        await press(family);
        const more = soundsShown().slice(starters.length);
        expect(family).toMatch(new RegExp(`, ${String(more.length)} more$`));
        const families = more.map((one) => presets.find((it) => it.name === one)?.family);
        expect(new Set(families).size).toBe(1);
        await press(family);
        expect(soundsShown()).toEqual(starters);
        return more;
      });
      const all = [...starters, ...inFamilies.flat()];
      expect(all).toEqual(namesIn(off, name));
      return all;
    });
    expect(seen.flat()).toEqual(namesIn(off));
  });

  it('the knobs go through all of them, and open their family', LONG, async () => {
    const { session, turn } = await openSounds(start);
    await inTurn(REAL.groups, async ({ name }) => {
      await press(name);
      const all = namesIn(off, name);
      // The piano plays the first of them already.
      const next = name === 'Keys' ? all.slice(1) : all;
      const seen = await inTurn(next, async () => {
        await turn(1, 1);
        const now = session.nameFor(0) ?? '';
        const button = onScreen().getByRole('button', { name: now });
        expect(button).toHaveAttribute('aria-pressed', 'true');
        return now;
      });
      expect(seen).toEqual(next);
      await turn(1, 1);
      expect(session.nameFor(0)).toBe(all.at(-1));
    });
  });

  it('the arrows come to all of them', LONG, async () => {
    await openSounds(start);
    const rect = vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect');
    const missedIn = async (group: string, family: string) => {
      if (family) await press(family);
      const places = laidOut();
      rect.mockImplementation(function (this: HTMLElement) {
        return places.get(this) ?? new DOMRect(-9999, -9999, 0, 0);
      });
      const reached = reachable(onScreen().getByRole('button', { name: group }));
      const missed = buttonsIn(list()).filter((it) => !reached.has(it));
      if (family) await press(family);
      return missed.map(labelOf);
    };
    const missed = await inTurn(REAL.groups, async ({ name }) => {
      await press(name);
      return inTurn(['', ...familiesShown()], (family) => missedIn(name, family));
    });
    expect(missed.flat(2)).toEqual([]);
  });

  it('Find has all of them, and says which are switched off', LONG, async () => {
    const { deck } = await openSounds(start);
    await press('Find a sound');
    const ready = buttonsIn(list()).filter(
      (it) => !/, (My samples|Make your own)$/.test(labelOf(it)),
    );
    expect(ready.map(labelOf)).toEqual(PRESETS.map(({ name, group }) => `${name}, ${group}`));
    const on = ready.filter((it) => !it.textContent.includes('switched off'));
    expect(on).toHaveLength(namesIn(off).length);
    deck.play.mockClear();
    await press('Banjo, Plucked');
    expect(deck.play).toHaveBeenCalledWith(expect.objectContaining({ kind: 'ready', part: 0 }));
    expect(where()).toBe('Piano › Find a sound › Banjo');
    // What plays now always shows, also when it is hidden.
    await press('◀ Groups');
    expect(where()).toBe('Piano › Plucked › Banjo');
    expect(onScreen().getByRole('button', { name: 'Banjo' })).toHaveAttribute(
      'aria-pressed',
      'true',
    );
  });
});

describe('a group', () => {
  it('names the first button of every block, where the arrows jump to when they are held', async () => {
    await openSounds();
    await press('Plucked');
    await press(/^Guitars,/);
    const marked = buttonsIn(list()).filter((it) => 'block' in it.dataset);
    expect(marked.map((it) => [it.dataset.block, labelOf(it)])).toEqual([
      ['Plucked', soundsShown()[0]],
      ['More plucked', familiesShown()[0]],
      ['Guitars', 'Muted guitar'],
    ]);
  });

  it('lets somebody look in another family while the sound that plays is in one', async () => {
    await openSounds({ ...REAL, parts: playing(part('Rock organ')) });
    expect(where()).toBe('Piano › Keys › Rock organ');
    expect(soundsShown()).toContain('Rock organ');
    await press(/^Pianos,/);
    expect(soundsShown()).toContain('Concert piano');
    expect(soundsShown()).not.toContain('Rock organ');
    await press('Bass');
    await press('Keys');
    expect(soundsShown()).toContain('Rock organ');
  });

  /** Rows of three on the smallest screen, where only a few of them fit. */
  const [ROW, HIGH, FITS] = [49, 44, 218];
  const layOut = () => {
    const topOf = (element: HTMLElement) =>
      element.parentElement === list()
        ? Math.floor((laidOut().get(element)?.top ?? 0) / 20) * ROW
        : 0;
    vi.spyOn(HTMLElement.prototype, 'offsetTop', 'get').mockImplementation(function (
      this: HTMLElement,
    ) {
      return topOf(this);
    });
    vi.spyOn(HTMLElement.prototype, 'offsetHeight', 'get').mockReturnValue(HIGH);
    vi.spyOn(HTMLElement.prototype, 'clientHeight', 'get').mockReturnValue(FITS);
  };
  const isInView = (element: HTMLElement) => {
    const top = element.offsetTop - list().scrollTop;
    return top >= 0 && top + HIGH <= FITS;
  };

  it.each(['One string', 'Reeds'])(
    'shows the first sounds of %s when that is opened',
    async (family) => {
      layOut();
      await openSounds();
      await press('Strings, brass');
      await press(new RegExp(`^${family},`));
      await waitFor(() => {
        expect(list().scrollTop).toBeGreaterThan(0);
      });
      const first = PRESETS.find((one) => one.family === family && !one.isStarter)?.name ?? '';
      expect(isInView(onScreen().getByRole('button', { name: first }))).toBe(true);
      expect(isInView(onScreen().getByRole('heading', { name: family }))).toBe(true);
    },
  );

  it.each(['Contrabass', 'Shehnai', 'Hills'])('shows %s when that plays', async (name) => {
    layOut();
    await openSounds({ ...REAL, parts: playing(part(name)) });
    await waitFor(() => {
      expect(list().scrollTop).toBeGreaterThan(0);
    });
    expect(isInView(onScreen().getByRole('button', { name }))).toBe(true);
  });

  it('has the synths under the names of their switches', async () => {
    await openSounds();
    await press(OWN);
    const names = [...list().querySelectorAll('h3')].map((it) => it.textContent);
    expect(names).toEqual(REAL.switches.map(({ name }) => name));
    expect(soundsShown()).toHaveLength(REAL.sounds.length);
  });

  it('has a star at the sounds that are favorites', async () => {
    await openSounds();
    await press('Keys');
    await press('Jazz organ');
    await press('Favorite');
    expect(onScreen().getByRole('button', { name: 'Jazz organ' })).toHaveTextContent(
      'Jazz organ ★',
    );
  });
});

it('all favorites from before come back, also those that moved or are off', LONG, async () => {
  const kept = [
    ...PRESETS.map(({ name }) => ({ list: 'ready', name })),
    ...REAL.sounds.map(({ name }) => ({ list: 'own', name })),
  ];
  const store = createStore({
    favourites: JSON.stringify(kept),
    shows: JSON.stringify(Object.fromEntries(REAL.switches.map(({ id }) => [id, false]))),
  });
  await openSounds(REAL, store);
  await press('Favorites');
  expect(soundsShown()).toEqual([
    ...PRESETS.map(({ name, group }) => `${name}, ${group}`),
    ...REAL.sounds.map(({ name }) => `${name}, ${OWN}`),
  ]);
  await press('Ocarina, Strings, brass');
  expect(where()).toBe('Piano › Favorites › Ocarina');
});

describe('twice as many sounds', () => {
  /** Sounds that nobody made yet, with other names and other knobs. */
  const groups = REAL.groups.map((group) => ({
    ...group,
    presets: [
      ...group.presets,
      ...group.presets.map((one) => ({
        ...one,
        name: `${one.name} again`,
        knobs: one.knobs.map((value) => value * 0.9 + 0.01),
        isStarter: false,
      })),
    ],
  }));
  const many = { ...REAL, groups, parts: playing() };
  const timed = async (then: () => Promise<unknown>) => {
    const from = performance.now();
    await then();
    return performance.now() - from;
  };
  /** Far more than it takes, so that only what grows much too fast is seen, on a slow computer too. */
  const SOON = 4_000;

  it('open, are found and are turned through soon', LONG, async () => {
    const all = groups.flatMap(({ presets }) => presets.map(({ name }) => name));
    expect(all.length).toBeGreaterThan(600);
    const favourites = JSON.stringify(all.map((name) => ({ list: 'ready', name })));
    const { session, turn } = await open(many, createStore({ favourites }));
    expect(await timed(() => press('Sounds'))).toBeLessThan(SOON);
    expect(await timed(() => inTurn(groups, ({ name }) => press(name)))).toBeLessThan(SOON);
    await press('Keys');
    const clicks = Array.from({ length: 30 });
    expect(await timed(() => inTurn(clicks, () => turn(1, 1)))).toBeLessThan(SOON);
    expect(session.nameFor(0)).toBe(groups[0]?.presets[30]?.name);
    await press('Find a sound');
    // Every letter draws a long list, which is slow in a pretend window.
    const letters = ['S', 'O', 'F', 'T'];
    expect(await timed(() => inTurn(letters, (letter) => press(letter)))).toBeLessThan(5 * SOON);
    expect(soundsShown()).toContain('Soft piano again, Keys');
  });

  it('are put on the shelf once, and not for every group, pad and favorite', async () => {
    const { session } = await openSounds(many);
    const { index } = session.shelf;
    await press('Bass');
    await press('Slap bass');
    await press('Favorite');
    await press('Menu');
    await press('Settings');
    await press(/^Which sounds show/);
    await fireEvent.click(onScreen().getByRole('switch', { name: 'BeepBox FM' }));
    await press('Main');
    expect(session.shelf.off).toEqual(['beepbox']);
    expect(session.shelf.index).toBe(index);
  });
});
