import { waitFor } from '@testing-library/svelte';
import { tick } from 'svelte';
import { describe, expect, it } from 'vitest';
import { PLAIN } from './shape';
import { createStore, onScreen } from './test/app';
import {
  inTurn,
  openSounds,
  part,
  playing,
  press,
  soundsShown,
  status,
  where,
} from './test/choosing';
import { PRESETS, REAL } from './test/real-sounds';

const TURNED = part('Grand piano', {
  knobs: [part('Grand piano').knobs[0] ?? 0, 0.81, 0.23, 0.64],
  shape: { ...PLAIN, attack: 0.4, cutoff: 0.3 },
  movement: { what: 0.3, amount: 0.7, speed: 0.2, kind: 0.9 },
  volume: 0.35,
});
const back = () => onScreen().queryByRole('button', { name: /^Back to/ });

describe('the way back to the sound somebody came with', () => {
  it('has its knobs, its shape and its movement, after however many others', async () => {
    const { deck, session } = await openSounds({ ...REAL, parts: playing(TURNED) });
    expect(back()).not.toBeInTheDocument();
    expect(status()).toBe('Touch a sound to hear it');
    const before = where();
    await press('Bass');
    await press('Slap bass');
    await press('Leads');
    await press('Hoover');
    await press('Supersaw');
    expect(status()).toBe('You hear it now. It stays when you leave this page');
    expect(session.parts[0]).not.toEqual(TURNED);
    deck.play.mockClear();
    await press(/^Back to/);
    expect(deck.play).toHaveBeenCalledWith({ kind: 'part', part: 0, to: TURNED });
    expect(deck.play).toHaveBeenCalledWith(expect.objectContaining({ kind: 'noteOn', part: 0 }));
    expect(session.parts[0]).toEqual(TURNED);
    expect(where()).toBe(before);
    expect(back()).not.toBeInTheDocument();
  });

  it('leaves the frame beside it when OK pressed it, so another OK stays on the page', async () => {
    const { deck, session } = await openSounds({ ...REAL, parts: playing(TURNED) });
    await press('Bass');
    await press('Slap bass');
    back()?.focus();
    deck.tapButton('ok');
    await waitFor(() => {
      expect(back()).not.toBeInTheDocument();
    });
    deck.tapButton('ok');
    await tick();
    expect(session.side).toBe('sounds');
    expect(onScreen().getByRole('button', { name: 'Favorite' })).toHaveFocus();
  });

  it('is there for every pad by itself', async () => {
    const parts = playing(TURNED, part('Banjo', { note: 40 }), part('Snare', { note: 41 }));
    const { session } = await openSounds({ ...REAL, parts });
    const goTo = async (pad: number) => {
      session.hearPart(pad);
      await tick();
    };
    await press('Bass');
    await press('Slap bass');
    await goTo(1);
    expect(back()).not.toBeInTheDocument();
    await press('Drums');
    await press('Kick');
    expect(back()).toHaveTextContent('Back to Banjo');
    await goTo(0);
    await press(/^Back to/);
    expect(session.parts.slice(0, 2)).toEqual([TURNED, part('Kick', { note: 40 })]);
    await goTo(1);
    await press('Back to Banjo');
    expect(session.parts.slice(0, 3)).toEqual(parts.slice(0, 3));
  });

  it('is gone when somebody leaves the page, because then the new sound stays', async () => {
    await openSounds({ ...REAL, parts: playing(TURNED) });
    await press('Bass');
    await press('Slap bass');
    await press('Main');
    await press('Sounds');
    expect(where()).toBe('Piano › Bass › Slap bass');
    expect(back()).not.toBeInTheDocument();
  });

  it('asks the deck for the effect it had, because its number can be another one by now', async () => {
    const through = { rig: 1, share: 1 };
    const strip = { place: 0.5, echo: 0, reverb: 0, through };
    const old = { ...TURNED, strip };
    const { deck, session } = await openSounds({ ...REAL, parts: playing(old) });
    await press('Bass');
    await press('Slap bass');
    await press(/^Back to/);
    await waitFor(() => {
      expect(deck.dress).toHaveBeenCalledWith([[0, old]], true);
    });
    await waitFor(() => {
      expect(session.parts[0]).toEqual(old);
    });
    await press('Bass');
    await press('Slap bass');
    const moved = { ...old, strip: { ...strip, through: { rig: 2, share: 1 } } };
    deck.dress.mockImplementationOnce(() =>
      Promise.resolve({ parts: session.parts.with(0, moved), song: session.tape.song }),
    );
    await press(/^Back to/);
    await waitFor(() => {
      expect(session.parts[0]).toEqual(moved);
    });
  });

  /** The piano plays a recording, and somebody comes back to look for another sound. */
  const withSample = async () => {
    const opened = await openSounds({ ...REAL, parts: playing(TURNED) });
    await press('My samples');
    await waitFor(() => {
      expect(soundsShown()).toContain('Door');
    });
    await press('Door');
    await waitFor(() => {
      expect(where()).toContain('Door');
    });
    await press('Main');
    await press('Sounds');
    await press('Bass');
    await press('Slap bass');
    return opened;
  };

  it('gets a sample again that the song let go of', async () => {
    const { deck, session } = await withSample();
    deck.setKept([{ id: 5, name: 'Rust', part: part('Violin'), problem: null }]);
    await session.mine.look();
    await press('My sounds');
    await press('Rust');
    await waitFor(() => {
      expect(where()).toContain('Rust');
    });
    expect(session.tape.song.samples).toEqual([]);
    await press('Back to Door');
    await waitFor(() => {
      expect(where()).toContain('Door');
    });
    expect(session.parts[0]?.sample?.id).toBe(7);
    expect(session.tape.song.samples.map(({ id }) => id)).toEqual([7]);
  });

  it('comes after a sound that is still on its way', async () => {
    const { deck, session } = await openSounds({ ...REAL, parts: playing(TURNED) });
    await press('Bass');
    await press('Slap bass');
    await press('My samples');
    await waitFor(() => {
      expect(soundsShown()).toContain('Door');
    });
    const use = deck.useSample.getMockImplementation();
    let arrive: () => void = () => undefined;
    const arrived = new Promise<void>((done) => {
      arrive = done;
    });
    deck.useSample.mockImplementationOnce(async (...of) => {
      await arrived;
      if (!use) throw new Error('there is no deck');
      return use(...of);
    });
    await press('Door');
    await press(/^Back to/);
    arrive();
    await waitFor(() => {
      expect(session.sampling.isBusy).toBe(false);
    });
    expect(session.parts[0]).toEqual(TURNED);
  });

  it('says why when the old sound can not come back', async () => {
    const { deck, session } = await withSample();
    deck.dress.mockRejectedValueOnce(new Error('there is no room'));
    await press('Back to Door');
    await waitFor(() => {
      expect(status()).toContain('Not back: Error: there is no room');
    });
    expect(session.nameFor(0)).toBe('Slap bass');
  });
});

describe('the sounds that were chosen last', () => {
  it('are the last of every pad, the newest first, and no song knows of them', async () => {
    const store = createStore();
    const { deck, session } = await openSounds(REAL, store);
    const song = JSON.stringify(session.tape.song);
    await press('Bass');
    await press('Slap bass');
    await press('Pure bass');
    session.hearPart(3);
    await tick();
    await press('Drums');
    await press('Snare');
    await press('Recent');
    // The list stays as it is while somebody looks at it.
    expect(soundsShown()).toEqual([]);
    await press('Main');
    await press('Sounds');
    await press('Recent');
    expect(soundsShown()).toEqual(['Snare, Drums', 'Pure bass, Bass']);
    await press('Pure bass, Bass');
    expect(where()).toBe('Pad 3 › Bass › Pure bass');
    expect(soundsShown()).toEqual(['Snare, Drums', 'Pure bass, Bass']);
    // It is kept at once, because the power can go off at any moment.
    expect(JSON.parse(store.getItem('recent') ?? '')).toEqual([
      { list: 'ready', name: 'Pure bass' },
      { list: 'ready', name: 'Snare' },
    ]);
    expect(deck.edit).not.toHaveBeenCalled();
    expect(deck.dress).not.toHaveBeenCalled();
    expect(JSON.stringify(session.tape.song)).toBe(song);
  });

  it('are twelve, and none that somebody went back from', async () => {
    const { session } = await openSounds({ ...REAL, parts: playing() });
    const names = PRESETS.filter(({ group, isStarter }) => isStarter && group === 'Keys');
    const others = PRESETS.filter(({ group, isStarter }) => isStarter && group === 'Bass');
    const all = [...names.slice(1, 8), ...others.slice(0, 7)];
    await inTurn(all, async ({ name, group }) => {
      await press(group);
      await press(name);
      await press('Main');
      await press('Sounds');
    });
    await press('Leads');
    await press('Hoover');
    await press(/^Back to/);
    await press('Main');
    const { recent = [], index } = session.shelf;
    expect(recent.map(({ at }) => index.presets[at]?.name)).toEqual(
      all
        .map(({ name }) => name)
        .toReversed()
        .slice(0, 12),
    );
  });
});
