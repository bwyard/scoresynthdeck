import { fireEvent, screen, waitFor, within } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { placeOf, valueAt } from './boxes';
import { RACK } from './test/fake-effects';
import { openKnobs } from './test/open-knobs';

const button = (name: string | RegExp) => screen.findByRole('button', { name });
const row = () =>
  within(screen.getByRole('group', { name: 'Effects in their order' }))
    .getAllByRole('button')
    .map((it) => it.getAttribute('aria-label') ?? it.textContent.trim());
const PAD = { kind: 'part', part: 3 } as const;

/** The page for pad 3, with these effects in it. */
const openEffects = async (...added: readonly string[]) => {
  const all = await openKnobs(true);
  const { user, session } = all;
  session.hitPad('test', PAD.part);
  await user.click(await button('Sounds'));
  await user.click(await button('Effects of this sound'));
  const add = async (name: string) => {
    await user.click(await button('+ Add effect'));
    await user.click(await button(name));
    await screen.findByRole('region', { name });
  };
  await added.reduce(async (before, name) => {
    await before;
    await add(name);
  }, Promise.resolve());
  return { ...all, add, press: async (name: string | RegExp) => user.click(await button(name)) };
};

describe('the effects of a sound', () => {
  it('begin empty, and what is added goes to the end and is chosen', async () => {
    const { deck, add } = await openEffects();
    expect(screen.getByText(/^No effect yet/)).toBeVisible();
    await add('Filter');
    await add('Delay');
    expect(deck.edit).toHaveBeenLastCalledWith({
      kind: 'effects',
      what: PAD,
      how: { kind: 'put', kindOfBox: 'echo' },
    });
    expect(row()).toEqual(['Filter, on', 'Delay, on', '+ Add effect']);
    expect(await button('Delay, on')).toHaveAttribute('aria-pressed', 'true');
  });

  it('go earlier and later, off and on, and out', async () => {
    const { press } = await openEffects('Filter', 'Delay');
    expect(await button(/Later/)).toBeDisabled();
    await press(/Earlier/);
    await waitFor(() => {
      expect(row().slice(0, 2)).toEqual(['Delay, on', 'Filter, on']);
    });
    await press('Turn off');
    expect(await button('Delay, off')).toBeVisible();
    await press('Turn on');
    expect(await button('Delay, on')).toBeVisible();
    await press('Take out');
    await waitFor(() => {
      expect(row()).toEqual(['Filter, on', '+ Add effect']);
    });
    // The one beside it is chosen then.
    expect(await button('Filter, on')).toHaveAttribute('aria-pressed', 'true');
    await press('Take out');
    expect(await screen.findByText(/^No effect yet/)).toBeVisible();
  });

  it('are turned by the first four knobs, with their values in words', async () => {
    const { deck, names, session, turn } = await openEffects('Filter');
    expect(names()).toEqual(['Cutoff', 'Resonance', 'This sound']);
    expect(session.dials[0]?.text).toBe('1.0 kHz');
    turn(0, -10);
    await waitFor(() => {
      expect(session.dials[0]?.text).toBe('126 Hz');
    });
    const [cutoff] = screen.getAllByRole('slider', { name: 'Cutoff' });
    if (!cutoff) throw new Error('no knob');
    await fireEvent.keyDown(cutoff, { key: 'ArrowUp' });
    await waitFor(() => {
      expect(session.dials[0]?.text).toBe('178 Hz');
    });
    expect(deck.edit.mock.lastCall?.[0]).toMatchObject({ how: { kind: 'dial', dial: 2 } });
  });

  it('go on to the next four knobs when there are more', async () => {
    const { names, press } = await openEffects('Phaser');
    expect(names()).toEqual(['Amount', 'Rate', 'Depth', 'Feedback', 'This sound']);
    await press('Knobs 1 to 4');
    expect(names()).toEqual(['Stages', 'This sound']);
    await press('Knobs 5 to 5');
    expect(names()).toHaveLength(5);
  });

  it('let an echo keep time with the song or not', async () => {
    const { session, press, turn } = await openEffects('Delay');
    const time = () => session.dials[1]?.text;
    expect(time()).toBe('Dotted Eighth');
    turn(1, 1);
    await waitFor(() => {
      expect(time()).toBe('Quarter');
    });
    await press('In time with the song');
    await waitFor(() => {
      expect(time()).toBe('250 ms');
    });
    await press('In time with the song');
    await waitFor(() => {
      expect(time()).toBe('Dotted Eighth');
    });
  });

  it('can bend or filter in more than one way', async () => {
    const { press, deck } = await openEffects('Filter');
    await press('High');
    expect(deck.edit).toHaveBeenLastCalledWith({
      kind: 'effects',
      what: PAD,
      how: { kind: 'choice', id: 0, choice: 2 },
    });
    await waitFor(async () => {
      expect(await button('High')).toHaveAttribute('aria-pressed', 'true');
    });
  });

  it('are replaced by a ready-made one, and Undo brings them back', async () => {
    const { names, press, session } = await openEffects('Filter');
    await press(/^Ready-made/);
    await press('Dub echo');
    expect(await screen.findByRole('region', { name: 'Dub echo' })).toBeVisible();
    expect(names()).toEqual(['Amount', 'Time', 'Repeats', 'Dirt', 'This sound']);
    await session.commands.undo();
    await waitFor(() => {
      expect(row()).toEqual(['Filter, on', '+ Add effect']);
    });
  });

  it('say so when there is no room', async () => {
    const { deck, press } = await openEffects('Filter');
    const sounds = Array.from({ length: 7 }, (_, at) => at + PAD.part + 1);
    await sounds.reduce(async (before, part) => {
      await before;
      const how = { kind: 'put', kindOfBox: 'level' } as const;
      await deck.edit({ kind: 'effects', what: { kind: 'part', part }, how });
    }, Promise.resolve());
    await press('+ Add effect');
    await press('Delay');
    await press('Turn off');
    expect(row()).toEqual(['Filter, on', 'Delay, off', '+ Add effect']);
    await press('Main');
    await press('Song effects');
    await press('Mixer');
    await press('Whole song');
    await press('Effects');
    await press('+ Add effect');
    await press('Filter');
    expect(await screen.findByText(/there is no room for that/)).toBeVisible();
    expect(row()).toEqual(['+ Add effect']);
  });

  it('choose the new one, also when the deck tells later which effect the sound has', async () => {
    const { deck, press, session } = await openEffects('Filter');
    deck.edit.mockImplementationOnce(() => Promise.resolve(session.tape.song));
    await press('+ Add effect');
    await press('Delay');
    expect(row()).toEqual(['Filter, on', '+ Add effect']);
    const how = { kind: 'put', kindOfBox: 'echo' } as const;
    await session.tape.edit({ kind: 'effects', what: PAD, how });
    expect(await button('Delay, on')).toHaveAttribute('aria-pressed', 'true');
    expect(screen.queryByText(/there is no room/i)).toBeNull();
  });

  it('say when the notes of a layer have different ones', async () => {
    const { deck, session } = await openKnobs(true);
    deck.addLayer();
    await waitFor(() => {
      expect(session.tape.song.layers).toHaveLength(1);
    });
    await session.showEffects({ kind: 'layer', layer: 0 });
    expect(session.chaining.nothingText).toMatch(/^No effect yet/);
    const [layer] = session.tape.song.layers;
    if (!layer) throw new Error('No layer');
    layer.effects = 'different';
    expect(session.chaining.nothingText).toMatch(/^Its notes have different effects/);
  });

  it('are those of the pad that is hit', async () => {
    const { session } = await openEffects('Filter');
    session.hitPad('test', 5);
    expect(await screen.findByText(/^No effect yet/)).toBeVisible();
    session.hitPad('test', PAD.part);
    expect(await button('Filter, on')).toBeVisible();
  });
});

describe('the effects from the mixer', () => {
  const openMixer = async () => {
    const all = await openKnobs(true);
    all.deck.addLayer();
    await all.user.click(all.effects);
    const press = async (name: string | RegExp) => all.user.click(await button(name));
    await press('Mixer');
    return { ...all, press };
  };

  it('are for the whole song', async () => {
    const { deck, press } = await openMixer();
    await press('Whole song');
    await press('Effects');
    await press('+ Add effect');
    await press('Delay');
    expect(deck.edit).toHaveBeenLastCalledWith(
      expect.objectContaining({ kind: 'effects', what: { kind: 'song' } }),
    );
    expect(await screen.findByText('Effects of the whole song')).toBeVisible();
  });

  it('are for the chosen layer, also when a pad is hit, and lead back', async () => {
    const { session, press } = await openMixer();
    await press('Layer 1: Organ');
    await press('Effects');
    await press('+ Add effect');
    await press('Filter');
    session.hitPad('test', 5);
    expect(await button('Filter, on')).toBeVisible();
    expect(session.chaining.what).toEqual({ kind: 'layer', layer: 0 });
    await press('Mixer');
    expect(session.side).toBe('mixer');
  });
});

it.each(RACK.boxes.flatMap(({ dials }) => dials))(
  'goes from the least to the most of $name and back',
  (dial) => {
    expect(valueAt(dial, 0)).toBeCloseTo(dial.least, 5);
    expect(valueAt(dial, 1)).toBeCloseTo(dial.most, 1);
    expect(placeOf(dial, valueAt(dial, 0.3))).toBeCloseTo(0.3, 5);
  },
);
