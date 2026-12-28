import { afterEach, describe, expect, it, vi } from 'vitest';
import { isArrow, nextPlace, openTab, stayAt, steer } from './steer';

const box = (left: number, top: number, width = 10, height = 10) => ({ left, top, width, height });

describe('the next place', () => {
  const places = [box(20, 0), box(40, 0), box(20, 20), box(0, 20)];

  it('is the closest one in that direction', () => {
    expect(nextPlace(box(0, 0), places, 'right')).toBe(0);
    expect(nextPlace(box(0, 0), places, 'down')).toBe(3);
    expect(nextPlace(box(40, 20), places, 'left')).toBe(2);
    expect(nextPlace(box(0, 20), [box(0, 0), box(20, 0)], 'up')).toBe(0);
  });

  it('is in the next row, however far to the side that is', () => {
    expect(nextPlace(box(0, 0), [box(0, 40), box(300, 20), box(400, 20)], 'down')).toBe(1);
    expect(nextPlace(box(0, 60), [box(0, 0), box(300, 20)], 'up')).toBe(1);
  });

  it('stays in the row to the side', () => {
    expect(nextPlace(box(0, 0), [box(12, 30), box(60, 0)], 'right')).toBe(1);
    expect(nextPlace(box(0, 0), [box(20, 5), box(60, 0)], 'right')).toBe(0);
    expect(nextPlace(box(0, 0), [box(20, 9)], 'right')).toBeUndefined();
  });

  it('is the one right above or below, also when that is much wider', () => {
    expect(nextPlace(box(80, 0), [box(0, 20, 100), box(110, 20)], 'down')).toBe(0);
  });

  it('goes over no row of a column beside something high', () => {
    const column = [box(0, 20, 50, 100), box(60, 20), box(60, 40), box(60, 80)];
    expect(nextPlace(box(62, 0), column, 'down')).toBe(1);
    expect(nextPlace(box(60, 20), column.slice(2), 'down')).toBe(0);
    expect(nextPlace(box(0, 20, 50, 100), column.slice(1), 'right', box(0, 75))).toBe(2);
  });

  it('is nowhere at the edge', () => {
    expect(nextPlace(box(0, 0), places, 'left')).toBeUndefined();
    expect(nextPlace(box(0, 0), [], 'right')).toBeUndefined();
  });
});

describe('steering', () => {
  afterEach(() => {
    document.body.replaceChildren();
    // Every test is another page, so that the frame begins again.
    document.body.dataset.page = expect.getState().currentTestName ?? '';
  });
  const screenWith = (html: string) => {
    document.body.innerHTML = html;
    return document.body;
  };

  const at = () => document.activeElement?.id;
  const focus = (id: string) => {
    document.getElementById(id)?.focus();
  };

  it('begins at the page that is open, where the frame is', () => {
    const screen = screenWith(
      '<nav><button id="one"></button><button id="two" aria-current="page"></button></nav><button id="below"></button>',
    );
    putAt(screen.querySelector('#below'), 20);
    steer(screen, 'ok');
    expect(at()).toBe('two');
    screen.querySelector('#two')?.remove();
    steer(screen, 'down');
    expect(at()).toBe('below');
  });

  it('presses with OK', () => {
    const screen = screenWith('<nav><button aria-current="page">One</button></nav>');
    const pressed = vi.fn();
    screen.querySelector('button')?.addEventListener('click', pressed);
    steer(screen, 'ok');
    expect(pressed).toHaveBeenCalledOnce();
  });

  it('goes on from where it was after something else had the focus', () => {
    const screen = screenWith(
      '<section><button id="one"></button><button id="two"></button><button id="three"></button></section><button id="pad"></button>',
    );
    const inside = screen.querySelector('section') ?? screen;
    ['#one', '#two', '#three'].forEach((id, place) => {
      putAt(screen.querySelector(id), place * 20);
    });
    steer(inside, 'down');
    expect(at()).toBe('two');
    focus('pad');
    steer(inside, 'down');
    expect(at()).toBe('three');
    stayAt(inside, inside.querySelector('#one'));
    focus('pad');
    steer(inside, 'down');
    expect(at()).toBe('two');
  });

  it('leaves the tab of the page before when another one opens', () => {
    const screen = screenWith('<nav><button id="one"></button><button id="two"></button></nav>');
    const two = screen.querySelector<HTMLElement>('#two');
    focus('one');
    if (two) openTab(two);
    expect(at()).toBe('two');
    screen.querySelector('#one')?.setAttribute('data-at', '');
    two?.blur();
    if (two) openTab(two);
    expect(screen.querySelector('[data-at]')).toBeNull();
    expect(at()).toBe('');
  });

  it('goes through a row of choices with up and down', () => {
    const choice = (id: string) =>
      `<select id="${id}"><option>1</option><option>2</option></select>`;
    const screen = screenWith(
      `<button id="above"></button>${choice('one')}${choice('two')}<button id="below"></button>`,
    );
    const place = (id: string, left: number, top: number) => {
      vi.spyOn(screen.querySelector(id) ?? document.body, 'getBoundingClientRect').mockReturnValue(
        new DOMRect(left, top, 10, 10),
      );
    };
    place('#above', 0, 0);
    place('#one', 0, 20);
    place('#two', 20, 20);
    place('#below', 0, 40);
    focus('above');
    const walk = (arrow: 'up' | 'down') =>
      [1, 2, 3].map(() => {
        steer(screen, arrow);
        return at();
      });
    expect(walk('down')).toEqual(['one', 'two', 'below']);
    expect(walk('up')).toEqual(['one', 'above', 'above']);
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

  it('goes on beside a slider of the last row with down, because left and right turn it', () => {
    const screen = screenWith(
      '<button id="above"></button><input id="number"><input id="speed" type="range"><input id="swing" type="range">',
    );
    const at = (name: string, left: number, top: number) => {
      vi.spyOn(
        screen.querySelector(`#${name}`) ?? document.body,
        'getBoundingClientRect',
      ).mockReturnValue(new DOMRect(left, top, 10, 10));
    };
    at('above', 20, 0);
    at('number', 0, 20);
    at('speed', 20, 20);
    at('swing', 40, 20);
    screen.querySelector<HTMLElement>('#above')?.focus();
    const walked = (['down', 'down', 'down', 'up'] as const).map((arrow) => {
      steer(screen, arrow);
      return document.activeElement?.id;
    });
    expect(walked).toEqual(['speed', 'swing', 'swing', 'above']);
  });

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
    putAt(screen.querySelector('[data-scrolls]'), 20, 40);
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
      '<div data-scrolls><button>One</button></div><article data-reads></article>',
    );
    screen.querySelector('button')?.focus();
    steer(screen, 'right');
    expect(screen.querySelector('article')?.scrollTop).toBeGreaterThan(0);
    steer(screen, 'left');
    expect(screen.querySelector('article')?.scrollTop).toBe(0);
  });
});
