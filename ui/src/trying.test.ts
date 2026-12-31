import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { describe, expect, it } from 'vitest';
import App from './App.svelte';
import { CHOSEN_DECK } from './device/chosen';
import { type LayoutId, LAYOUTS } from './device/layouts';
import { nameOf } from './help';
import { CARD } from './ruler.svelte';
import { createSession } from './session.svelte';
import { button, createStore, status } from './test/app';
import { createFakeDeck } from './test/fake-deck';
import { createTrying } from './trying.svelte';

const TRY = 'Try layouts and sizes';
const NAMES = LAYOUTS.map(({ id, title }) => ({ id, title }));

const open = async (kept: Readonly<Record<string, string>> = {}) => {
  const store = createStore({ page: 'deck', ...kept });
  const user = userEvent.setup();
  const deck = createFakeDeck();
  const { unmount } = render(App, { session: createSession(deck, store) });
  await waitFor(() => {
    expect(button(TRY)).toBeVisible();
  });
  return { user, store, deck, unmount };
};
const openTrying = async (kept: Readonly<Record<string, string>> = {}) => {
  const opened = await open(kept);
  await opened.user.click(button(TRY));
  return opened;
};
const drawnButton = (name: string | RegExp) => {
  const found = button(name);
  expect(found.closest('.case')).not.toBeNull();
  return found;
};
const leftOf = (element: Element | undefined | null) =>
  parseFloat(element instanceof HTMLElement ? element.style.left : '');
const caseWidth = () => {
  const { width = '', transform = '' } = document.querySelector<HTMLElement>('.case')?.style ?? {};
  return parseFloat(width) * Number(/[0-9.]+/.exec(transform)?.[0] ?? 1);
};
const isOn = (name: string) => button(name).getAttribute('aria-pressed') === 'true';

describe('trying layouts and sizes', () => {
  it('begins with the plan: Now and 8 inch', async () => {
    await openTrying();
    expect(['Buttons Now', '8 inch'].map(isOn)).toEqual([true, true]);
    expect(screen.getByText('As it is planned today.')).toBeVisible();
    expect(button('Back to the start')).toBeDisabled();
    expect(button('Done').closest('.case')).toBeNull();
  });

  it('moves the buttons, says what is different, and goes back to the start', async () => {
    const { user } = await openTrying();
    const before = leftOf(drawnButton('Play'));
    await user.click(button('Buttons C'));
    expect(leftOf(drawnButton('Play'))).toBeLessThan(before);
    expect(screen.getByText(/^Mirrored, for the left hand/)).toBeVisible();
    await user.click(button('Back to the start'));
    expect(leftOf(drawnButton('Play'))).toBe(before);
    expect(isOn('Buttons Now')).toBe(true);
  });

  it('stays after Done and the next time, and is never told to the deck', async () => {
    const { user, store, deck, unmount } = await openTrying();
    await user.click(button('Buttons B'));
    await user.click(button('Done'));
    const place = leftOf(drawnButton('Play'));
    expect(button(TRY)).toHaveClass('on');
    expect(deck.edit).not.toHaveBeenCalled();
    unmount();
    render(App, { session: createSession(createFakeDeck(), store) });
    await waitFor(() => {
      expect(leftOf(drawnButton('Play'))).toBe(place);
    });
  });

  it('shows the small screens with the buttons as they are planned', async () => {
    const { user } = await openTrying({ trying: 'c,8' });
    const right = leftOf(drawnButton(/^Pad 1,/));
    await user.click(button('5 inch'));
    expect(screen.getByText(/^The case is 22 by 14 cm/)).toBeVisible();
    expect(screen.getByText('B and C are only there for 8 inch.')).toBeVisible();
    expect(button('Buttons B')).toBeDisabled();
    expect(screen.getByText(/it has no sliders/)).toBeVisible();
    expect(screen.queryByRole('slider', { name: 'Volume' })).toBeNull();
    expect(isOn('Buttons Now')).toBe(true);
    const small = caseWidth();
    const padWidth = button(/^Pad 1,/).style.width;
    await user.click(button('7 inch'));
    expect(screen.getByText(/^The case is 28.2 by 19 cm/)).toBeVisible();
    expect(caseWidth()).toBeGreaterThan(small);
    expect(button(/^Pad 1,/).style.width).toBe(padWidth);
    await user.click(button('8 inch'));
    expect(screen.getByText(/^The case is 29.6 by 18.8 cm/)).toBeVisible();
    expect(leftOf(drawnButton(/^Pad 1,/))).toBe(right);
  });

  it.each([null, '', 'x,9,y', '{"layout":"b"}'])(
    'begins with the plan when this was kept: %s',
    (kept) => {
      const trying = createTrying({ getItem: () => kept, setItem: () => undefined });
      expect(trying.isStart).toBe(true);
      expect(trying.deck).toBe(CHOSEN_DECK);
    },
  );

  it('is drawn in real millimetres after a bank card was held to it, also the next time', async () => {
    const { user, store, unmount } = await openTrying();
    await user.click(button('True size'));
    const width = screen.getByRole('slider', { name: 'Width of the card' });
    await fireEvent.input(width, { target: { value: '428' } });
    expect(screen.getByText('Bank card').style.width).toBe('428px');
    await user.click(button('It fits'));
    const real = (CHOSEN_DECK.width * 428) / CARD.width;
    expect(caseWidth()).toBeCloseTo(real, 1);
    await user.click(button('Done'));
    expect(caseWidth()).toBeCloseTo(real, 1);
    unmount();

    render(App, { session: createSession(createFakeDeck(), store) });
    await waitFor(() => {
      expect(caseWidth()).toBeCloseTo(real, 1);
    });
    await user.click(button(TRY));
    await user.click(button('Measure again'));
    expect(screen.getByRole('slider', { name: 'Width of the card' })).toHaveValue('428');
  });
});

it('is drawn as small as it is on a very large monitor, also the next time', async () => {
  const { user, unmount, store } = await openTrying();
  await user.click(button('True size'));
  const slider = screen.getByRole<HTMLInputElement>('slider', { name: 'Width of the card' });
  const width = 100;
  expect(Number(slider.min)).toBeLessThan(width);
  await fireEvent.input(slider, { target: { value: String(width) } });
  expect(screen.getByText('Bank card').style.width).toBe('100px');
  await user.click(button('It fits'));
  const real = (CHOSEN_DECK.width * width) / CARD.width;
  expect(caseWidth()).toBeCloseTo(real, 1);
  // The words of the screen would not fit on fewer pixels.
  const picture = document.querySelector<HTMLElement>('.picture')?.style.width ?? '';
  expect(parseFloat(picture)).toBeGreaterThan(300);
  unmount();

  render(App, { session: createSession(createFakeDeck(), store) });
  await waitFor(() => {
    expect(caseWidth()).toBeCloseTo(real, 1);
  });
});

describe.each(NAMES)('with the layout $title', ({ id }: { id: LayoutId }) => {
  const openLayout = () => open({ trying: `${id},8` });

  it('every button does what it always does', async () => {
    const { user, deck } = await openLayout();
    const press = (name: string) => user.click(drawnButton(name));
    await press('Play');
    expect(deck.run).toHaveBeenCalledWith(false, false);
    await press('Record');
    expect(deck.record).toHaveBeenCalledWith(true);
    await press('Click');
    expect(deck.click).toHaveBeenCalledWith(false);
    await press('Undo');
    expect(deck.undo).toHaveBeenCalled();
    await press('Octave +');
    expect(button('Key 1, C4')).toBeVisible();
    await press('Octave −');
    expect(button('Key 1, C3')).toBeVisible();
    await press('Sounds');
    expect(screen.getByRole('button', { name: 'Find a sound' })).toBeVisible();
    await press('OK');
    expect(document.activeElement?.closest('.device')).not.toBeNull();
    await press('▶');
    expect(document.activeElement?.closest('.device')).not.toBeNull();
  });

  it('every slider, knob, pad and key does what it always does', async () => {
    const { user, deck } = await openLayout();
    await ['Crossfader', 'Group 1', 'Group 2', 'Volume'].reduce(async (before, name) => {
      await before;
      await fireEvent.input(screen.getByRole('slider', { name }), { target: { value: '30' } });
      await waitFor(() => {
        expect(status()).toHaveTextContent(`${name}: 30`);
      });
    }, Promise.resolve());
    screen.getByRole('slider', { name: 'Knob 1' }).focus();
    await user.keyboard('{ArrowUp}');
    expect(deck.play).toHaveBeenLastCalledWith(expect.objectContaining({ kind: 'knob', knob: 0 }));
    await user.pointer({ keys: '[MouseLeft>]', target: button(/^Pad 16,/) });
    expect(deck.play).toHaveBeenLastCalledWith(
      expect.objectContaining({ kind: 'noteOn', part: 16 }),
    );
    await user.pointer({ keys: '[/MouseLeft]' });
    await user.pointer({ keys: '[MouseLeft>]', target: button('Key 25, C5') });
    expect(deck.play).toHaveBeenLastCalledWith(
      expect.objectContaining({ kind: 'noteOn', note: 72 }),
    );
    await user.pointer({ keys: '[/MouseLeft]' });
  });

  it('has the words of each knob at the place above it', async () => {
    await openLayout();
    const places = [...document.querySelectorAll('.device .knobs span')];
    const filled = places.flatMap((place, at) => (place.textContent.trim() ? [at] : []));
    expect(filled).toEqual(id === 'c' ? [1, 2, 3, 4] : [0, 1, 2, 3]);
  });
});

it.each([
  {
    id: 'now',
    stops:
      'screen Play Record Click Sounds Undo Octave + Octave − ▲ Scroll knob Pad Knob Crossfader Key',
  },
  {
    id: 'b',
    stops:
      'screen Undo Click Sounds ▲ Scroll knob Pad Knob Crossfader Play Record Octave + Octave − Key',
  },
  {
    id: 'c',
    stops:
      '▲ Scroll knob Sounds Click Undo Pad Crossfader Play Record Octave + Octave − screen Knob Key',
  },
])('Tab goes through layout $id as it looks', async ({ id, stops }) => {
  await open({ trying: `${id},8` });
  const all = [...document.querySelectorAll('.case :is(button, input, [role=slider]), .device')]
    .filter((it) => !it.closest('.device') || it.matches('.device'))
    .map((it) => (it.matches('.device') ? 'screen' : nameOf(it).replace(/,.*/, '')));
  const first = all
    .filter(
      (name) =>
        !/^(Pad ([2-9]|1.)|Key ([2-9]|1.|2.)|Knob [2-9]|[◀▶▼]|OK|Group .|Volume)$/.test(name),
    )
    .map((name) => name.replace(/ 1$/, ''));
  expect(first.join(' ')).toBe(stops);
});
