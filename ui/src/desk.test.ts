import { fireEvent, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { tick } from 'svelte';
import { describe, expect, it } from 'vitest';
import { createDesk } from './desk.svelte';
import { CHOSEN_DECK } from './device/chosen';
import { nameOf } from './help';
import { NO_MIX } from './mixing';
import { drawnFor, placer, scaleFor } from './placing';
import { EMPTY } from './song';
import { ALL_ON_SCREEN, button, createStore, open, openDrawn, status } from './test/app';

const slider = (name: string) => screen.getByRole('slider', { name });
const slide = (name: string, value: number) =>
  fireEvent.input(slider(name), { target: { value: String(value) } });

describe('the page the computer opens with', () => {
  it('is the deck itself, with everything the design has, at its place', async () => {
    await openDrawn();
    const { buttons, arrows, scroll, pads, knobs, sliders, keys } = CHOSEN_DECK;
    const scaleOf = (element: HTMLElement, width: number) =>
      parseFloat(element.style.width) / width;
    const [first] = pads;
    const place = placer(scaleOf(button(/^Pad 1,/), first?.width ?? 1));
    const styleOf = (style: string) => {
      const made = document.createElement('i');
      made.setAttribute('style', style);
      return [made.style.left, made.style.top, made.style.width, made.style.height].map((size) =>
        parseFloat(size).toFixed(2),
      );
    };
    const drawn = [...document.querySelectorAll<HTMLElement>('.case button')].filter(
      (it) => !it.closest('.device'),
    );
    const pressed = [...buttons, ...arrows, ...(scroll ? [scroll] : []), ...pads, ...keys];
    expect(drawn.map((it) => nameOf(it).replace(/,.*/, ''))).toEqual(
      pressed.map(({ name }) => name),
    );
    expect(drawn.map((it) => styleOf(it.getAttribute('style') ?? ''))).toEqual(
      pressed.map((item) => styleOf(place(item))),
    );
    expect(
      [...knobs, ...sliders].filter(({ name }) => !screen.queryByRole('slider', { name })),
    ).toEqual([]);
    expect(document.querySelectorAll('.case circle')).toHaveLength(CHOSEN_DECK.soundHoles.length);
  });

  it('is the one somebody used last', async () => {
    const store = createStore({ page: 'deck' });
    const { user } = await open({}, store);
    await user.click(button('More controls'));
    expect(screen.getByRole('spinbutton', { name: 'Tempo, exact' })).toBeVisible();
    expect(createDesk(store).page).toBe('controls');
    await user.click(button('Back to the deck'));
    expect(slider('Volume')).toBeVisible();
    expect(createDesk(store).page).toBe('deck');
  });

  it.each([null, '', 'something else'])('is the deck when nothing useful was kept: %s', (kept) => {
    expect(createDesk({ getItem: () => kept, setItem: () => undefined }).page).toBe('deck');
  });

  it('says what a computer has more in a bar outside the case', async () => {
    const { user } = await openDrawn();
    await user.click(button('Licences'));
    await user.click(button('Back'));
    await user.keyboard('[F1]');
    expect(screen.getByText(/The arrows move the white frame/)).toBeVisible();
    await user.click(button('Keys on your keyboard'));
    await user.keyboard('{Escape}');
    expect(slider('Volume')).toBeVisible();
    expect(button('Help').closest('.case')).toBeNull();
  });

  it('fills the window, and stays large enough for a finger', () => {
    expect(scaleFor({ width: 300, height: 200 }, { width: 900, height: 400 })).toBe(2);
    expect(scaleFor({ width: 300, height: 200 }, { width: 370, height: 800 }, 2.05)).toBe(2.05);
  });
});

it('draws the screen with larger words when there are few pixels for it', () => {
  const drawn = { width: 800, height: 500 };
  expect(drawnFor(drawn, 700)).toEqual(drawn);
  expect(drawnFor(drawn, 500)).toEqual({ width: 640, height: 400 });
});

describe('the sliders', () => {
  it.each([
    { name: 'Volume', to: 90, says: 'Volume: 90' },
    { name: 'Group 1', to: 20, says: 'Group 1: 20' },
    { name: 'Group 2', to: 0, says: 'Group 2: 0' },
    { name: 'Main', to: 35, says: 'Main: 35' },
  ])('$name says on the screen where it is', async ({ name, to, says }) => {
    const { user } = await openDrawn();
    await slide(name, to);
    await waitFor(() => {
      expect(status()).toHaveTextContent(says);
    });
    await user.click(button('Theremin'));
    await slide(name, 50);
    await waitFor(() => {
      expect(status()).toHaveTextContent(`${name}: 50`);
    });
  });

  it('has a long one for the sound that is chosen, and only for that', async () => {
    const { deck } = await openDrawn();
    await slide('Volume', 30);
    expect(deck.play).toHaveBeenLastCalledWith({ kind: 'volume', part: 0, value: 0.3 });
    deck.tell('live', { kind: 'noteOn', part: 3, note: 35, velocity: 1 });
    await tick();
    await slide('Volume', 40);
    expect(deck.play).toHaveBeenLastCalledWith({ kind: 'volume', part: 3, value: 0.4 });
  });

  it.each([
    { page: 'the Beat grid', way: ['Beat grid', 'Organ'] },
    { page: 'the Mixer', way: ['Effects', 'Mixer', 'Layer 1: Organ'] },
  ])('has a long one for the layer that is chosen on $page', async ({ way }) => {
    const { deck, user } = await openDrawn();
    deck.addLayer();
    await tick();
    await way.reduce(async (before, name) => {
      await before;
      await user.click(button(name));
    }, Promise.resolve());
    expect(slider('Volume')).toHaveValue('50');
    deck.play.mockClear();
    await slide('Volume', 100);
    await waitFor(() => {
      expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'loudness', layer: 0, volume: 2 });
    });
    expect(slider('Volume')).toHaveAttribute('aria-valuetext', '200');
    expect(status()).toHaveTextContent('Volume: 200');
    expect(deck.play).not.toHaveBeenCalledWith(expect.objectContaining({ kind: 'volume' }));
  });

  it('go along when the screen or a MIDI device moves them', async () => {
    const { deck, user } = await openDrawn({}, ALL_ON_SCREEN);
    deck.tell('volume', 0.4);
    await waitFor(() => {
      expect(slider('Main')).toHaveValue('40');
    });
    const levels = { fade: 0.9, one: 0.2, two: 0.7 };
    deck.start({ ...EMPTY, mix: { ...NO_MIX, levels } });
    await waitFor(() => {
      expect(slider('Group 1')).toHaveValue('20');
    });
    expect(
      [slider('Group 1'), slider('Group 2')].map((it) => it.getAttribute('aria-valuetext')),
    ).toEqual(['20', '70']);
    await user.click(button('Groups'));
    deck.tell('control', { kind: 'turn', knob: 1, by: 10 });
    await waitFor(() => {
      expect(slider('Group 1')).toHaveValue('50');
    });
  });

  it('keep the arrows of the keyboard for themselves', async () => {
    const { deck } = await openDrawn();
    ['ArrowLeft', 'ArrowUp', 'Home', 'PageUp'].forEach((key) => {
      expect(fireEvent.keyDown(slider('Volume'), { key, code: key })).toBeTruthy();
    });
    expect(deck.play).not.toHaveBeenCalled();
    await userEvent.setup().keyboard('{ArrowRight}');
    expect(deck.play).toHaveBeenCalled();
  });

  it('say which way they go', async () => {
    await openDrawn();
    expect(slider('Volume')).toHaveAttribute('aria-orientation', 'horizontal');
    expect(slider('Group 1')).toHaveAttribute('aria-orientation', 'vertical');
  });
});

describe('the pads and keys', () => {
  it('sound as long as Enter is held on them', async () => {
    const { deck, user } = await openDrawn();
    button(/^Pad 12,/).focus();
    await user.keyboard('{Enter>3}');
    expect(deck.play.mock.calls).toMatchObject([[{ kind: 'noteOn', part: 12 }]]);
    expect(button(/^Pad 12,/)).toHaveClass('lit', 'chosen');
    await user.keyboard('{/Enter}');
    expect(deck.play).toHaveBeenLastCalledWith(
      expect.objectContaining({ kind: 'noteOff', part: 12 }),
    );
    expect(button(/^Pad 12,/)).not.toHaveClass('lit');
  });

  it('are one stop each for Tab, and the arrows go on from there', async () => {
    const { deck, user } = await openDrawn();
    slider('Knob 1').focus();
    await user.tab({ shift: true });
    expect(button(/^Pad 1,/)).toHaveFocus();
    await user.keyboard(
      '{ArrowDown}{ArrowRight}{ArrowLeft}{ArrowRight}{ArrowUp}{ArrowUp}{ArrowDown}',
    );
    expect(button(/^Pad 5,/)).toHaveFocus();
    slider('Main').focus();
    button('Key 1, C3').focus();
    await user.keyboard('{ArrowRight}{ArrowRight}');
    expect(button('Key 3, D3')).toHaveFocus();
    await user.tab({ shift: true });
    await user.tab();
    expect(button('Key 3, D3')).toHaveFocus();
    expect(deck.play).not.toHaveBeenCalled();
  });

  it('say what they play', async () => {
    const { user } = await openDrawn();
    expect(button(/^Pad 1,/)).toHaveAttribute('title', 'Kick A1');
    expect(button('Key 1, C3')).toBeVisible();
    await user.click(button('Octave +'));
    expect(button('Key 1, C4')).toBeVisible();
  });

  it('slide from key to key, with the mouse or a finger', async () => {
    const { deck, user } = await openDrawn();
    await user.pointer([
      { keys: '[TouchA>]', target: button('Key 1, C3') },
      { pointerName: 'TouchA', target: button('Key 3, D3') },
      { keys: '[/TouchA]' },
    ]);
    expect(deck.play.mock.calls.map(([event]) => event)).toMatchObject([
      { kind: 'noteOn', note: 48 },
      { kind: 'noteOff', note: 48 },
      { kind: 'noteOn', note: 50 },
      { kind: 'noteOff', note: 50 },
    ]);
  });
});

it('keeps the words on its buttons, and says so when one does something else', async () => {
  const kept = JSON.stringify({ click: 'faster' });
  const { deck, user } = await open({}, createStore({ page: 'deck', buttons: kept }));
  const click = button('Click, does Faster now');
  expect(click).toHaveTextContent(/^Click$/);
  await user.click(click);
  expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'tempo', tempo: 105 });
});

it('turns its knobs with the mouse, the wheel and the keyboard', async () => {
  const { deck, user } = await openDrawn();
  const knob = slider('Knob 2');
  Object.assign(knob, { setPointerCapture: () => undefined });
  await fireEvent.pointerDown(knob, { pointerId: 1, clientY: 100 });
  await fireEvent.pointerMove(knob, { pointerId: 1, clientY: 84 });
  expect(deck.play).toHaveBeenLastCalledWith({ kind: 'knob', part: 0, knob: 1, value: 0.6 });
  await fireEvent.pointerUp(knob, { pointerId: 1 });
  await fireEvent.wheel(knob, { deltaY: 1 });
  expect(deck.play).toHaveBeenLastCalledWith({ kind: 'knob', part: 0, knob: 1, value: 0.47 });
  knob.focus();
  await user.keyboard('{ArrowUp}');
  expect(deck.play).toHaveBeenLastCalledWith({ kind: 'knob', part: 0, knob: 1, value: 0.55 });
  expect(knob).toHaveAttribute('aria-valuetext', 'Brightness 50');
});
