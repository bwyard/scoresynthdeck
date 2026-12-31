import { fireEvent, screen, waitFor } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import { dialsOf } from './dials';
import { createMainVolume } from './main-volume.svelte';
import { ALL_ON_SCREEN, button, open, openDrawn, status, openSteps } from './test/app';

const slider = (name: string) => screen.getByRole('slider', { name });
const slide = (name: string, value: number) =>
  fireEvent.input(slider(name), { target: { value: String(value) } });

describe('the volume of everything', () => {
  it('is always in the window, and begins where the deck left it', async () => {
    const { user } = await open({ volume: 0.4 });
    expect(slider('Main')).toHaveValue('40');
    await user.click(button('Theremin'));
    expect(slider('Main')).toHaveValue('40');
    await openSteps(user);
    expect(slider('Main')).toHaveValue('40');
  });

  it('tells only the deck, so that it is no change to the song', async () => {
    const { deck } = await open();
    await slide('Main', 30);
    expect(deck.volume.mock.calls).toEqual([[0.3]]);
    expect(slider('Main')).toHaveValue('30');
    expect(slider('Volume')).toHaveValue('50');
    expect(deck.edit).not.toHaveBeenCalled();
    expect(deck.play).not.toHaveBeenCalled();
    expect(button('Undo')).toBeDisabled();
  });

  it('stays apart from the volume of the chosen sound', async () => {
    const { deck } = await open();
    await slide('Volume', 70);
    expect(deck.play).toHaveBeenLastCalledWith({ kind: 'volume', part: 0, value: 0.7 });
    expect(deck.volume).not.toHaveBeenCalled();
    expect(slider('Main')).toHaveValue('100');
  });

  it('stays where it is when another song begins', async () => {
    const { deck, user } = await open();
    await slide('Main', 20);
    await user.click(button('New'));
    await waitFor(() => {
      expect(status()).toHaveTextContent('A new song');
    });
    expect(slider('Main')).toHaveValue('20');
    expect(deck.volume).toHaveBeenCalledTimes(1);
  });

  it('leaves the keys of the piano working', async () => {
    const { deck, user } = await open();
    slider('Main').focus();
    await user.keyboard('a');
    expect(deck.play).toHaveBeenCalledWith(expect.objectContaining({ kind: 'noteOn', note: 48 }));
  });

  it.each([
    { from: 0.5, clicks: 2, to: 0.56 },
    { from: 0.99, clicks: 3, to: 1 },
    { from: 0.02, clicks: -1, to: 0 },
  ])('can be turned from $from to $to', ({ from, clicks, to }) => {
    const volume = vi.fn<(value: number) => void>();
    const mainVolume = createMainVolume({ volume });
    mainVolume.show(from);
    expect(volume).not.toHaveBeenCalled();
    mainVolume.turnBy(clicks);
    expect(volume).toHaveBeenLastCalledWith(to);
    expect(mainVolume.dial).toMatchObject({ value: to, text: String(Math.round(to * 100)) });
  });
});

describe('the drawn deck', () => {
  const openRealDeck = () => openDrawn({ volume: 0.8 }, ALL_ON_SCREEN);

  it('has a slider for everything, on every page', async () => {
    const { deck, user } = await openRealDeck();
    expect(slider('Main')).toHaveValue('80');
    await slide('Main', 10);
    expect(deck.volume).toHaveBeenLastCalledWith(0.1);
    await user.click(button('Theremin'));
    expect(slider('Main')).toHaveValue('10');
    expect(slider('Main')).toBeEnabled();
    expect(deck.play).not.toHaveBeenCalled();
  });

  it('has the chosen sound on the last knob that is left, where that is free', async () => {
    const { deck, user } = await openRealDeck();
    await user.click(button('Mixer'));
    await user.click(button('Groups'));
    const knob = slider('Knob 4');
    expect(knob).toHaveAttribute('aria-valuetext', 'Volume 50');
    knob.focus();
    await user.keyboard('{ArrowUp}');
    expect(deck.play).toHaveBeenLastCalledWith({ kind: 'volume', part: 0, value: 0.55 });
    await user.click(button('Main'));
    await user.click(button('Effects'));
    expect(slider('Knob 4')).toHaveAttribute('aria-valuetext', 'Room size 50');
  });

  it('keeps five knobs with a smaller screen', async () => {
    const { user } = await openRealDeck();
    await user.click(button('Try layouts and sizes'));
    await user.click(button('5 inch'));
    await user.click(button('Mixer'));
    await user.click(button('Groups'));
    expect(slider('Knob 4')).not.toHaveAttribute('aria-valuetext');
    expect(slider('Knob 5')).toHaveAttribute('aria-valuetext', 'Volume 50');
  });

  it('gives no knob a job that no page has', () => {
    expect(dialsOf([], 4)).toEqual([undefined, undefined, undefined, undefined]);
  });
});
