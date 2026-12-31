import { fireEvent } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import type { Store } from './buttons.svelte';
import { createStore, onScreen } from './test/app';
import {
  inTurn,
  labelOf,
  open,
  openSounds,
  part,
  playing,
  press,
  soundsShown,
  status,
} from './test/choosing';
import { PRESETS, REAL, startingOff } from './test/real-sounds';

const switchCalled = (name: string) => onScreen().getByRole('switch', { name });
const toggle = async (...names: readonly string[]) => {
  await press('Menu');
  await press('Settings');
  await press(/^Which sounds show/);
  await inTurn(names, (name) => fireEvent.click(switchCalled(name)));
};

describe('which sounds show', () => {
  it('starts with all of them, and says how many each switch has', async () => {
    const { deck } = await open();
    await press('Menu');
    await press('Settings');
    const page = onScreen().getByRole('button', { name: /^Which sounds show/ });
    expect(page).toHaveTextContent('All of them');
    await fireEvent.click(page);
    const switches = onScreen().getAllByRole('switch');
    expect(switches.map(labelOf)).toEqual(REAL.switches.map(({ name }) => name));
    const counts = switches.map((it) => Number(/· (\d+)/.exec(it.textContent)?.[1]));
    expect(counts.reduce((sum, count) => sum + count, 0)).toBe(PRESETS.length);
    // Nothing has to be looked up as long as every switch starts on.
    expect(deck.synthsUsed).not.toHaveBeenCalled();
  });

  it('hides sounds, remembers it, and brings them back', async () => {
    const store = createStore();
    const first = await open(REAL, store);
    await toggle('BeepBox FM');
    expect(switchCalled('BeepBox FM')).toHaveAttribute('aria-checked', 'false');
    await press('All settings');
    expect(onScreen().getByRole('button', { name: /^Which sounds show/ })).toHaveTextContent(
      '8 of 9 kinds are on',
    );
    first.unmount();
    await openSounds(REAL, store);
    await press('Plucked');
    expect(soundsShown()).not.toContain('Banjo');
    const hidden = PRESETS.filter((one) => one.group === 'Plucked' && one.switchId === 'beepbox');
    const text = `${String(hidden.length)} more are switched off`;
    expect(onScreen().getByText(text)).toBeVisible();
    await press('Which sounds show');
    await fireEvent.click(switchCalled('BeepBox FM'));
    await press('Sounds');
    await press('Plucked');
    expect(soundsShown()).toContain('Banjo');
  });

  it('leaves everything playing with every switch off, and says how to get it back', async () => {
    const parts = playing(part('Violin'), part('Banjo'), part('Game beep'), part('Snare'));
    const store = createStore({ favourites: '[{"list":"ready","name":"Trumpet"}]' });
    const { deck, session } = await open({ ...REAL, parts }, store);
    await toggle(...REAL.switches.map(({ name }) => name));
    expect(session.showing.off).toHaveLength(9);
    const names = [0, 1, 2, 3].map((at) => session.nameFor(at));
    expect(names).toEqual(['Violin', 'Banjo', 'Game beep', 'Snare']);
    expect(session.parts).toEqual(parts);
    expect(deck.dress).not.toHaveBeenCalled();
    expect(deck.edit).not.toHaveBeenCalled();
    session.hitPad('test', 1);
    expect(deck.play).toHaveBeenLastCalledWith(
      expect.objectContaining({ kind: 'noteOn', part: 1 }),
    );
    deck.play.mockClear();
    await press('Sounds');
    await press('Keys');
    const keys = PRESETS.filter(({ group }) => group === 'Keys').length;
    const all = `All ${String(keys)} sounds of this group are switched off`;
    expect(onScreen().getByText((text) => text.startsWith(all))).toBeVisible();
    await press('Favorites');
    await press('Trumpet, Strings, brass');
    expect(deck.play).toHaveBeenCalledWith(expect.objectContaining({ kind: 'ready' }));
    await press('Keys');
    await press('Which sounds show');
    await fireEvent.click(switchCalled('FM synths'));
    await press('Sounds');
    await press('Keys');
    expect(soundsShown()).toContain('Grand piano');
  });

  it('goes past what is hidden with Next and Previous', async () => {
    const { session } = await open({ ...REAL, parts: playing() });
    await toggle('BeepBox FM', 'Big synths', 'Dance synths');
    const isOn = (id: string) => !['beepbox', 'big', 'dance'].includes(id);
    const all = PRESETS.filter(({ switchId }) => isOn(switchId)).map(({ name }) => name);
    const seen = Array.from({ length: 40 }, () => {
      session.commands.nextSound();
      return session.nameFor(0);
    });
    expect(seen).toEqual(all.slice(1, 41));
    session.commands.previousSound();
    expect(session.nameFor(0)).toBe(all[39]);
  });

  it('is refused while the deck is locked, but Favorites and Recent work', async () => {
    const { session } = await open({ ...REAL, stage: { isLive: true, isLocked: true } });
    await toggle('BeepBox FM');
    expect(switchCalled('BeepBox FM')).toHaveAttribute('aria-checked', 'true');
    expect(status()).toBe('Not changed: it is locked. Turn the lock off in Settings, Playing live');
    expect(session.showing.off).toEqual([]);
    await press('Sounds');
    await press('Bass');
    await press('Slap bass');
    await press('Favorite');
    await press('Main');
    await press('Sounds');
    await press('Recent');
    expect(soundsShown()).toEqual(['Slap bass, Bass']);
    await press('Favorites');
    expect(soundsShown()).toEqual(['Slap bass, Bass']);
  });

  it.each(['{', '7', 'null', '[]', '"off"', '{"beepbox":"no","games":0,"fm":null}'])(
    'is as it starts when what was kept is damaged: %s',
    async (text) => {
      const store = createStore({ shows: text, showsAtFirst: text, recent: text });
      const { session } = await openSounds(REAL, store);
      expect(session.showing.off).toEqual([]);
      await press('Recent');
      expect(onScreen().getByText(/^Nothing yet\./)).toBeVisible();
    },
  );
});

describe('a switch that starts off from a new version on', () => {
  const BEEPBOX = 54;
  const NEW = startingOff('beepbox');
  /** What is off for somebody with these settings who has something with these synths. */
  const offFor = async (store: Store, used: readonly number[] | string, how = NEW) => {
    const { session, unmount } = await open(how, store, () =>
      typeof used === 'string' ? Promise.reject(new Error(used)) : Promise.resolve(used),
    );
    const { off } = session.showing;
    unmount();
    return off;
  };

  it('is off for somebody who has nothing with it', async () => {
    expect(await offFor(createStore(), [1, 3])).toEqual(['beepbox']);
  });

  it('stays on for somebody who has a song, a pad or a kept sound with it', async () => {
    expect(await offFor(createStore(), [1, BEEPBOX])).toEqual([]);
  });

  it('stays on for somebody who has a favorite of it', async () => {
    const store = createStore({ favourites: '[{"list":"ready","name":"Banjo"}]' });
    expect(await offFor(store, [])).toEqual([]);
  });

  it('stays on for somebody who ever touched a switch', async () => {
    expect(await offFor(createStore({ shows: '{"games":true}' }), [])).toEqual([]);
  });

  it('stays on while nobody can say what is used, and is asked again', async () => {
    const store = createStore();
    expect(await offFor(store, 'a file is damaged')).toEqual([]);
    expect(await offFor(store, [])).toEqual(['beepbox']);
  });

  it('is decided only once, whatever is used later', async () => {
    const [off, on] = [createStore(), createStore()];
    await offFor(off, []);
    await offFor(on, [BEEPBOX]);
    expect(await offFor(off, [BEEPBOX])).toEqual(['beepbox']);
    expect(await offFor(on, [])).toEqual([]);
  });

  it('is on for everybody when it starts on again, unless they turned it off', async () => {
    const store = createStore();
    await offFor(store, []);
    expect(await offFor(store, [], REAL)).toEqual([]);
    const chosen = createStore({ shows: '{"beepbox":false}' });
    expect(await offFor(chosen, [], REAL)).toEqual(['beepbox']);
  });
});
