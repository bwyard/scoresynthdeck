import { screen, waitFor, within } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { nameOf } from './help';
import { STILL } from './movement';
import { PLAIN } from './shape';
import { button, open } from './test/app';

describe('choosing a sound', () => {
  it('shows the list, plays the choice and closes again', async () => {
    const { deck, user } = await open();
    await user.click(button('Sounds'));
    await user.click(button('Organ'));
    expect(deck.play).toHaveBeenCalledWith({ kind: 'sound', part: 0, sound: 1 });
    expect(deck.play).toHaveBeenCalledWith(expect.objectContaining({ kind: 'noteOn', note: 60 }));
    await user.click(button('Sounds'));
    expect(screen.queryByRole('button', { name: 'Find a sound' })).not.toBeInTheDocument();
  });

  /** The deck has real pads and buttons. They cannot go away or get another name. */
  it.each(['Sounds', 'Songs'])('keeps every pad and button when %s is open', async (name) => {
    const { user } = await open();
    const list = () => screen.getByRole('main');
    // What is on the screen may change with its page. The real pads and buttons may not.
    const buttons = () =>
      within(list())
        .getAllByRole('button')
        .filter((it) => !it.closest('.device'))
        .map(nameOf);
    const before = buttons();
    expect(before.filter((it) => it.startsWith('Pad '))).toHaveLength(16);
    await user.click(button(name));
    const after = buttons();
    expect(before.filter((it) => !after.includes(it))).toEqual([]);
  });

  it('has ready-made sounds in groups, and calls the piano what it plays', async () => {
    const { deck, user } = await open();
    await user.click(button('Sounds'));
    await user.click(button('Keys'));
    await user.click(button('Church organ'));
    const knobs = [0.9, 0.5, 0.5, 0.5];
    expect(deck.play).toHaveBeenCalledWith({
      kind: 'ready',
      part: 0,
      sound: 1,
      knobs,
      shape: PLAIN,
    });
    const all = await deck.everything();
    deck.tell(
      'parts',
      all.parts.with(0, { sound: 1, knobs, note: 60, volume: 0.5, shape: PLAIN, movement: STILL }),
    );
    await waitFor(() => {
      expect(button('Church organ')).toHaveAttribute('aria-pressed', 'true');
    });
    await user.click(button('Sounds'));
    expect(screen.getByText('Church organ')).toBeVisible();
    deck.play.mockClear();
    await user.click(button('Next sound'));
    expect(deck.play).toHaveBeenCalledWith(
      expect.objectContaining({ kind: 'ready', part: 0, sound: 3 }),
    );
  });

  const where = () => screen.getByRole('heading', { level: 2 }).textContent.trim();

  it('says which pad it is for, and where the sound comes from', async () => {
    const { user } = await open();
    await user.click(button('Pad 3, Kick B1'));
    await user.click(button('Sounds'));
    await user.click(button('Drums'));
    await user.click(button('Big kick'));
    expect(where()).toBe('Pad 3 › Drums › Big kick');
    await user.click(button('Pad 5, Kick C#2'));
    expect(where()).toMatch(/^Pad 5 › /);
  });

  it('remembers where a sound came from when a knob is turned', async () => {
    const { deck, user } = await open();
    await user.click(button('Sounds'));
    await user.click(button('Keys'));
    await user.click(button('Grand piano'));
    const all = await deck.everything();
    const part = {
      sound: 1,
      knobs: [0.3, 0.9, 0.5, 0.5],
      note: 60,
      volume: 0.5,
      shape: PLAIN,
      movement: STILL,
    };
    deck.tell('parts', all.parts.with(0, part));
    await waitFor(() => {
      expect(where()).toBe('Piano › Keys › Grand piano, changed');
    });
    deck.play.mockClear();
    await user.click(button('Next sound'));
    expect(deck.play).toHaveBeenCalledWith(
      expect.objectContaining({ kind: 'ready', sound: 1, knobs: [0.9, 0.5, 0.5, 0.5] }),
    );
  });

  it('keeps the name when a knob is turned that does nothing', async () => {
    const { deck } = await open();
    const all = await deck.everything();
    const part = {
      sound: 1,
      knobs: [0.3, 0.5, 0.5, 0.9],
      note: 60,
      volume: 0.5,
      shape: PLAIN,
      movement: STILL,
    };
    deck.tell('parts', all.parts.with(0, part));
    expect(await screen.findByText('Grand piano')).toBeVisible();
  });

  it('goes through the synths after one of those was picked, also when pressed quickly', async () => {
    const { deck, user } = await open();
    await user.click(button('Sounds'));
    await user.click(button('Make your own'));
    await user.click(button('Classic synth'));
    deck.play.mockClear();
    await user.click(button('Next sound'));
    await user.click(button('Next sound'));
    const picked = deck.play.mock.calls
      .map(([event]) => event)
      .filter(({ kind }) => kind === 'sound');
    expect(picked.map((event) => 'sound' in event && event.sound)).toEqual([1, 2]);
    expect(where()).toBe('Piano › Make your own › Rain');
  });

  it('shows what comes before and after, and opens the next group when Next goes there', async () => {
    const { user } = await open();
    await user.click(button('Sounds'));
    await user.click(button('Keys'));
    await user.click(button('Church organ'));
    await user.click(button('Main'));
    expect(screen.getByText('◀ Grand piano')).toBeVisible();
    expect(screen.getByText('Big kick ▶')).toBeVisible();
    await user.click(button('Sounds'));
    await user.click(button('Next sound'));
    expect(button('Big kick')).toHaveAttribute('aria-pressed', 'true');
    expect(where()).toBe('Piano › Drums › Big kick');
  });

  it('begins in the group of the pad that was hit', async () => {
    const { user } = await open();
    await user.click(button('Pad 1, Kick A1'));
    await user.click(button('Sounds'));
    expect(button('Big kick')).toBeVisible();
    await user.click(button('Make your own'));
    expect(button('Rain')).toBeVisible();
  });

  it('plays nothing extra while recording', async () => {
    const { deck, user } = await open();
    await user.click(button(/^Record/));
    await user.click(button('Next sound'));
    expect(deck.play.mock.calls).toEqual([[{ kind: 'sound', part: 0, sound: 1 }]]);
  });
});
