import { fireEvent, screen, waitFor, within } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { HOLD_MS } from './holding';
import { nameOf } from './help';
import { jump } from './steer';
import { button, openDrawn, status } from './test/app';

describe('jumping from group to group', () => {
  afterEach(() => {
    document.body.replaceChildren();
    // Every test is another page, so that the frame begins again.
    document.body.dataset.page = expect.getState().currentTestName ?? '';
  });
  const PAGE = `
    <nav aria-label="Top bar"><button id="main"></button><button id="beat" aria-current="page"></button></nav>
    <header aria-label="Where you are"><section aria-label="Play"><button id="play"></button></section><button id="back"></button></header>
    <section><div data-scrolls role="group" aria-label="Parts"><button id="one"></button><button id="two" data-chosen></button></div>
    <div role="group" aria-label="Change it"><button id="first"></button><button id="last"></button></div></section>
    <button id="alone" aria-label="Play here"></button>`;
  const at = () => document.activeElement?.id;
  const go = (...arrows: ('up' | 'down' | 'ok')[]) =>
    arrows.map((arrow) => [jump(document.body, arrow), at()]);

  it('goes down through all of them, and comes to what is chosen in a list', () => {
    document.body.innerHTML = PAGE;
    expect(go('down', 'down', 'down', 'down', 'down')).toEqual([
      ['Where you are', 'play'],
      ['Parts', 'two'],
      ['Change it', 'first'],
      ['Play here', 'alone'],
      [undefined, 'alone'],
    ]);
  });

  it('goes up from anywhere in a group to the group before, and ends at the page that is open', () => {
    document.body.innerHTML = PAGE;
    document.getElementById('last')?.focus();
    expect(go('up', 'up', 'up', 'up')).toEqual([
      ['Parts', 'two'],
      ['Where you are', 'play'],
      ['Top bar', 'beat'],
      [undefined, 'beat'],
    ]);
  });

  it('stops at every block of a long list, and at what is chosen in one', () => {
    document.body.innerHTML = `
      <nav aria-label="Top bar"><button id="main"></button></nav>
      <div data-scrolls role="group" aria-label="Sounds">
        <button id="piano" data-block="Keys"></button><button id="organ"></button>
        <button id="pianos" data-block="More keys"></button><button id="organs"></button>
        <button id="rock" data-block="Organs"></button><button id="jazz" aria-pressed="true"></button>
      </div>
      <button id="alone" aria-label="Play here"></button>`;
    expect(go('down', 'down', 'down', 'down', 'up', 'up')).toEqual([
      ['Keys', 'piano'],
      ['More keys', 'pianos'],
      ['Organs', 'jazz'],
      ['Play here', 'alone'],
      ['Organs', 'jazz'],
      ['More keys', 'pianos'],
    ]);
  });

  it('goes back to the top bar with OK, and presses nothing', () => {
    document.body.innerHTML = PAGE;
    const pressed = vi.fn();
    document.body.addEventListener('click', pressed, { once: true });
    document.getElementById('last')?.focus();
    expect(go('ok')).toEqual([['Top bar', 'beat']]);
    expect(pressed).not.toHaveBeenCalled();
    document.body.removeEventListener('click', pressed);
  });
});

describe('the drawn arrows', () => {
  beforeEach(() => {
    vi.useFakeTimers({ shouldAdvanceTime: true });
    return () => {
      vi.useRealTimers();
    };
  });
  const framed = () => (document.activeElement ? nameOf(document.activeElement) : '');
  const inBar = () =>
    within(screen.getByRole('group', { name: 'Bottom bar' }))
      .getAllByRole('button')
      .map(nameOf);
  /** A finger or the mouse. The click only comes when it is let go on the same button. */
  const press = async (name: string, time: number) => {
    await fireEvent.pointerDown(button(name), { button: 0 });
    await vi.advanceTimersByTimeAsync(time);
    await fireEvent.pointerUp(button(name), { button: 0 });
    await fireEvent(button(name), new MouseEvent('click', { bubbles: true, detail: 1 }));
  };

  it('jump when they are held, say where to, and press nothing', async () => {
    await openDrawn();
    await press('▼', HOLD_MS);
    await press('▼', HOLD_MS * 5);
    expect(inBar()[0]).toBe(framed());
    expect(status()).toHaveTextContent('Bottom bar');
    await press('OK', HOLD_MS);
    expect(framed()).toBe('Main');
    expect(button('Shape')).toHaveAttribute('aria-pressed', 'false');
  });

  it('press once when they are tapped', async () => {
    await openDrawn();
    button('Song effects').focus();
    await press('OK', HOLD_MS / 2);
    await vi.advanceTimersByTimeAsync(HOLD_MS * 2);
    await waitFor(() => {
      expect(button('Song effects')).toHaveAttribute('aria-pressed', 'true');
    });
  });

  it('press once with a key or a screen reader, which only click', async () => {
    await openDrawn();
    button('Song effects').focus();
    await fireEvent.click(button('OK'));
    expect(button('Song effects')).toHaveAttribute('aria-pressed', 'true');
  });

  it('do nothing when the finger goes off them', async () => {
    await openDrawn();
    button('Song effects').focus();
    await fireEvent.pointerDown(button('OK'), { button: 0 });
    await fireEvent.pointerLeave(button('OK'));
    await vi.advanceTimersByTimeAsync(HOLD_MS * 2);
    expect(framed()).toBe('Song effects');
    expect(button('Song effects')).toHaveAttribute('aria-pressed', 'false');
  });
});
