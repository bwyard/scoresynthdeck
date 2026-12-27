import { fireEvent, render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { describe, expect, it } from 'vitest';
import App from './App.svelte';
import { DECKS, PLANNED_AT } from './device/decks';
import { CARD, createRuler, SCALES } from './ruler.svelte';
import { createSession } from './session.svelte';
import { createFakeDeck } from './test/fake-deck';

const createStore = () => {
  const kept = new Map<string, string>();
  return {
    getItem: (name: string) => kept.get(name) ?? null,
    setItem: (name: string, text: string) => {
      kept.set(name, text);
    },
  };
};

describe('the ruler', () => {
  const small = { width: 1280, height: 720 };
  const large = { width: 2560, height: 1440 };

  it('remembers every size of monitor by itself', () => {
    const store = createStore();
    createRuler(store, () => small).keep(4.5);
    expect(createRuler(store, () => small).scale).toBe(4.5);
    expect(createRuler(store, () => large).scale).toBeUndefined();
    expect(createRuler(store, () => ({ ...small, height: 800 })).scale).toBeUndefined();
  });

  it.each([SCALES.least, SCALES.most])('takes the ends of the slider: %d', (scale) => {
    const store = createStore();
    createRuler(store, () => small).keep(scale);
    expect(createRuler(store, () => small).scale).toBe(scale);
  });

  it('knows the size until the window closes when nothing can be stored', () => {
    const ruler = createRuler({ getItem: () => null, setItem: () => undefined }, () => small);
    expect(ruler.scale).toBeUndefined();
    ruler.keep(4.5);
    expect(ruler.scale).toBe(4.5);
  });

  it.each(['', 'wide', '-3', '1.99', '14.01', 'NaN'])(
    'forgets what can not be right: "%s"',
    (text) => {
      const store = { getItem: () => text, setItem: () => undefined };
      expect(createRuler(store, () => small).scale).toBeUndefined();
    },
  );
});

describe('the real deck in three sizes', () => {
  const button = (name: string) => screen.getByRole('button', { name });
  const open = async (store = createStore()) => {
    const user = userEvent.setup();
    const { unmount } = render(App, { session: createSession(createFakeDeck(), store) });
    await waitFor(() => {
      expect(button('See the real deck')).toBeVisible();
    });
    await user.click(button('See the real deck'));
    return { user, store, unmount };
  };
  const caseWidth = () => {
    const box = button('Pad 1').parentElement;
    return parseFloat(box?.style.width ?? '');
  };

  it('begins with the planned 8 inch, and the case grows with the screen', async () => {
    const { user } = await open();
    expect(button('8 inch')).toHaveAttribute('aria-pressed', 'true');
    expect(screen.getByText('The case is 28.7 by 18.8 cm.')).toBeVisible();
    await user.click(button('5 inch'));
    expect(screen.getByText('The case is 22 by 14 cm.')).toBeVisible();
    const padWidth = button('Pad 1').style.width;
    const small = caseWidth();
    await user.click(button('7 inch'));
    expect(screen.getByText('The case is 28.2 by 19 cm.')).toBeVisible();
    expect(caseWidth()).toBeGreaterThan(small);
    expect(button('Pad 1').style.width).toBe(padWidth);
  });

  it('is drawn in real millimetres after a bank card was held to it, also the next time', async () => {
    const { user, store, unmount } = await open();
    await user.click(button('True size'));
    const slider = screen.getByRole('slider', { name: 'Width of the card' });
    await fireEvent.input(slider, { target: { value: '428' } });
    expect(screen.getByText('Bank card').style.width).toBe('428px');
    await user.click(button('It fits'));
    expect(caseWidth()).toBeCloseTo(((DECKS[PLANNED_AT]?.width ?? 0) * 428) / CARD.width, 1);
    unmount();

    const again = await open(store);
    await again.user.click(button('True size'));
    expect(caseWidth()).toBeCloseTo(((DECKS[PLANNED_AT]?.width ?? 0) * 428) / CARD.width, 1);
    await again.user.click(button('Measure again'));
    expect(screen.getByRole('slider', { name: 'Width of the card' })).toHaveValue('428');
  });
});
