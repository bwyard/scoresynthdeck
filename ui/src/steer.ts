import { inRange } from './notes';

/** The arrows and OK of the deck, which move over its screen without touching it. */
export const ARROWS = ['up', 'left', 'ok', 'right', 'down'] as const;
export type Arrow = (typeof ARROWS)[number];
/** Moves over a screen, by one step or to another group. Says the name of the group it jumped to. */
export type Steering = {
  step: (arrow: Arrow) => void;
  jump: (arrow: 'up' | 'down' | 'ok') => string | undefined;
};
export const isArrow = (name: string): name is Arrow => ARROWS.some((arrow) => arrow === name);

type Way = Exclude<Arrow, 'ok'>;
type Place = Pick<DOMRect, 'left' | 'top' | 'width' | 'height'>;
type Span = readonly [from: number, to: number];
/** A place, with the way somebody goes as `along`. It always goes up there, also for left and up. */
type Seen = { readonly along: Span; readonly across: Span };

const seenBy = ({ left, top, width, height }: Place, way: Way): Seen => {
  const x: Span = [left, left + width];
  const y: Span = [top, top + height];
  const back = ([from, to]: Span): Span => [-to, -from];
  return {
    up: { along: back(y), across: x },
    down: { along: y, across: x },
    left: { along: back(x), across: y },
    right: { along: x, across: y },
  }[way];
};

const middle = ([from, to]: Span) => (from + to) / 2;
/** How far they are apart. Less than nothing when they lie beside each other. */
const gap = (one: Span, other: Span) => Math.max(one[0], other[0]) - Math.min(one[1], other[1]);
/** Things in one row are seldom equally high, and those of the next row can begin a bit too soon. */
const SHARED = 0.25;
const isLevel = (one: Span, other: Span) =>
  -gap(one, other) > SHARED * Math.min(one[1] - one[0], other[1] - other[0]);

const compare = (one: readonly number[], other: readonly number[]) =>
  one.map((value, at) => value - (other[at] ?? 0)).find((difference) => difference !== 0) ?? 0;

/**
 * Which place is next. Up and down go to the next row, and never over one. Left and right stay in the row.
 * `near` is where somebody is in a list, when `from` is all of that list.
 */
export const nextPlace = (from: Place, places: readonly Place[], way: Way, near = from) => {
  const start = seenBy(from, way);
  const { across } = seenBy(near, way);
  const isSideways = way === 'left' || way === 'right';
  const ahead = places
    .map((place, at) => ({ ...seenBy(place, way), at }))
    .filter(
      ({ along, across: beside }) =>
        middle(along) > middle(start.along) &&
        (isSideways ? isLevel(start.across, beside) : !isLevel(start.along, along)),
    );
  /** Up and down stop at every row, wherever it is. To the side only what is right behind something waits. */
  const isBehind = (one: Seen, other: Seen) =>
    middle(other.along) < middle(one.along) &&
    !isLevel(one.along, other.along) &&
    (!isSideways || isLevel(one.across, other.across));
  return ahead
    .filter((one) => !ahead.some((other) => isBehind(one, other)))
    .map((one) => ({
      at: one.at,
      far: [
        Math.max(0, gap(one.across, across)),
        Math.abs(middle(one.across) - middle(across)),
        one.along[0],
      ],
    }))
    .toSorted((one, other) => compare(one.far, other.far))[0]?.at;
};

const changed = (element: HTMLElement, event: 'input' | 'change') => {
  element.dispatchEvent(new Event(event, { bubbles: true }));
};

const isTurned = (element: Element) =>
  element instanceof HTMLSelectElement ||
  (element instanceof HTMLInputElement && element.type === 'range');

/** Changes a slider or a list by one place. Says whether it was one. */
const adjust = (element: Element | null, by: number) => {
  if (element instanceof HTMLInputElement && element.type === 'range') {
    const next = element.valueAsNumber + by * Number(element.step || 1);
    element.valueAsNumber = inRange(next, Number(element.min), Number(element.max));
    changed(element, 'input');
    return true;
  }
  if (element instanceof HTMLSelectElement) {
    const next = element.selectedIndex + by;
    if (next >= 0 && next < element.options.length) {
      element.selectedIndex = next;
      changed(element, 'change');
    }
    return true;
  }
  return false;
};

const READ_BY = 60;
/** Moves the text beside a menu, when it is longer than its place. Says whether it could go on. */
const read = (screen: HTMLElement, current: HTMLElement, by: number) => {
  const text = current.closest('[data-scrolls]') && screen.querySelector('[data-reads]');
  if (!text) return false;
  const before = text.scrollTop;
  text.scrollTop = before + by * READ_BY;
  return text.scrollTop !== before;
};

/** A list shows what is chosen, also when a knob or a pad chose it. */
export const comeIntoView = (element: HTMLElement) => {
  element.scrollIntoView({ block: 'nearest' });
};

const listOf = (element: Element) => element.closest<HTMLElement>('[data-scrolls]');
const placeOf = (element: Element) => element.getBoundingClientRect();

/** What somebody comes to in a list from outside: what is chosen in it, or else what can be seen. */
const inSight = (list: HTMLElement, elements: readonly HTMLElement[]) => {
  const chosen = elements.filter((element) => element.matches('[data-chosen]'));
  if (chosen.length > 0) return chosen;
  const { top, bottom } = placeOf(list);
  return elements.filter((element) => {
    const { top: from, height } = placeOf(element);
    return top <= from + height / 2 && from + height / 2 <= bottom;
  });
};

const go = (
  from: Element,
  elements: readonly HTMLElement[],
  way: Way,
  near: Element = from,
): HTMLElement | undefined => {
  const next = nextPlace(placeOf(from), elements.map(placeOf), way, placeOf(near));
  return next === undefined ? undefined : elements[next];
};

/** Goes into a list, where nothing may be right ahead. */
const enter = (current: HTMLElement, elements: readonly HTMLElement[], way: Way) =>
  go(current, elements, way) ??
  elements
    .map((element) => {
      const [one, other] = [seenBy(placeOf(element), way), seenBy(placeOf(current), way)];
      return { element, far: Math.abs(middle(one.across) - middle(other.across)) };
    })
    .toSorted((one, other) => one.far - other.far)[0]?.element;

/**
 * Left and right change a slider or a choice. In a row that has nothing else, up and down go from one to the next,
 * because nothing else does. In the last row, down goes on beside a slider too, because nothing is below it.
 */
const nextTurned = (current: HTMLElement, others: readonly HTMLElement[], way: Way) => {
  if ((way !== 'up' && way !== 'down') || !isTurned(current)) return undefined;
  const row = others.filter((element) =>
    isLevel(seenBy(placeOf(element), way).along, seenBy(placeOf(current), way).along),
  );
  const isLast = way === 'down' && !go(current, others, way);
  return isLast || row.every(isTurned)
    ? go(current, row, way === 'down' ? 'right' : 'left')
    : undefined;
};

/** A list is one thing for whoever is outside of it, and has rows of its own for whoever is in it. */
const findNext = (all: readonly HTMLElement[], current: HTMLElement, way: Way) => {
  const own = listOf(current);
  const others = all.filter((element) => element !== current);
  const turned = nextTurned(current, others, way);
  if (turned) return turned;
  const inside =
    own &&
    go(
      current,
      others.filter((element) => own.contains(element)),
      way,
    );
  if (inside) return inside;
  const outside = others.filter((element) => !own?.contains(element));
  const lists = [...new Set(outside.flatMap((element) => listOf(element) ?? []))]
    .map((list) => ({
      list,
      seen: inSight(
        list,
        outside.filter((it) => list.contains(it)),
      ),
    }))
    .filter(({ seen }) => seen.length > 0);
  const things = [
    ...outside.filter((element) => !listOf(element)),
    ...lists.map(({ list }) => list),
  ];
  const next = go(own ?? current, things, way, current);
  const entered = lists.find(({ list }) => list === next);
  return entered ? enter(current, entered.seen, way) : next;
};

const TOUCHED = 'button:not(:disabled), input, select';
/** What is under a box that is open can't be touched until that is closed. */
const isUnder = (element: HTMLElement) => element.closest('[inert]') !== null;
const touchable = (screen: HTMLElement) =>
  [...screen.querySelectorAll<HTMLElement>(TOUCHED)].filter((element) => !isUnder(element));
/** On what the arrows go on from while something around the screen has the focus. */
const AT = 'data-at';

/** What the frame was at, for when that is replaced by something else. */
type Spot = {
  readonly element: HTMLElement;
  readonly page: string | undefined;
  readonly name: string;
  readonly place: Place;
  readonly groupPlace: Place;
  /** Its group and everything around that, up to the screen. */
  readonly around: readonly HTMLElement[];
};
const spots = new WeakMap<HTMLElement, Spot>();

const nameOf = (element: HTMLElement) =>
  element.getAttribute('aria-label') ?? element.textContent.trim();

const partsAround = (screen: HTMLElement, element: HTMLElement): readonly HTMLElement[] =>
  element === screen || !element.parentElement
    ? [element]
    : [element, ...partsAround(screen, element.parentElement)];

/** Remembers where somebody is on the screen, also when they touched it. */
export const stayAt = (screen: HTMLElement, element: EventTarget | null) => {
  if (!(element instanceof HTMLElement)) return;
  screen.querySelectorAll(`[${AT}]`).forEach((before) => {
    before.removeAttribute(AT);
  });
  element.setAttribute(AT, '');
  const group = groupOf(screen, element);
  spots.set(screen, {
    element,
    page: screen.dataset.page,
    name: nameOf(element),
    place: placeOf(element),
    groupPlace: placeOf(group),
    around: partsAround(screen, group),
  });
};

/** The button of the page that is open, or Main for a page that has none. */
const firstPlace = (screen: HTMLElement) =>
  screen.querySelector<HTMLElement>('nav > [aria-current]') ?? touchable(screen)[0];

const nearest = (elements: readonly HTMLElement[], to: Place) => {
  const there = seenBy(to, 'down');
  return elements
    .map((element) => {
      const { along, across } = seenBy(placeOf(element), 'down');
      const far = [
        Math.max(0, gap(along, there.along)) + Math.max(0, gap(across, there.across)),
        Math.abs(middle(along) - middle(there.along)) +
          Math.abs(middle(across) - middle(there.across)),
      ];
      return { element, far };
    })
    .toSorted((one, other) => compare(one.far, other.far))[0]?.element;
};

/** These lead to other pages, so nobody comes to them by accident. */
const WAYS_OUT = '[aria-label="Top bar"], [aria-label="Where you are"]';

/** What is left in a part of the page. What can't be pressed now only counts when there is nothing else. */
const leftIn = (part: HTMLElement) => {
  const all = [...part.querySelectorAll<HTMLElement>('button, input, select')].filter(
    (element) => part.closest(WAYS_OUT) ?? !element.closest(WAYS_OUT),
  );
  const usable = all.filter((element) => element.matches(TOUCHED) && !isUnder(element));
  return usable.length > 0 ? usable : all;
};

/** The first answer to a question changes nothing, so a second press by accident does no harm. */
const firstAnswer = (part: HTMLElement, elements: readonly HTMLElement[]) => {
  const question = part.querySelector('[role=alert]');
  return elements.find(
    (element) =>
      question && question.compareDocumentPosition(element) & Node.DOCUMENT_POSITION_FOLLOWING,
  );
};

/** The same button in another place, or else the nearest thing in what is left of its group. */
const instead = (screen: HTMLElement, { name, place, groupPlace, around }: Spot) => {
  const same = leftIn(screen).filter((element) => name !== '' && nameOf(element) === name);
  if (same.length === 1) return same[0];
  const part = around.find((one) => screen.contains(one) && leftIn(one).length > 0);
  if (!part) return undefined;
  const left = leftIn(part);
  const answer = firstAnswer(part, left);
  if (answer) return answer;
  const group = nearest([...new Set(left.map((element) => groupOf(screen, element)))], groupPlace);
  return nearest(
    left.filter((element) => groupOf(screen, element) === group),
    place,
  );
};

/** Puts the frame at what came instead of what it was at. On another page it begins again. */
const settle = (screen: HTMLElement) => {
  const spot = spots.get(screen);
  if (!spot || screen.contains(spot.element)) return;
  spots.delete(screen);
  if (spot.page === screen.dataset.page) stayAt(screen, instead(screen, spot) ?? null);
};

/** Keeps the frame on the page while buttons come and go. */
export const keepPlace = (screen: HTMLElement) => {
  const watching = new MutationObserver(() => {
    settle(screen);
  });
  watching.observe(screen, { childList: true, subtree: true });
  return () => {
    watching.disconnect();
  };
};

/** Where the frame is. The window can be behind another one, so `:focus` says too little. */
const placeNow = (screen: HTMLElement) => {
  settle(screen);
  return (
    touchable(screen).find((it) => it === document.activeElement) ??
    screen.querySelector<HTMLElement>(`[${AT}]`) ??
    firstPlace(screen)
  );
};

/** When something else opens the page of this tab, nobody stays on the tab of the page before. */
export const openTab = (tab: HTMLElement) => {
  const tabs = [...(tab.parentElement?.children ?? [])].filter((other) => other !== tab);
  tabs.forEach((other) => {
    other.removeAttribute(AT);
  });
  if (tabs.some((other) => other === document.activeElement)) tab.focus();
};

/** What belongs together on a page, and has a name for who can't see it. */
const NAMED = ':is(nav, header, section, footer, [role=group])[aria-label]';

/** A long list can have blocks. The first thing in each of them has its name. */
const blockOf = (list: HTMLElement, element: HTMLElement) =>
  [...list.querySelectorAll<HTMLElement>('[data-block]')].findLast(
    (first) =>
      first === element ||
      (first.compareDocumentPosition(element) & Node.DOCUMENT_POSITION_FOLLOWING) !== 0,
  );

/** The largest part of the screen around it. A list is one of its own, and so is what stands alone. */
const groupOf = (screen: HTMLElement, element: HTMLElement) => {
  const list = listOf(element);
  if (list) return blockOf(list, element) ?? list;
  const around = [...screen.querySelectorAll<HTMLElement>(NAMED)];
  return around.find((part) => part.contains(element)) ?? element;
};

const nameOfGroup = (group: HTMLElement) =>
  group.dataset.block ?? group.closest('[aria-label]')?.getAttribute('aria-label') ?? undefined;

/** Where somebody comes into a group: what is open or chosen in it, or else its first place. */
const wayIn = (screen: HTMLElement, group: HTMLElement, elements: readonly HTMLElement[]) => {
  const first = firstPlace(screen);
  if (first && group.contains(first)) return first;
  if (group.matches('[data-scrolls]')) return inSight(group, elements)[0] ?? elements[0];
  return (
    elements.find(
      (element) => group.matches('[data-block]') && element.matches('[aria-pressed=true]'),
    ) ?? elements[0]
  );
};

const nextGroup = (screen: HTMLElement, current: HTMLElement, by: number) => {
  const all = touchable(screen);
  const groups = [...new Set(all.map((element) => groupOf(screen, element)))];
  const group = groups[groups.indexOf(groupOf(screen, current)) + by];
  return (
    group &&
    wayIn(
      screen,
      group,
      all.filter((element) => groupOf(screen, element) === group),
    )
  );
};

/**
 * Goes to the next group on the page, or to the one before, or with OK back to the bar at the top.
 * Says the name of the group.
 */
export const jump = (screen: HTMLElement, arrow: 'up' | 'down' | 'ok') => {
  const current = placeNow(screen);
  if (!current) return undefined;
  const next =
    arrow === 'ok' ? firstPlace(screen) : nextGroup(screen, current, arrow === 'up' ? -1 : 1);
  if (!next) return undefined;
  next.focus();
  stayAt(screen, next);
  return nameOfGroup(groupOf(screen, next));
};

/** Moves over everything in `screen` that can be touched, or presses it. */
export const steer = (screen: HTMLElement, arrow: Arrow) => {
  const current = placeNow(screen);
  if (!current) return;
  if (arrow === 'ok') {
    current.focus();
    // It can be somewhere else by now than when somebody came to it.
    stayAt(screen, current);
    current.click();
    return;
  }
  const by = { left: -1, right: 1, up: 0, down: 0 }[arrow];
  if (by !== 0 && (adjust(current, by) || read(screen, current, by))) return;
  const next = findNext(touchable(screen), current, arrow);
  if (!next) return;
  next.focus();
  stayAt(screen, next);
};
