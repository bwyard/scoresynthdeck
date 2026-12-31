import { waitFor } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { STILL } from './movement';
import { SAMPLE } from './samples';
import { PLAIN } from './shape';
import {
  button,
  createStore,
  open,
  openFromMenu,
  status,
  onScreen,
  buttonOnScreen,
} from './test/app';
import type { KeptSound } from './types/KeptSound';
import type { Part } from './types/Part';

const where = () => onScreen().getByRole('heading', { level: 2 }).textContent.trim();
const sounds = () =>
  onScreen()
    .getAllByRole('button')
    .filter((it) => it.hasAttribute('aria-pressed') && it.getAttribute('aria-label') === null)
    .map((it) => it.textContent.trim());

const TURNED: Part = {
  sound: 1,
  knobs: [0.31, 0.72, 0.5, 0.5],
  note: 60,
  volume: 0.4,
  shape: { ...PLAIN, attack: 0.3 },
  movement: { ...STILL, amount: 0.5 },
};
const keptAs = (id: number, name: string, part: Part | null = TURNED): KeptSound => ({
  id,
  name,
  part,
  problem: null,
});
const DAMAGED: KeptSound = { ...keptAs(9, '', null), problem: 'the file is damaged' };

/** Comes to the kept sounds, with these on the list. */
const openMine = async (
  kept: readonly KeptSound[] = [],
  start: Parameters<typeof open>[0] = {},
  store = createStore(),
) => {
  const { deck, user } = await open(start, store);
  deck.setKept(kept);
  await user.click(button('Sounds'));
  await user.click(buttonOnScreen('My sounds'));
  const type = async (letters: string) => {
    await user.click(buttonOnScreen('Clear'));
    await letters.split('').reduce(async (before, letter) => {
      await before;
      await user.click(buttonOnScreen(letter));
    }, Promise.resolve());
  };
  return { deck, user, type, store };
};
const hit = (user: Awaited<ReturnType<typeof open>>['user'], pad: number) =>
  user.pointer([
    { keys: '[MouseLeft>]', target: button(new RegExp(`^Pad ${String(pad)}\\b`)) },
    { keys: '[/MouseLeft]' },
  ]);
const playedBy = (part: Part) => Array.from({ length: 17 }, () => part);

describe('keeping a sound', () => {
  it('asks for a name, and then the sound is called that', async () => {
    const { deck, user, type } = await openMine([], { parts: playedBy(TURNED) });
    expect(onScreen().getByText(/^Nothing is kept yet/)).toBeVisible();
    expect(buttonOnScreen('Rename')).toBeDisabled();
    expect(buttonOnScreen('Throw away')).toBeDisabled();
    await user.click(buttonOnScreen('Keep this sound'));
    await type('RUST');
    await user.click(buttonOnScreen('Keep it'));
    expect(deck.keepSound).toHaveBeenCalledWith(0, 'Rust');
    await waitFor(() => {
      expect(where()).toBe('Piano › My sounds › Rust');
    });
    expect(status()).toHaveTextContent('Kept as Rust. It is in My sounds in every song');
    expect(buttonOnScreen('Rust')).toHaveAttribute('aria-pressed', 'true');
  });

  it('takes a name from the keyboard at once, and plays nothing of it', async () => {
    const { deck, user } = await openMine();
    await user.click(buttonOnScreen('Keep this sound'));
    await user.keyboard('a r2 ');
    expect(onScreen().getByRole('textbox')).toHaveValue('Classic syntha r2 ');
    expect(deck.play).not.toHaveBeenCalled();
    expect(deck.record).not.toHaveBeenCalled();
    expect(deck.run).not.toHaveBeenCalled();
  });

  it('keeps the sound that was there when somebody began, whatever is hit meanwhile', async () => {
    const { deck, user } = await openMine();
    await user.click(buttonOnScreen('Keep this sound'));
    await hit(user, 3);
    await user.click(buttonOnScreen('Keep it'));
    expect(deck.keepSound).toHaveBeenCalledWith(0, 'Classic synth');
    await waitFor(() => {
      expect(status()).toHaveTextContent('Kept as Classic synth');
    });
    expect(where()).toMatch(/^Pad 3 /);
    expect(where()).not.toContain('Classic synth');
  });

  it('keeps nothing when somebody goes back, or when the disk is full', async () => {
    const { deck, user } = await openMine();
    await user.click(buttonOnScreen('Keep this sound'));
    await user.click(buttonOnScreen('Back'));
    expect(deck.keepSound).not.toHaveBeenCalled();
    deck.keepSound.mockRejectedValueOnce('the disk is full');
    await user.click(buttonOnScreen('Keep this sound'));
    await user.click(buttonOnScreen('Keep it'));
    await waitFor(() => {
      expect(status()).toHaveTextContent('Not kept: the disk is full');
    });
    expect(onScreen().getByText(/^Nothing is kept yet/)).toBeVisible();
  });

  it('says that it is changed when a knob is turned after that', async () => {
    const { deck, user } = await openMine([keptAs(5, 'Rust')], { parts: playedBy(TURNED) });
    await user.click(buttonOnScreen('Rust'));
    expect(where()).toBe('Piano › My sounds › Rust');
    const turned = { ...TURNED, knobs: [0.9, 0.72, 0.5, 0.5] };
    deck.tell('parts', playedBy(turned));
    await waitFor(() => {
      expect(where()).toBe('Piano › My sounds › Rust, changed');
    });
    deck.tell('parts', playedBy({ ...TURNED, movement: STILL }));
    await waitFor(() => {
      expect(where()).toBe('Piano › My sounds › Rust, changed');
    });
    // How loud it is and which note a pad has make no other sound of it.
    deck.tell('parts', playedBy({ ...TURNED, volume: 0.9, note: 40 }));
    await waitFor(() => {
      expect(where()).toBe('Piano › My sounds › Rust');
    });
  });
});

describe('using a kept sound', () => {
  it('goes on pad after pad, and is heard', async () => {
    const { deck, user } = await openMine([keptAs(5, 'Rust'), keptAs(6, 'Glow')]);
    await user.click(buttonOnScreen('Rust'));
    expect(deck.useSound).toHaveBeenLastCalledWith(5, 0);
    await waitFor(() => {
      expect(deck.play).toHaveBeenCalledWith(expect.objectContaining({ kind: 'noteOn', part: 0 }));
    });
    await hit(user, 4);
    expect(buttonOnScreen('My sounds')).toHaveAttribute('aria-current', 'true');
    await user.click(buttonOnScreen('Glow'));
    expect(deck.useSound).toHaveBeenLastCalledWith(6, 4);
    await waitFor(() => {
      expect(button(/^Pad 4, Glow/)).toBeVisible();
    });
    await user.click(button('Next sound'));
    expect(deck.useSound).toHaveBeenLastCalledWith(5, 4);
  });

  it('is found by its letters and can be a favourite, also under another name', async () => {
    const { deck, user, type } = await openMine([keptAs(5, 'Rust')]);
    await user.click(buttonOnScreen('Rust'));
    await user.click(buttonOnScreen('Favorite'));
    await user.click(buttonOnScreen('Rename'));
    await type('GLOW');
    await user.click(buttonOnScreen('Take this name'));
    expect(deck.nameSound).toHaveBeenCalledWith(5, 'Glow');
    await user.click(await onScreen().findByRole('button', { name: 'Favorites' }));
    expect(buttonOnScreen('Glow, My sounds')).toHaveAttribute('aria-pressed', 'true');
    await user.click(buttonOnScreen('Find a sound'));
    await user.click(buttonOnScreen('G'));
    await user.click(buttonOnScreen('L'));
    expect(buttonOnScreen('Glow, My sounds')).toBeVisible();
  });

  it('gives the new name to the one that was asked about, whatever is hit meanwhile', async () => {
    const { deck, user, type } = await openMine([keptAs(5, 'Rust'), keptAs(6, 'Glow')]);
    await hit(user, 3);
    await user.click(buttonOnScreen('Glow'));
    await hit(user, 2);
    await user.click(buttonOnScreen('Rust'));
    await user.click(buttonOnScreen('Rename'));
    await hit(user, 3);
    await type('BASS');
    await user.click(buttonOnScreen('Take this name'));
    expect(deck.nameSound).toHaveBeenCalledWith(5, 'Bass');
    await user.click(buttonOnScreen('Rename'));
    await hit(user, 4);
    await user.click(buttonOnScreen('Take this name'));
    expect(deck.nameSound).toHaveBeenLastCalledWith(6, 'Glow');
  });

  it('goes back to the name of the old sound with Undo', async () => {
    const { deck, user } = await openMine([keptAs(5, 'Rust')]);
    await user.click(buttonOnScreen('Keys'));
    await user.click(buttonOnScreen('Church organ'));
    const organ = { ...TURNED, knobs: [0.9, 0.5, 0.5, 0.5], shape: PLAIN, movement: STILL };
    deck.tell('parts', playedBy(organ));
    await user.click(buttonOnScreen('My sounds'));
    await user.click(buttonOnScreen('Rust'));
    expect(where()).toBe('Piano › My sounds › Rust');
    deck.tell('parts', playedBy(organ));
    await waitFor(() => {
      expect(where()).toBe('Piano › Keys › Church organ');
    });
  });

  it('is known again when a song with it opens, and not when another synth took its place', async () => {
    const start = { parts: playedBy(TURNED) };
    const { deck, user } = await openMine([keptAs(5, 'Rust')], start);
    await openFromMenu(user, 'Songs');
    await user.click(await onScreen().findByRole('button', { name: /2025/ }));
    await waitFor(() => {
      expect(onScreen().getByText('Rust')).toBeVisible();
    });
    deck.tell('parts', playedBy({ ...TURNED, sound: 2 }));
    await waitFor(() => {
      expect(onScreen().queryByText('Rust')).not.toBeInTheDocument();
    });
  });

  it('has its own name also when it plays a sample, until that sample is picked', async () => {
    const cut = { id: 7, root: 60, fine: 0, play: 'held', backwards: true, piece: 0 } as const;
    const door = { ...TURNED, sound: SAMPLE, sample: cut };
    const { user } = await openMine([keptAs(5, 'Creak', door)]);
    await user.click(buttonOnScreen('Creak'));
    expect(where()).toBe('Piano › My sounds › Creak');
    await user.click(buttonOnScreen('My samples'));
    await user.click(buttonOnScreen('Door'));
    await waitFor(() => {
      expect(where()).toMatch(/^Piano › My samples › Door/);
    });
  });
});

describe('a kept sound that is not wanted or can not be used', () => {
  it('is only thrown away after a question, and what plays it plays on', async () => {
    const { deck, user } = await openMine([keptAs(5, 'Rust')], { parts: playedBy(TURNED) });
    await user.click(buttonOnScreen('Rust'));
    await user.click(buttonOnScreen('Throw away'));
    expect(onScreen().getByRole('alert')).toHaveTextContent(
      'Throw Rust away for good? Songs that have it keep it.',
    );
    await user.click(buttonOnScreen('No'));
    expect(deck.throwSound).not.toHaveBeenCalled();
    await user.click(buttonOnScreen('Throw away'));
    await user.click(buttonOnScreen('Yes, throw away'));
    expect(deck.throwSound).toHaveBeenCalledWith(5);
    await waitFor(() => {
      expect(onScreen().getByText(/^Nothing is kept yet/)).toBeVisible();
    });
    expect(where()).not.toContain('Rust');
    expect(deck.dress).not.toHaveBeenCalled();
  });

  it('is in the list, says why, plays nothing and can be thrown away', async () => {
    const { deck, user } = await openMine([DAMAGED, keptAs(5, 'Rust')]);
    const before = where();
    await user.click(buttonOnScreen(/^Sound without a name/));
    expect(deck.useSound).not.toHaveBeenCalled();
    expect(onScreen().getByText("You can't use this one: the file is damaged.")).toBeVisible();
    expect(buttonOnScreen('Rename')).toBeDisabled();
    expect(where()).toBe(before);
    await user.click(buttonOnScreen('Throw away'));
    await user.click(buttonOnScreen('Yes, throw away'));
    expect(deck.throwSound).toHaveBeenCalledWith(9);
    await waitFor(() => {
      expect(sounds()).toEqual(['Rust']);
    });
  });

  it('is passed by the knob and by Next sound', async () => {
    const { deck, user } = await openMine([keptAs(5, 'Rust'), DAMAGED, keptAs(6, 'Glow')]);
    await user.click(buttonOnScreen('Rust'));
    deck.tell('control', { kind: 'turn', knob: 1, by: 1 });
    await waitFor(() => {
      expect(deck.useSound).toHaveBeenLastCalledWith(6, 0);
    });
    await user.click(button('Next sound'));
    expect(deck.useSound).toHaveBeenLastCalledWith(5, 0);
  });
});
