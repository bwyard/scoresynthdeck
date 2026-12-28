import { afterEach, describe, expect, it, vi } from 'vitest';
import { isArrow, nextPlace, steer } from './steer';

const box = (left: number, top: number, width = 10, height = 10) => ({ left, top, width, height });

describe('the next place', () => {
  const places = [box(20, 0), box(40, 0), box(20, 20), box(0, 20)];

  it('is the closest one in that direction', () => {
    expect(nextPlace(box(0, 0), places, [1, 0])).toBe(0);
    expect(nextPlace(box(0, 0), places, [0, 1])).toBe(3);
  });

  it('is straight ahead when it can be', () => {
    expect(nextPlace(box(0, 0), [box(12, 30), box(60, 0)], [1, 0])).toBe(1);
    expect(nextPlace(box(0, 0), [box(30, 12), box(0, 60)], [0, 1])).toBe(1);
    expect(nextPlace(box(0, 0), [box(20, 5), box(60, 0)], [1, 0])).toBe(0);
  });

  it('is nowhere at the edge', () => {
    expect(nextPlace(box(0, 0), places, [-1, 0])).toBeUndefined();
    expect(nextPlace(box(0, 0), [], [1, 0])).toBeUndefined();
  });
});

describe('steering', () => {
  afterEach(() => {
    document.body.replaceChildren();
  });
  const screenWith = (html: string) => {
    document.body.innerHTML = html;
    return document.body;
  };

  it('begins at the view that is open', () => {
    const screen = screenWith('<button>One</button><button aria-current="page">Two</button>');
    steer(screen, 'down');
    expect(document.activeElement).toHaveTextContent('Two');
  });

  it('presses with OK', () => {
    const screen = screenWith('<button aria-current="page">One</button>');
    const pressed = vi.fn();
    screen.querySelector('button')?.addEventListener('click', pressed);
    steer(screen, 'ok');
    expect(pressed).not.toHaveBeenCalled();
    steer(screen, 'ok');
    expect(pressed).toHaveBeenCalledOnce();
  });

  it('leaves out a button that can not be pressed', () => {
    const screen = screenWith(
      '<button id="from"></button><button id="off" disabled></button><button id="on"></button>',
    );
    ['#from', '#off', '#on'].forEach((id, at) => {
      putAt(screen.querySelector(id), at * 20);
    });
    screen.querySelector<HTMLElement>('#from')?.focus();
    steer(screen, 'down');
    expect(document.activeElement?.id).toBe('on');
  });

  it('turns a slider by its own step, and says so', () => {
    const screen = screenWith('<input type="range" min="0" max="1" step="0.25" value="0.5">');
    const slider = screen.querySelector('input');
    const heard = vi.fn();
    slider?.addEventListener('input', heard);
    slider?.focus();
    steer(screen, 'left');
    expect(slider?.value).toBe('0.25');
    expect(heard).toHaveBeenCalledOnce();
  });

  it('turns a slider and a list with left and right, up to their ends', () => {
    const screen = screenWith(
      '<input type="range" min="0" max="2" value="1"><select><option>1</option><option>2</option></select>',
    );
    const [slider, list] = [screen.querySelector('input'), screen.querySelector('select')];
    slider?.focus();
    ['right', 'right'].filter(isArrow).forEach((arrow) => {
      steer(screen, arrow);
    });
    expect(slider?.value).toBe('2');
    list?.focus();
    steer(screen, 'left');
    expect(list?.selectedIndex).toBe(0);
    steer(screen, 'right');
    steer(screen, 'right');
    expect(list?.selectedIndex).toBe(1);
  });

  /** Nothing has a size in these tests, so they say where everything is. */
  const putAt = (element: Element | null, top: number, height = 10) => {
    vi.spyOn(element ?? document.body, 'getBoundingClientRect').mockReturnValue(
      new DOMRect(0, top, 10, height),
    );
  };

  it('does not go to what is out of sight in a list, unless it is in that list already', () => {
    const screen = screenWith(
      '<button id="tab"></button><div data-scrolls><button id="hidden"></button><button id="seen"></button></div>',
    );
    putAt(screen.querySelector('#tab'), 0);
    putAt(screen.querySelector('[data-scrolls]'), 40, 40);
    putAt(screen.querySelector('#hidden'), 20);
    putAt(screen.querySelector('#seen'), 45);
    screen.querySelector<HTMLElement>('#tab')?.focus();
    steer(screen, 'down');
    expect(document.activeElement?.id).toBe('seen');
    steer(screen, 'up');
    expect(document.activeElement?.id).toBe('hidden');
  });

  it('comes back to what is chosen in a list, and not to what is beside it', () => {
    const screen = screenWith(
      '<button id="from"></button><div data-scrolls><button id="near"></button><button id="chosen" data-chosen></button></div>',
    );
    putAt(screen.querySelector('#from'), 0);
    putAt(screen.querySelector('#near'), 20);
    putAt(screen.querySelector('#chosen'), 40);
    screen.querySelector<HTMLElement>('#from')?.focus();
    steer(screen, 'down');
    expect(document.activeElement?.id).toBe('chosen');
    steer(screen, 'up');
    expect(document.activeElement?.id).toBe('near');
  });

  it('moves the text beside a menu with right and left', () => {
    const screen = screenWith(
      '<div data-scrolls><button aria-current="page">One</button></div><article data-reads></article>',
    );
    steer(screen, 'down');
    steer(screen, 'right');
    expect(screen.querySelector('article')?.scrollTop).toBeGreaterThan(0);
    steer(screen, 'left');
    expect(screen.querySelector('article')?.scrollTop).toBe(0);
  });
});
