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
});
