/** These run inside the window. Each has to hold everything it uses. */

export type Place = 'window' | 'screen';
type Spot = { x: number; y: number } | { problem: string };

/**
 * Where to press a button, `right` and `down` being parts of it from 0 to 1. `screen` is the deck's own
 * screen, `window` is all around it. When many rows have the same buttons, the name begins with that of
 * the row, as in "Layer 1 › Group 2".
 */
export const findSpot = (named: string, place: Place, right: number, down: number): Spot => {
  const nameOf = (button: Element) =>
    button.getAttribute('aria-label') ??
    [...button.childNodes]
      .filter(({ nodeName }) => !['KBD', 'SMALL'].includes(nodeName))
      .map(({ textContent }) => textContent)
      .join('')
      .trim()
      .replace(/\s+/g, ' ');
  const zoomOf = (part: Element | null): number =>
    part ? Number(getComputedStyle(part).zoom) * zoomOf(part.parentElement) : 1;

  const [name = '', row] = named.split(' › ').toReversed();
  const isInRow = (button: Element) =>
    row === undefined || button.closest(`[role=group][aria-label^="${row}"]`) !== null;
  const buttons = [...document.querySelectorAll('button')].filter(
    (button) => Boolean(button.closest('.device')) === (place === 'screen') && isInRow(button),
  );
  const button = buttons.find((it) => nameOf(it) === name || nameOf(it).startsWith(`${name},`));
  if (!button) {
    return {
      problem: `no button "${named}" in the ${place}, only: ${buttons.map(nameOf).join(' | ')}`,
    };
  }
  button.scrollIntoView({ block: 'nearest' });
  const { x, y, width, height } = button.getBoundingClientRect();
  // WebKit gives the place before zooming, other engines the place after it.
  const spot = [zoomOf(button), 1]
    .map((zoom) => ({ x: (x + width * right) * zoom, y: (y + height * down) * zoom }))
    .find((it) => button.contains(document.elementFromPoint(it.x, it.y)));
  return spot ?? { problem: `"${named}" is behind something or outside the window` };
};

export const countPictures = (done: (reply: { found: number }) => void, milliseconds: number) => {
  const end = performance.now() + milliseconds;
  const draw = (pictures: number) => {
    requestAnimationFrame(() => {
      if (performance.now() < end) draw(pictures + 1);
      else done({ found: pictures });
    });
  };
  draw(0);
};

/** Asks the app behind the window for something, as the window does it itself. */
export const askApp = (
  done: (reply: { found: unknown } | { problem: string }) => void,
  command: string,
  details: Readonly<Record<string, unknown>>,
) => {
  const { __TAURI_INTERNALS__: app } = window as unknown as {
    __TAURI_INTERNALS__: { invoke: (command: string, details: unknown) => Promise<unknown> };
  };
  app.invoke(command, details).then(
    (found) => {
      done({ found });
    },
    (error: unknown) => {
      done({ problem: `${command}: ${String(error)}` });
    },
  );
};

/** Where the cap of a slider beside the screen is, when the slider is at `part` from 0 to 1. */
export const findCap = (name: string, part: number): Spot => {
  const slider = [...document.querySelectorAll<HTMLElement>('input[type=range]')].find(
    (it) => it.getAttribute('aria-label') === name && !it.closest('.device'),
  );
  if (!slider) return { problem: `no slider is called "${name}"` };
  const { x, y, width, height } = slider.getBoundingClientRect();
  const shrunk = Math.max(width, height) / slider.offsetWidth;
  const cap = parseFloat(getComputedStyle(slider).getPropertyValue('--long')) * shrunk;
  const along = (length: number, at: number) => cap / 2 + (length - cap) * at;
  return height > width
    ? { x: x + width / 2, y: y + along(height, 1 - part) }
    : { x: x + along(width, part), y: y + height / 2 };
};

/** How large the place is where a finger presses this button of the deck's screen, in millimetres. */
export const fingerRoom = (name: string, screenWidth: number) => {
  const screen = document.querySelector('.device');
  const button = screen?.querySelector(`[aria-label^="${name}"]`);
  if (!screen || !button) return [];
  const zoomOf = (part: Element | null): number =>
    part ? Number(getComputedStyle(part).zoom) * zoomOf(part.parentElement) : 1;
  const { left, top, width, height } = button.getBoundingClientRect();
  const isOn = (right: number, down: number) => document.elementFromPoint(right, down) === button;
  // WebKit gives the place before zooming, other engines the place after it.
  const zoom = [zoomOf(button), 1].find((by) =>
    isOn((left + width / 2) * by, (top + height / 2) * by),
  );
  if (zoom === undefined) return [];
  const [x, y] = [(left + width / 2) * zoom, (top + height / 2) * zoom];
  const reach = (right: number, down: number, at = 0): number =>
    isOn(x + right * (at + 1), y + down * (at + 1)) ? reach(right, down, at + 1) : at;
  const scale = screenWidth / (screen.getBoundingClientRect().width * zoom);
  return [reach(-1, 0) + reach(1, 0), reach(0, -1) + reach(0, 1)].map((size) => size * scale);
};

/** What is in the frame of the arrows, or nothing when no frame is seen. */
export const framed = () => {
  const found = [...document.querySelectorAll('.device :is(button, input, select)')].filter(
    (it) =>
      parseFloat(getComputedStyle(it).outlineWidth) >= 2 &&
      getComputedStyle(it).outlineStyle === 'solid',
  );
  return found.map((it) => it.getAttribute('aria-label') ?? it.textContent.trim());
};

/**
 * Goes over the screen with nothing but the arrows beside it, until everything was in the frame or no arrow leads to
 * anything new. Says what was never in it.
 */
export const walkWithArrows = () => {
  const arrows = { down: '▼', up: '▲', right: '▶', left: '◀' };
  const ways = ['down', 'up', 'right', 'left'] as const;
  type Way = (typeof ways)[number];
  const MOST = 5_000;
  const screen = document.querySelector('.device');
  const keys = [...document.querySelectorAll<HTMLElement>('.case button')];
  const press = (way: Way) => {
    keys.find((key) => !key.closest('.device') && key.textContent.trim() === arrows[way])?.click();
  };
  const all = [
    ...(screen?.querySelectorAll<HTMLElement>('button:not(:disabled), input, select') ?? []),
  ].filter((it) => it.getClientRects().length > 0 && !it.closest('[inert]'));
  const nameOf = (it: Element) => it.getAttribute('aria-label') ?? it.textContent.trim();
  const isTurned = (it?: Element) => it?.matches('select, input[type=range]') ?? false;
  const known = new Map<number, Map<Way, number>>();
  const isNew = (at: number) => (way: Way) =>
    !known.get(at)?.has(way) && !(isTurned(all[at]) && (way === 'left' || way === 'right'));

  /** The shortest way to an arrow that was not pressed yet. */
  const plan = (from: number): readonly Way[] | undefined => {
    let front: readonly { at: number; way: readonly Way[] }[] = [{ at: from, way: [] }];
    const seen = new Set([from]);
    while (front.length > 0) {
      for (const { at, way } of front) {
        const next = ways.find(isNew(at));
        if (next) return [...way, next];
      }
      front = front.flatMap(({ at, way }) =>
        [...(known.get(at) ?? [])].flatMap(([step, to]) => {
          if (seen.has(to)) return [];
          seen.add(to);
          return [{ at: to, way: [...way, step] }];
        }),
      );
    }
    return undefined;
  };

  press('down');
  let now = all.findIndex((it) => it === document.activeElement);
  const reached = new Set([now]);
  let presses = 1;
  while (reached.size < all.length && presses < MOST) {
    const way = plan(now);
    if (!way) break;
    way.forEach((step) => {
      const before = now;
      press(step);
      presses += 1;
      now = all.findIndex((it) => it === document.activeElement);
      known.set(before, new Map([...(known.get(before) ?? []), [step, now]]));
      reached.add(now);
    });
  }
  return { count: all.length, missed: all.filter((_, at) => !reached.has(at)).map(nameOf) };
};

/** Moves a slider, or picks from a list by how its words begin. */
export const setTo = (name: string, value: string, place: Place) => {
  const controls = [...document.querySelectorAll('input[type=range], select')].filter(
    (it): it is HTMLInputElement | HTMLSelectElement =>
      it.getAttribute('aria-label') === name &&
      Boolean(it.closest('.device')) === (place === 'screen'),
  );
  const [control] = controls;
  if (!control) return `nothing in the ${place} is called "${name}"`;
  if (control instanceof HTMLSelectElement) {
    const option = [...control.options].find(({ text }) => text.startsWith(value));
    if (!option) return `"${name}" has no "${value}"`;
    control.value = option.value;
    control.dispatchEvent(new Event('change', { bubbles: true }));
    return '';
  }
  control.value = value;
  control.dispatchEvent(new Event('input', { bubbles: true }));
  return '';
};

export const textOf = (selector: string) =>
  [...document.querySelectorAll(selector)].map(({ textContent }) =>
    textContent.replace(/\s+/g, ' ').trim(),
  );

/** How many rows and columns these parts lie in. */
export const layoutOf = (selector: string) => {
  const places = [...document.querySelectorAll(selector)].map((part) =>
    part.getBoundingClientRect(),
  );
  const differ = (all: readonly number[]) => new Set(all.map(Math.round)).size;
  return { rows: differ(places.map(({ y }) => y)), columns: differ(places.map(({ x }) => x)) };
};

/** How many notes the app itself has in the open part, whatever is written down. */
export const countNotes = async () => {
  type Shown = { song: { layers: readonly { notes: readonly unknown[] }[] } };
  type Inside = { __TAURI_INTERNALS__: { invoke: (command: string) => Promise<Shown> } };
  const { song } = await (window as unknown as Inside).__TAURI_INTERNALS__.invoke('everything');
  return song.layers.flatMap(({ notes }) => notes).length;
};

/** All text on the deck's screen that is cut off, or that falls off its button or the screen. */
export const textThatDoesNotFit = () => {
  const screen = document.querySelector('.device');
  if (!screen) return ['there is no screen'];
  /** Letters have a little empty room above and below them, which may stick out. */
  const SPARE = 2;
  const scrolls = (part: Element | null): boolean =>
    part !== null &&
    part !== screen &&
    (['auto', 'scroll'].includes(getComputedStyle(part).overflowY) || scrolls(part.parentElement));
  const isCut = (part: Element) =>
    part.clientWidth > 0 &&
    (part.scrollWidth > part.clientWidth + 1 || part.scrollHeight > part.clientHeight + 1);
  /** The room for a finger around a small button sticks out of it too, and nothing is cut off there. */
  const hides = (part: Element) => getComputedStyle(part).overflow !== 'visible';
  const isOutside = (text: Node, box: Element) => {
    const range = document.createRange();
    range.selectNodeContents(text);
    const { left, right, top, bottom, width } = range.getBoundingClientRect();
    const edge = box.getBoundingClientRect();
    const isBeside = left < edge.left - 1 || right > edge.right + 1;
    const isAboveOrBelow = top < edge.top - SPARE || bottom > edge.bottom + SPARE;
    return width > 0 && (isBeside || isAboveOrBelow);
  };
  const mistakeOf = (part: Element, text: Node) => {
    const button = part.closest('button');
    if (button && isOutside(text, button)) return 'does not fit on its button';
    if (button ? hides(button) && isCut(button) : isCut(part)) return 'is cut off';
    return !scrolls(part) && isOutside(text, screen) ? 'falls off the screen' : '';
  };

  return [...screen.querySelectorAll(':not(select, option, style)')].flatMap((part) =>
    [...part.childNodes]
      .filter((node) => node.nodeType === Node.TEXT_NODE && node.textContent?.trim())
      .map((text) => ({ said: text.textContent?.trim() ?? '', mistake: mistakeOf(part, text) }))
      .filter(({ mistake }) => mistake)
      .map(({ said, mistake }) => `"${said}" ${mistake}`),
  );
};

/** Buttons of the deck's screen that lie on another one. What is scrolled away does not count. */
export const buttonsOnOthers = () => {
  type Box = Readonly<{ left: number; right: number; top: number; bottom: number }>;
  const both = (a: Box, b: Box): Box => ({
    left: Math.max(a.left, b.left),
    right: Math.min(a.right, b.right),
    top: Math.max(a.top, b.top),
    bottom: Math.min(a.bottom, b.bottom),
  });
  const seen = (part: Element, box: Box): Box => {
    const around = part.parentElement;
    if (!around) return box;
    const isWhole = getComputedStyle(around).overflowY === 'visible';
    return seen(around, isWhole ? box : both(box, around.getBoundingClientRect()));
  };
  // What is under an open box is meant to be covered, and can not be touched.
  const free = [...document.querySelectorAll('.device button')].filter(
    (button) => !button.closest('[inert]'),
  );
  const buttons = free.map((button) => ({
    name: button.textContent.trim(),
    box: seen(button, button.getBoundingClientRect()),
  }));
  return buttons.flatMap(({ name, box }, at) =>
    buttons
      .slice(at + 1)
      .filter((other) => {
        const { left, right, top, bottom } = both(box, other.box);
        return right - left > 1 && bottom - top > 1;
      })
      .map((other) => `"${name}" and "${other.name}" lie on each other`),
  );
};

/** How far the page and the deck's screen reach, next to the size of the window. */
export const sizes = () => {
  const { scrollWidth, scrollHeight } = document.documentElement;
  return {
    window: { width: innerWidth, height: innerHeight },
    page: { width: scrollWidth, height: scrollHeight },
  };
};

type News = { readonly event: string; readonly payload: unknown };
type Tauri = {
  readonly invoke: (command: string, given: unknown) => unknown;
  readonly transformCallback: (hear: (news: News) => void) => number;
};
type Counting = typeof window & { __TAURI_INTERNALS__: Tauri; __news?: readonly News[] };

/** From now on, keeps what the deck tells about its place in the song and the sound it makes. */
export const keepNews = () => {
  const page = window as Counting;
  const isKeeping = page.__news !== undefined;
  page.__news = [];
  if (isKeeping) return;
  const { invoke, transformCallback } = page.__TAURI_INTERNALS__;
  const handler = transformCallback((news) => {
    page.__news = [...(page.__news ?? []), news];
  });
  ['step', 'drawing', 'lost'].forEach((event) => {
    void invoke('plugin:event|listen', { event, target: { kind: 'Any' }, handler });
  });
};

export const readNews = () => {
  const news = (window as Counting).__news ?? [];
  const drawings = news.filter(({ event }) => event === 'drawing');
  return {
    steps: news.filter(({ event }) => event === 'step').map(({ payload }) => payload),
    drawings: drawings.length,
    withSound: drawings.filter(({ payload }) => Array.isArray(payload) && payload.length > 0)
      .length,
    lost: news.filter(({ event }) => event === 'lost').map(({ payload }) => payload),
  };
};
