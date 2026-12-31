import { fireEvent, screen, waitFor, within } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import type { Unclear } from './off-screen';
import { DIALS, isPartOff, NO_MIXER, textOf, turnedTo, WHOLE } from './strip';
import { openKnobs } from './test/open-knobs';
import { ALL_ON_SCREEN, onScreen } from './test/app';

const PLACE = DIALS[1];
const ECHO = DIALS[2];
const KICK = '1 Kick A1';
const LAYER = 'Layer 1: Organ';

const openMixer = async (withLayer = true, hidden?: readonly Unclear[]) => {
  const all = await openKnobs(true, {}, hidden);
  if (withLayer) all.deck.addLayer();
  await all.user.click(all.effects);
  await all.user.click(screen.getByRole('button', { name: 'Mixer' }));
  await screen.findByRole('group', { name: KICK });
  return all;
};
const line = (name: string) => within(screen.getByRole('group', { name }));
const slide = (name: string, value: number) =>
  fireEvent.input(line(name).getByRole('slider'), { target: { value: String(value) } });
const press = (name: string | RegExp) => screen.getByRole('button', { name });

describe('the way to the mixer', () => {
  it('is there with the effects, and nothing else on Main goes away or gets another name', async () => {
    const { effects, user } = await openKnobs(true);
    const names = () =>
      onScreen()
        .getAllByRole('button')
        .map((it) => it.getAttribute('aria-label') ?? it.textContent.trim());
    const before = names();
    expect(before).not.toContain('Mixer');
    await user.click(effects);
    expect(names().filter((name) => name !== 'Mixer')).toEqual(before);
    expect(names()).toContain('Mixer');
  });
});

describe('every sound', () => {
  it('has a line: the piano keys, the 16 pads and the layers', async () => {
    await openMixer();
    expect(screen.getAllByRole('slider')).toHaveLength(18);
    expect(line(LAYER).getByRole('slider')).toBeVisible();
    expect(screen.getByRole('group', { name: /^Piano keys: / })).toBeVisible();
  });

  it('says what a slider does, for a pad and for a layer', async () => {
    const { deck, user } = await openMixer();
    await user.click(press('Delay'));
    await slide(KICK, 40);
    await waitFor(() => {
      expect(deck.play).toHaveBeenLastCalledWith({
        kind: 'strip',
        part: 1,
        dial: 'echo',
        value: 0.4,
      });
    });
    await slide(LAYER, 30);
    await waitFor(() => {
      expect(deck.edit).toHaveBeenLastCalledWith({
        kind: 'strip',
        layer: 0,
        dial: 'echo',
        value: 0.3,
      });
    });
    expect(await line(LAYER).findByText('30')).toBeVisible();
  });

  it('has the volume it has elsewhere too', async () => {
    const { deck } = await openMixer();
    expect(line(LAYER).getByText('100')).toBeVisible();
    await slide(LAYER, 100);
    await waitFor(() => {
      expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'loudness', layer: 0, volume: 2 });
    });
    await slide(KICK, 20);
    await waitFor(() => {
      expect(deck.play).toHaveBeenLastCalledWith({ kind: 'volume', part: 1, value: 0.2 });
    });
  });

  it('is turned with the four knobs once it is chosen, one for each slider', async () => {
    const { deck, session, user, names, turn } = await openMixer();
    await user.click(press(LAYER));
    expect(names()).toEqual(['Volume', 'Place', 'Delay', 'Reverb', 'This sound']);
    turn(3, 10);
    await waitFor(() => {
      expect(session.dials[3]?.text).toBe('30');
    });
    expect(deck.edit).toHaveBeenLastCalledWith(
      expect.objectContaining({ kind: 'strip', layer: 0, dial: 'reverb' }),
    );
  });

  it('can be off, and comes back', async () => {
    const { deck, user } = await openMixer();
    await user.click(press(`${KICK} is on`));
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'off', part: 1, off: true });
    await user.click(await screen.findByRole('button', { name: `${KICK} is off` }));
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'off', part: 1, off: false });
    await user.click(press(`${LAYER} is on`));
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'mute', layer: 0, muted: true });
  });
});

describe('the place of a pad', () => {
  const output = (speakers: 'left' | 'both') =>
    ({ kind: 'output', source: { kind: 'beat' }, output: { group: 'one', speakers } }) as const;

  it('is the side of its group while its slider is in the middle, and the page says which', async () => {
    const { session, user } = await openMixer();
    await user.click(press('Place'));
    await session.tape.edit(output('left'));
    await waitFor(() => {
      expect(line(KICK).getByRole('slider')).toHaveAttribute('aria-valuetext', 'Left 100');
    });
    expect(session.dials[1]?.text).toBe('Middle');
    session.mixer.choose({ kind: 'part', part: 1 });
    expect(session.dials[1]?.text).toBe('Left 100');
    expect(line(LAYER).getByRole('slider')).toHaveAttribute('aria-valuetext', 'Middle');
  });

  it('is the one of Groups while its slider is in the middle, and the page says so', async () => {
    const { session, user } = await openMixer(true, ALL_ON_SCREEN);
    await user.click(press('Place'));
    expect(line(KICK).getByRole('slider')).toHaveAttribute('aria-valuetext', 'Middle');
    await session.tape.edit(output('left'));
    await waitFor(() => {
      expect(line(KICK).getByRole('slider')).toHaveAttribute('aria-valuetext', 'Groups');
    });
    expect(line(LAYER).getByRole('slider')).toHaveAttribute('aria-valuetext', 'Middle');
    await slide(KICK, 100);
    await waitFor(() => {
      expect(line(KICK).getByRole('slider')).toHaveAttribute('aria-valuetext', 'Right 100');
    });
    await session.tape.edit(output('both'));
    await waitFor(() => {
      expect(line(KICK).getByRole('slider')).toHaveAttribute('aria-valuetext', 'Middle');
    });
  });
});

describe('only one sound', () => {
  it('is heard until the button is pressed again, and the song knows nothing of it', async () => {
    const { deck, user } = await openMixer();
    const edits = deck.edit.mock.calls.length;
    await user.click(press(`Only ${KICK}`));
    await waitFor(() => {
      expect(deck.solo).toHaveBeenLastCalledWith({ kind: 'part', part: 1 });
    });
    await user.click(press(`Only ${LAYER}`));
    await waitFor(() => {
      expect(deck.solo).toHaveBeenLastCalledWith({ kind: 'layer', layer: 0 });
    });
    await user.click(press(`Only ${LAYER}`));
    await waitFor(() => {
      expect(deck.solo).toHaveBeenLastCalledWith(null);
    });
    expect(deck.edit).toHaveBeenCalledTimes(edits);
  });

  it('ends when the page is left', async () => {
    const { deck, session, user } = await openMixer();
    await user.click(press(`Only ${LAYER}`));
    await waitFor(() => {
      expect(deck.solo).toHaveBeenLastCalledWith({ kind: 'layer', layer: 0 });
    });
    await session.show('pads');
    await waitFor(() => {
      expect(deck.solo).toHaveBeenLastCalledWith(null);
    });
  });

  it('ends with another song while the page stays open', async () => {
    const { deck, session, user } = await openMixer();
    await user.click(press(`Only ${KICK}`));
    await waitFor(() => {
      expect(deck.solo).toHaveBeenLastCalledWith({ kind: 'part', part: 1 });
    });
    await session.tape.begin();
    expect(press(`Only ${KICK}`)).toHaveAttribute('aria-pressed', 'false');
    await waitFor(() => {
      expect(deck.solo).toHaveBeenLastCalledWith(null);
    });
  });

  it('ends when there are other layers, because a number says nothing then', async () => {
    const { deck, user } = await openMixer();
    await user.click(press(`Only ${LAYER}`));
    await waitFor(() => {
      expect(deck.solo).toHaveBeenCalledTimes(1);
    });
    deck.addLayer();
    await waitFor(() => {
      expect(deck.solo).toHaveBeenLastCalledWith(null);
    });
  });
});

describe('the whole song', () => {
  it('has its own sliders, and the knobs turn them', async () => {
    const { deck, user, names, turn } = await openMixer();
    await user.click(press('Whole song'));
    expect(names()).toEqual([...WHOLE.map(({ name }) => name), 'This sound']);
    await slide('Room', 60);
    await waitFor(() => {
      expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'mixer', dial: 'room', value: 0.6 });
    });
    turn(0, 5);
    await waitFor(() => {
      expect(deck.edit).toHaveBeenLastCalledWith(
        expect.objectContaining({ kind: 'mixer', dial: 'room', value: 0.75 }),
      );
    });
  });

  it('says which pad is the kick, and makes room for it', async () => {
    const { deck, user } = await openMixer();
    await user.click(press('Whole song'));
    const room = line('Make room for the kick');
    expect(room.getByText(KICK)).toBeVisible();
    await user.click(room.getByRole('button', { name: 'Off' }));
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'makeRoom', on: true });
    await user.click(room.getByRole('button', { name: 'Pad before' }));
    await waitFor(() => {
      expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'kick', part: 16 });
    });
    expect(await room.findByRole('button', { name: 'On' })).toHaveAttribute('aria-pressed', 'true');
  });
});

describe('where a slider is', () => {
  it('is said in words', () => {
    if (!PLACE || !ECHO) throw new Error('Two of them are gone');
    expect([0, 0.5, 0.75].map((value) => textOf(PLACE, value))).toEqual([
      'Left 100',
      'Middle',
      'Right 50',
    ]);
    expect(textOf(ECHO, 0.5)).toBe('50');
  });

  it('stops in the middle on its way, where nothing is changed', () => {
    if (!PLACE || !ECHO) throw new Error('Two of them are gone');
    expect(turnedTo(PLACE, 0.49, 0.03)).toBe(0.5);
    expect(turnedTo(PLACE, 0.5, 0.03)).toBeCloseTo(0.53);
    expect(turnedTo(PLACE, 0.99, 0.03)).toBe(1);
    expect(turnedTo(ECHO, 0.49, 0.03)).toBeCloseTo(0.52);
  });

  it('knows every pad that is off', () => {
    const mixer = { ...NO_MIXER, off: 2 ** 16 + 2 };
    expect([0, 1, 2, 15, 16].filter((part) => isPartOff(mixer, part))).toEqual([1, 16]);
  });
});
