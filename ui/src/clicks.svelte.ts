import { nameFor, PAGE_NAMES } from './click-names';
import { type Command, COMMANDS } from './commands';
import type { Deck } from './deck';
import { actionOf } from './keyboard';
import type { Side } from './session.svelte';
import type { Arrow } from './steer';
import type { ClickBy } from './types/ClickBy';
import type { ClickFile } from './types/ClickFile';
import type { ClickNote } from './types/ClickNote';

/** So long after a press it is looked at whether anything happened. In milliseconds. */
export const SETTLE = 250;
/** Not every press goes to the disk by itself. */
export const WRITE_EVERY = 2_000;
/** Keys, pads and sliders that are used again within this time are one line. */
const SAME = 2_000;
const TOGETHER = ['Pads', 'Piano keys', 'Steps', 'Letters', 'Knobs'];
const isTogether = (name: string) => TOGETHER.includes(name) || /^(Knob|Crossfader|Vol)/.test(name);
/** The window asks these by itself, so they say nothing about a press. */
const BY_ITSELF = ['keyboards', 'keysPlay', 'knobsTurn', 'playOnly', 'follow'];
const SHOWS = ['pressed', 'current', 'expanded', 'label', 'valuenow', 'valuetext'].map(
  (it) => `aria-${it}`,
);
const ATTRIBUTES = [...SHOWS, 'disabled', 'data-chosen'];

type Pressed = { readonly name: string; readonly by: ClickBy; readonly arrow?: string };
/** What was pressed, and how much had happened until then. */
type Open = Pressed & {
  readonly at: number;
  readonly page: string;
  readonly before: number;
  readonly words: string;
  /** Whether it was let go, so that only what it does is waited for. */
  readonly isOver: boolean;
};

const THINGS = 'button, input, select, [role=slider]';
const labelsAround = (element: Element | null): readonly string[] => {
  const labelled = element?.closest('[aria-label]');
  if (!labelled) return [];
  const label = labelled.getAttribute('aria-label') ?? '';
  return [label, ...labelsAround(labelled.parentElement)];
};
const ownName = (thing: Element) =>
  thing.getAttribute('aria-label') ??
  [...thing.childNodes]
    .filter(({ nodeName }) => !['SMALL', 'KBD'].includes(nodeName))
    .map(({ textContent }) => textContent ?? '')
    .join('');

/** What to call a control in the notes. */
export const noteName = (side: Side, thing: Element) =>
  nameFor(side, {
    name: ownName(thing).replace(/\s+/g, ' ').trim(),
    around: labelsAround(thing.parentElement),
    isOnScreen: thing.closest('.device') !== null,
    isTurned: thing.matches('input, select, [role=slider]'),
  });

/** A list or a box for words opens, and only that is already something. */
const opens = (thing: Element) => thing.matches('select, input:not([type=range])');
/** A button that is off does not say that it was touched. */
const thingAt = ({ clientX, clientY, target }: PointerEvent) =>
  document.elementFromPoint(clientX, clientY) ?? (target instanceof Element ? target : null);

/** What is in the boxes, only to see whether it changes. */
const wordsNow = () => [...document.querySelectorAll('input')].map(({ value }) => value).join('|');

const isSame = (one: ClickNote | undefined, other: ClickNote) =>
  one !== undefined &&
  isTogether(one.name) &&
  one.name === other.name &&
  one.page === other.page &&
  one.by === other.by &&
  other.at - one.at < SAME;
/** Adds a note, or counts it with the last one. */
export const withNote = (all: readonly ClickNote[], note: ClickNote): readonly ClickNote[] => {
  const last = all.at(-1);
  if (!last || !isSame(last, note)) return [...all, note];
  const both = { ...last, did: last.did || note.did, times: last.times + note.times };
  return [...all.slice(0, -1), both];
};

/**
 * Writes down which controls somebody uses, for test sessions. It is off until somebody turns it on, and off again the
 * next time the app opens.
 */
export const createClickNotes = (given: Deck, sideNow: () => Side, isPlaying: () => boolean) => {
  let isOn = $state(false);
  let isAsking = $state(false);
  let isShown = $state(false);
  let file = $state.raw<ClickFile>();
  let problem = $state('');
  /** Everything that happened, as a number that only grows. */
  let happened = 0;
  let isSteering = false;
  let open: readonly Open[] = [];
  let waiting: readonly ClickNote[] = [];
  let writing: ReturnType<typeof setTimeout> | undefined;

  const happens = () => {
    happened += 1;
  };
  /** The deck, while it is counted what the window asks of it. Nothing about the request is kept. */
  const watched = new Proxy(given, {
    get: (deck, name): unknown => {
      if (isOn && !BY_ITSELF.includes(String(name))) happens();
      return Reflect.get(deck, name);
    },
  });

  const look = async () => {
    try {
      file = await given.clickNotes();
    } catch (error) {
      problem = String(error);
    }
  };
  const stopFor = (why: string) => {
    isOn = false;
    waiting = [];
    problem = why;
  };
  const write = async () => {
    clearTimeout(writing);
    writing = undefined;
    const notes = waiting;
    waiting = [];
    if (notes.length === 0) return;
    try {
      if (!(await given.noteClicks(notes))) stopFor('The file is full, so nothing more is written');
      // There is something to throw away now.
      if (sideNow() === 'clicks') await look();
    } catch (error) {
      stopFor(`Not written: ${String(error)}`);
    }
  };

  const begin = (pressed: Pressed): Open => {
    // What the next press does is not from the one before.
    open.filter(({ isOver }) => isOver).forEach(finish);
    const one = {
      ...pressed,
      page: PAGE_NAMES[sideNow()],
      at: Date.now(),
      before: happened,
      words: wordsNow(),
      isOver: false,
    };
    open = [...open, one];
    return one;
  };
  const drop = (one: Open) => {
    open = open.filter((other) => other !== one);
  };
  const finish = (one: Open) => {
    if (!open.includes(one)) return;
    drop(one);
    const { at, page, name, by, arrow = null, before, words } = one;
    const did = happened > before || wordsNow() !== words;
    waiting = withNote(waiting, { at, page, name, by, arrow, did, times: 1 });
    writing ??= setTimeout(() => void write(), WRITE_EVERY);
  };
  const settle = (one: Open, change: Partial<Open> = {}) => {
    const over = { ...one, ...change, isOver: true };
    open = open.map((other) => (other === one ? over : other));
    setTimeout(() => {
      finish(over);
    }, SETTLE);
  };
  const pressed = (by: ClickBy, name: string) => {
    if (isOn) settle(begin({ by, name }));
  };

  const touch = (event: PointerEvent, till: (end: () => void, cancel: () => void) => void) => {
    const spot = thingAt(event);
    const thing = spot?.closest(THINGS);
    if (!spot?.closest('.device, .case, main') || thing?.closest('.arrow')) return;
    const name = thing ? noteName(sideNow(), thing) : 'Nothing to press';
    const one = begin({ by: 'touch', name });
    till(
      () => {
        if (thing && opens(thing)) happens();
        settle(one);
      },
      () => {
        drop(one);
      },
    );
  };
  const touched = (event: PointerEvent) => {
    const signal = new AbortController();
    const when = (kind: 'pointerup' | 'pointercancel', then: () => void) => {
      window.addEventListener(
        kind,
        ({ pointerId }) => {
          if (pointerId !== event.pointerId) return;
          signal.abort();
          then();
        },
        { signal: signal.signal, capture: true },
      );
    };
    touch(event, (end, cancel) => {
      when('pointerup', end);
      when('pointercancel', cancel);
    });
  };
  /** A box for words keeps its keys to itself, so they never come here. */
  const typed = (event: KeyboardEvent) => {
    const action = event.repeat ? undefined : actionOf(event);
    if (!action) return;
    if (action.kind === 'command') pressed('key', COMMANDS[action.command]);
    else pressed('key', action.kind === 'key' ? 'Piano keys' : 'Pads');
  };
  /** A key on a button, or a screen reader. A finger was heard before. */
  const clicked = (event: MouseEvent) => {
    const thing = event.target instanceof Element ? event.target.closest(THINGS) : null;
    if (isSteering || event.detail > 0 || !thing || thing.closest('.arrow')) return;
    pressed('key', noteName(sideNow(), thing));
  };

  /** Hears everything in the window, until the function it gives back is called. */
  const listen = () => {
    const signal = new AbortController();
    const how = { capture: true, signal: signal.signal };
    // While something plays, the time and the place in the song change by themselves.
    const changes = new MutationObserver((all) => {
      if (!isPlaying() || all.some(({ type }) => type !== 'characterData')) happens();
    });
    changes.observe(document.body, {
      childList: true,
      characterData: true,
      subtree: true,
      attributeFilter: ATTRIBUTES,
    });
    window.addEventListener('pointerdown', touched, how);
    window.addEventListener('click', clicked, how);
    window.addEventListener('keydown', typed, { signal: signal.signal });
    ['input', 'change', 'scroll'].forEach((kind) => {
      window.addEventListener(kind, happens, how);
    });
    window.addEventListener('pagehide', () => void write(), how);
    return () => {
      signal.abort();
      changes.disconnect();
      open = [];
      void write();
    };
  };

  /** Where the frame of the arrows is. */
  const framed = () => {
    const thing = document.activeElement;
    return thing?.matches(`.device :is(${THINGS})`) ? thing : document.querySelector('[data-at]');
  };
  const nameFramed = () => {
    const thing = framed();
    return thing ? noteName(sideNow(), thing) : PAGE_NAMES[sideNow()];
  };
  /** Does what an arrow or OK does. OK has the name of what it presses, and an arrow of where it goes. */
  const steering = (arrow: Arrow, isHeld: boolean, move: () => void) => {
    if (!isOn) {
      move();
      return;
    }
    const from = framed();
    const isPress = arrow === 'ok' && !isHeld;
    const one = begin({
      by: 'arrows',
      name: nameFramed(),
      arrow: isHeld ? `hold ${arrow}` : arrow,
    });
    isSteering = true;
    move();
    isSteering = false;
    if (!isPress && framed() !== from) happens();
    settle(one, isPress ? {} : { name: nameFramed() });
  };

  return {
    watched,
    listen,
    steering,
    /** A button or a knob of the deck itself, or of another MIDI device. */
    fromMidi: (what: Command | 'Knobs') => {
      pressed('midi', what === 'Knobs' ? what : COMMANDS[what]);
    },
    look,
    get isOn() {
      return isOn;
    },
    /** Why it stopped by itself. */
    get problem() {
      return problem;
    },
    get isEmpty() {
      return !file?.bytes;
    },
    get isAsking() {
      return isAsking;
    },
    /** Where the file is, once somebody asked. */
    get path() {
      return isShown ? file?.path : undefined;
    },
    toggle: async () => {
      problem = '';
      isOn = !isOn;
      if (!isOn) await write();
      await look();
    },
    showPath: () => {
      isShown = !isShown;
    },
    ask: () => {
      isAsking = !isAsking;
    },
    /** Throws the file away, but only after the question. */
    throwAway: async () => {
      if (!isAsking) return;
      isAsking = false;
      waiting = [];
      try {
        await given.throwClickNotes();
      } catch (error) {
        problem = String(error);
      }
      await look();
    },
  };
};

export type ClickNotes = ReturnType<typeof createClickNotes>;
