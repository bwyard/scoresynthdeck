import { screen, waitFor, within } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { keepPlace, stayAt, steer } from './steer';
import { button, open } from './test/app';

const framed = () => document.querySelector('[data-at]')?.textContent.trim();

describe('the frame, when what it is at is replaced', () => {
  beforeEach(() => {
    vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockImplementation(function (
      this: HTMLElement,
    ) {
      const [left = 0, top = 0] = (this.dataset.place ?? '').split(' ').map(Number);
      return new DOMRect(left, top, 10, 10);
    });
    return () => {
      vi.restoreAllMocks();
    };
  });
  afterEach(() => {
    document.body.replaceChildren();
    delete document.body.dataset.page;
  });
  const at = (left: number, top: number, name: string, more = '') =>
    `<button data-place="${String(left)} ${String(top)}" ${more}>${name}</button>`;
  const group = (name: string, ...buttons: readonly string[]) =>
    `<div role="group" aria-label="${name}">${buttons.join('')}</div>`;
  const page = (
    content: string,
  ) => `<nav aria-label="Top bar">${at(0, 0, 'Tab', 'aria-current')}</nav>
    <main><header aria-label="Where you are">${at(40, 40, 'Out')}</header>${content}</main>`;
  const find = (name: string) =>
    [...document.querySelectorAll('button')].find((it) => it.textContent === name) ?? null;
  /** Comes to a button, and then the page changes. */
  const change = (name: string, before: string, after: () => void) => {
    document.body.innerHTML = page(before);
    stayAt(document.body, find(name));
    after();
    steer(document.body, 'ok');
    return framed();
  };
  const replace = (name: string, next: string) => () => {
    const old = find(name);
    if (old) old.outerHTML = next;
  };

  it('goes to the nearest thing that is left in the same group', () => {
    const before = group('Bottom', at(0, 90, 'Far'), at(40, 90, 'Start')) + at(40, 80, 'Beside');
    expect(change('Start', before, replace('Start', at(50, 90, 'End')))).toBe('End');
  });

  it('would rather be at what can be pressed, but stays in the group when nothing can', () => {
    const start = group('Bottom', at(40, 90, 'Start')) + at(40, 80, 'Beside');
    const off = at(40, 90, 'Off', 'disabled');
    expect(change('Start', start, replace('Start', off + at(0, 90, 'On')))).toBe('On');
    expect(change('Start', start, replace('Start', off))).toBe('Off');
  });

  it('goes into the group that came instead, or else anywhere on the page but the way out', () => {
    const swap = (next: string) => () => {
      document.querySelector('[role=group]')?.remove();
      document.querySelector('main')?.insertAdjacentHTML('beforeend', next);
    };
    const before = group('Files in A', at(40, 60, 'Folder'));
    expect(change('Folder', before, swap(group('Files in B', at(40, 60, 'File'))))).toBe('File');
    expect(change('Folder', before, swap(at(200, 200, 'Else')))).toBe('Else');
  });

  it('goes with a button that is somewhere else now', () => {
    const before = group('Below', at(0, 90, 'Near'), at(20, 90, 'More')) + group('Above');
    const after = () => {
      find('More')?.remove();
      document
        .querySelector('[aria-label=Above]')
        ?.insertAdjacentHTML('beforeend', at(0, 60, 'Else') + at(90, 60, 'More'));
    };
    expect(change('More', before, after)).toBe('More');
  });

  it('comes to the answer that changes nothing first', () => {
    const question = `<p role="alert">Sure?</p>${at(0, 60, 'No')}${at(50, 60, 'Yes')}`;
    const before = group('Mine', at(0, 60, 'Keep'), at(50, 60, 'Throw away'));
    expect(
      change('Throw away', before, () => {
        const mine = document.querySelector('[role=group]');
        if (mine) mine.outerHTML = question;
      }),
    ).toBe('No');
  });

  it('begins at the top again on another page', () => {
    const before = group('Bottom', at(40, 90, 'Start'));
    expect(
      change('Start', before, () => {
        document.body.dataset.page = 'other';
        replace('Start', at(40, 90, 'End'))();
      }),
    ).toBe('Tab');
  });

  it('is there before the next press', async () => {
    document.body.innerHTML = page(group('Bottom', at(40, 90, 'Start')));
    const leave = keepPlace(document.body);
    stayAt(document.body, find('Start'));
    replace('Start', at(40, 90, 'End'))();
    await waitFor(() => {
      expect(framed()).toBe('End');
    });
    leave();
  });
});

describe('OK twice on a button that is replaced', () => {
  const page = () => within(screen.getByRole('region', { name: 'Screen' }));
  const press = (name: string | RegExp) => page().getByRole('button', { name });
  const openAt = async (...way: readonly string[]) => {
    const { deck, user } = await open();
    await way.reduce(async (before, name) => {
      await before;
      await user.click(button(name));
    }, Promise.resolve());
    const ok = async (then: string) => {
      deck.tapButton('ok');
      await waitFor(() => {
        expect(framed()).toBe(then);
      });
    };
    return { deck, ok };
  };

  it('ends a recording, and stays where it was recorded', async () => {
    const { ok } = await openAt('Sounds', 'My samples', 'Record a sample');
    press(/^Start recording/).focus();
    await ok('End recording');
    await ok('Record again');
    expect(press('Give it a name')).toBeVisible();
  });

  it('goes live, asks how to end it, and stays live', async () => {
    const { deck, ok } = await openAt('Settings', 'Playing live');
    press('Play live').focus();
    await ok('Stop playing live');
    await ok('Stay live');
    await ok('Stop playing live');
    expect(deck.endLive).not.toHaveBeenCalled();
  });
});
