import { fireEvent, screen, waitFor, within } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import { aboutRow, rowsOf, volumeAfter } from './layering.svelte';
import { EMPTY } from './song';
import type { Unclear } from './off-screen';
import { ALL_ON_SCREEN, button, inMore } from './test/app';
import { NEW_LAYER } from './test/fake-deck';
import { openKnobs } from './test/open-knobs';
import type { Layer } from './types/Layer';

const openLayers = async (hidden?: readonly Unclear[]) => {
  const opened = await openKnobs(true, {}, hidden);
  opened.deck.addLayer();
  opened.deck.addLayer();
  await opened.user.click(button('Build'));
  await inMore(opened.user, 'Layers');
  const row = (name: string) => screen.getByRole('group', { name });
  return {
    ...opened,
    row,
    pick: (name: string) =>
      opened.user.click(within(row(name)).getByRole('button', { name: / [0-9]+/ })),
  };
};
const volumes = async (deck: Awaited<ReturnType<typeof openKnobs>>['deck']) => {
  const { song } = await deck.everything();
  return [song.beat, ...song.layers].map(({ volume }) => volume);
};

describe('a volume that is turned', () => {
  it.each([
    { from: 1, by: 0.1, to: 1.1 },
    { from: 0.95, by: 0.1, to: 1 },
    { from: 1.05, by: -0.1, to: 1 },
    { from: 1, by: -0.02, to: 0.98 },
    { from: 0.05, by: -0.1, to: 0 },
    { from: 1.95, by: 0.1, to: 2 },
    { from: 0.3, by: 0, to: 0.3 },
  ])('goes from $from by $by to $to', ({ from, by, to }) => {
    expect(volumeAfter(from, by)).toBe(to);
  });

  it('always comes back to where it was made, from every place and with every step', () => {
    const steps = [0.02, 0.05, 0.1, 0.3];
    const places = Array.from({ length: 201 }, (_, at) => at / 100);
    steps.forEach((step) => {
      places.forEach((from) => {
        const by = from < 1 ? step : -step;
        const way = Array.from({ length: 120 }).reduce<readonly number[]>(
          (all) => [...all, volumeAfter(all.at(-1) ?? from, by)],
          [from],
        );
        expect(way, `from ${String(from)} by ${String(by)}`).toContain(1);
        expect(way.every((one) => one >= 0 && one <= 2)).toBe(true);
      });
    });
  });
});

describe('the page Layers', () => {
  it('shows the beat first, then every layer of the part', () => {
    const layers = [{ ...NEW_LAYER, sounds: ['Organ'], muted: true }, NEW_LAYER];
    expect(rowsOf({ ...EMPTY, layers }).map(({ name, muted }) => [name, muted])).toEqual([
      ['Beat', false],
      ['1 Organ', true],
      ['2 Empty', false],
    ]);
  });

  it('changes the volume of only the chosen one, by touch', async () => {
    const { deck, user, pick } = await openLayers();
    await pick('2 Organ');
    await user.click(button('Louder'));
    await user.click(button('Louder'));
    await user.click(button('Softer'));
    await waitFor(async () => {
      expect(await volumes(deck)).toEqual([1, 1, 1.1]);
    });
    await pick('Beat');
    await user.click(button('Softer'));
    await waitFor(async () => {
      expect(await volumes(deck)).toEqual([0.9, 1, 1.1]);
    });
  });

  it('counts every quick turn of the knob, and stops as loud as it was made', async () => {
    const { deck, turn, names } = await openLayers();
    expect(names().slice(0, 3)).toEqual(['Layer', 'How loud', 'Heard']);
    turn(0, 1);
    turn(1, -3);
    turn(1, -2);
    await waitFor(async () => {
      expect((await volumes(deck))[1]).toBeLessThan(0.95);
    });
    turn(1, 90);
    await waitFor(async () => {
      expect(await volumes(deck)).toEqual([1, 1, 1]);
    });
  });

  it('changes the layer that was chosen at each press, however quick the next one is', async () => {
    const { deck, session } = await openLayers();
    const { layering } = session;
    layering.choose(1);
    const [first, second] = [layering.louder(1), layering.louder(1)];
    layering.choose(2);
    await Promise.all([first, second]);
    expect(await volumes(deck)).toEqual([1, 1.2, 1]);
    await Promise.all([layering.toggle(1), layering.toggle(2)]);
    expect(layering.rows.map(({ muted }) => muted)).toEqual([false, true, true]);
  });

  it('never changes another layer that got the number of one that was taken out', async () => {
    const { deck, session } = await openLayers();
    const { layering } = session;
    layering.choose(1);
    await Promise.all([layering.remove(), layering.louder(1)]);
    expect(await volumes(deck)).toEqual([1, 1]);
  });

  it('does not say that it is as loud everywhere when that was refused', async () => {
    const { deck, session } = await openLayers();
    deck.edit.mockRejectedValueOnce('it is locked');
    await session.layering.everywhere();
    expect(session.message).toBe('Not done: it is locked');
  });

  it('has the same numbers beside the screen and on it', async () => {
    const { deck, user } = await openKnobs(false);
    deck.addLayer();
    await user.click(button('Layers'));
    // The volume of everything is beside it, so this one has another name.
    const slider = screen.getByRole('slider', { name: 'How loud' });
    expect(slider).toHaveValue('100');
    await fireEvent.input(slider, { target: { value: '160' } });
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'loudness', layer: null, volume: 1.6 });
    expect(
      await within(screen.getByRole('group', { name: 'Beat' })).findByText('160'),
    ).toBeVisible();
    await waitFor(() => {
      expect(slider).toHaveValue('160');
    });
  });

  it('turns the beat and a layer off and on', async () => {
    const { deck, user, turn, row } = await openLayers();
    await user.click(within(row('Beat')).getByRole('button', { name: 'Beat is on' }));
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'mute', layer: null, muted: true });
    await user.click(await within(row('Beat')).findByRole('button', { name: 'Beat is off' }));
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'mute', layer: null, muted: false });
    turn(0, 1);
    turn(3, -1);
    await within(row('1 Organ')).findByRole('button', { name: '1 Organ is off' });
    const asked = deck.edit.mock.calls.length;
    turn(3, -1);
    await waitFor(() => {
      expect(deck.edit).toHaveBeenCalledTimes(asked);
    });
  });

  it('is heard only in the last bar, or in all others, for a fill', async () => {
    const { deck, session, user, turn, row } = await openLayers();
    turn(3, 2);
    await within(row('Beat')).findByText('not in the last bar');
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'when', layer: null, when: 'notLastBar' });
    turn(0, 1);
    turn(3, 1);
    await within(row('1 Organ')).findByText('last bar only');
    expect(session.dials.find(({ name }) => name === 'Heard')?.text).toBe('Last bar only');
    await user.click(within(row('1 Organ')).getByRole('button', { name: '1 Organ is on' }));
    await user.click(await within(row('1 Organ')).findByRole('button', { name: '1 Organ is off' }));
    expect(within(row('1 Organ')).getByText('last bar only')).toBeVisible();
    turn(3, -9);
    await within(row('1 Organ')).findByRole('button', { name: '1 Organ is off' });
    turn(3, 1);
    await within(row('1 Organ')).findByRole('button', { name: '1 Organ is on' });
    expect(within(row('1 Organ')).queryByText('last bar only')).toBeNull();
  });

  it('takes a layer out, but never the beat and never during a recording', async () => {
    const { deck, session, user, pick } = await openLayers();
    expect(screen.queryByRole('button', { name: 'Take this layer out' })).toBeNull();
    await pick('2 Organ');
    await session.tape.toggleRecord();
    await user.click(button('Take this layer out'));
    expect(session.message).toBe('Finish the recording first');
    await session.tape.toggleRecord();
    await user.click(button('Take this layer out'));
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'removeLayer', layer: 1 });
    await waitFor(() => {
      expect(session.layering.rows).toHaveLength(2);
    });
    expect(session.layering.at).toBe(1);
  });

  describe('splits a layer by sound', () => {
    const SOUNDS = ['Kick', 'Open hat', 'Kick', 'Marimba'];
    const PLAYED: Layer = {
      ...NEW_LAYER,
      volume: 0.7,
      when: 'lastBar',
      sounds: ['Kick', 'Marimba', 'Open hat'],
      notes: SOUNDS.map((sound, at) => ({
        at: at * 240,
        length: 240,
        note: 60,
        loudness: 1,
        sound,
        part: 0,
        chance: 100,
      })),
    };
    const openPlayed = async () => {
      const opened = await openLayers();
      opened.deck.putLayer(PLAYED);
      await waitFor(() => {
        expect(opened.session.layering.rows).toHaveLength(4);
      });
      return opened;
    };
    const splitButton = () => screen.queryByRole('button', { name: 'Split by sound' });

    it('gives every sound a layer in the order they are heard, and one Undo makes it one', async () => {
      const { deck, session, user, pick } = await openPlayed();
      await pick('3 Kick, Marimba, Open hat');
      await user.click(button('Split by sound'));
      expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'split', layer: 2 });
      await screen.findByText('It is 3 layers now. Undo makes it one again');
      const names = () => session.layering.rows.map(({ name }) => name);
      expect(names().slice(3)).toEqual(['3 Kick', '4 Open hat', '5 Marimba']);
      expect(session.layering.rows.slice(3).map(aboutRow)).toEqual(
        Array.from({ length: 3 }, () => 'last bar only'),
      );
      expect(session.layering.row?.name).toBe('3 Kick');
      expect(splitButton()).toBeNull();
      await session.tape.undo();
      expect(names()).toEqual(['Beat', '1 Organ', '2 Organ', '3 Kick, Marimba, Open hat']);
    });

    it('gives the theremin a layer of its own when it was played with one chord', async () => {
      const { deck, session, user, pick } = await openLayers();
      const [first] = PLAYED.notes;
      if (!first) throw new Error('no note');
      deck.putLayer({
        ...PLAYED,
        sounds: ['Dreamy chord', 'Theremin'],
        notes: [{ ...first, sound: 'Dreamy chord' }],
        lines: [[{ at: 0, pitch: 60, volume: 0.5 }]],
      });
      await waitFor(() => {
        expect(session.layering.rows).toHaveLength(4);
      });
      await pick('3 Dreamy chord, Theremin');
      await user.click(button('Split by sound'));
      await screen.findByText('It is 2 layers now. Undo makes it one again');
      const names = session.layering.rows.map(({ name }) => name);
      expect(names.slice(3)).toEqual(['3 Dreamy chord', '4 Theremin']);
      expect(splitButton()).toBeNull();
    });

    it('is only there for a layer with more than one sound, and not during a recording', async () => {
      const { session, pick } = await openPlayed();
      expect(splitButton()).toBeNull();
      await pick('1 Organ');
      expect(splitButton()).toBeNull();
      await pick('3 Kick, Marimba, Open hat');
      expect(splitButton()).toBeVisible();
      await session.tape.toggleRecord();
      await waitFor(() => {
        expect(splitButton()).toBeNull();
      });
      await session.tape.toggleRecord();
      await waitFor(() => {
        expect(splitButton()).toBeVisible();
      });
      await session.tape.toggleMicrophone();
      await waitFor(() => {
        expect(session.tape.listening).toBe(true);
        expect(splitButton()).toBeNull();
      });
    });

    it('brings the layer into view that a knob chooses', async () => {
      const { session, turn, row } = await openPlayed();
      const shown = vi.spyOn(Element.prototype, 'scrollIntoView');
      turn(0, 3);
      await waitFor(() => {
        expect(session.layering.at).toBe(3);
        expect(shown.mock.contexts).toEqual([row('3 Kick, Marimba, Open hat')]);
      });
      shown.mockRestore();
    });

    it('says why it does nothing while the deck is locked', async () => {
      const { deck, session, user, pick } = await openPlayed();
      await pick('3 Kick, Marimba, Open hat');
      await deck.lock(true);
      await user.click(button('Split by sound'));
      expect(session.message).toContain('it is locked');
      expect(session.layering.rows).toHaveLength(4);
    });
  });

  it('says it is for all parts only when there are more', async () => {
    const { deck, user, pick } = await openLayers(ALL_ON_SCREEN);
    expect(screen.queryByRole('button', { name: 'As loud in all parts' })).toBeNull();
    await user.click(button('All parts'));
    await user.click(button('Copy'));
    await inMore(user, 'Layers');
    await pick('1 Organ');
    await user.click(button('As loud in all parts'));
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'levelEverywhere', layer: 0 });
    expect(await screen.findByText('This layer is as loud in all parts')).toBeVisible();
  });
});
