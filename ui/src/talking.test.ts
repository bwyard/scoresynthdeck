import { cleanup } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { createFakeDeck } from './test/fake-deck';
import { openKnobs } from './test/open-knobs';
import type { Everything } from './types/Everything';
import type { Sound } from './types/Sound';
import { onScreen } from './test/app';

const openPage = async (start: Partial<Everything> = {}) => {
  const opened = await openKnobs(true, start);
  const page = onScreen();
  const button = (name: string) => page.getByRole('button', { name });
  const press = (name: string) => opened.user.click(button(name));
  await press('Menu');
  await press('Settings');
  await press('Easier playing');
  return { ...opened, page, button, press };
};

describe('what a robot voice says', () => {
  it('is the chosen word, until somebody wants the next one with every key', async () => {
    const { deck, button, press, page } = await openPage();
    expect(button('The chosen word')).toHaveAttribute('aria-pressed', 'true');
    expect(deck.nextWords).not.toHaveBeenCalled();
    await press('The next word');
    expect(deck.nextWords).toHaveBeenLastCalledWith(true);
    expect(button('The next word')).toHaveAttribute('aria-pressed', 'true');
    expect(button('The chosen word')).toHaveAttribute('aria-pressed', 'false');
    expect(page.getByText('Now: robot voice says the next word')).toBeVisible();
    await press('The chosen word');
    expect(deck.nextWords).toHaveBeenLastCalledWith(false);
    expect(button('Turn all off')).toBeDisabled();
  });

  it('is in Settings with the rest, and Turn all off ends it', async () => {
    const { deck, page, press } = await openPage();
    await press('The next word');
    await press('All settings');
    expect(page.getByText('robot voice says the next word')).toBeVisible();
    await press('Easier playing');
    await press('16th');
    await press('All settings');
    expect(page.getByText('hold to repeat is on, next word is on')).toBeVisible();
    await press('Easier playing');
    await press('Turn all off');
    expect(deck.nextWords).toHaveBeenLastCalledWith(false);
    expect(deck.repeat).toHaveBeenLastCalledWith(null);
  });

  it('is only there when the keys or a pad have a robot', async () => {
    const plain = (name: string): Sound => ({ name, about: '', dials: [], switchId: null });
    const { sounds } = await createFakeDeck({ device: true }).everything();
    const [robot] = sounds;
    if (!robot) throw new Error('No sound');
    const four = [plain('Bell'), plain('Organ'), plain('Rain'), plain('Kick')];
    const { page } = await openPage({ sounds: four });
    expect(page.queryByRole('group', { name: 'Robot voice' })).toBeNull();
    expect(page.getByRole('group', { name: 'Hold to repeat' })).toBeVisible();
    cleanup();
    const pads = await openPage({ sounds: four.with(3, robot) });
    expect(pads.page.getByRole('group', { name: 'Robot voice' })).toBeVisible();
  });

  it('is told to a speaker that comes back', async () => {
    const { deck, press } = await openPage();
    await press('The next word');
    deck.nextWords.mockClear();
    deck.tell('lost', null);
    expect(deck.nextWords).toHaveBeenCalledWith(true);
  });

  it('does not go on with a sound that is only tried', async () => {
    const { deck, session, press } = await openPage();
    session.commands.nextSound();
    expect(deck.playOnce).not.toHaveBeenCalled();
    await press('The next word');
    session.commands.nextSound();
    expect(deck.playOnce).toHaveBeenLastCalledWith(expect.objectContaining({ kind: 'noteOn' }));
    session.hitPad('finger', 3);
    expect(deck.play).toHaveBeenLastCalledWith(expect.objectContaining({ part: 3 }));
  });
});
