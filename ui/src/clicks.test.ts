import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import App from './App.svelte';
import { SETTLE, withNote, WRITE_EVERY } from './clicks.svelte';
import { HOLD_MS } from './holding';
import { createSession } from './session.svelte';
import { createStore, KICK, onScreen } from './test/app';
import { createFakeDeck } from './test/fake-deck';
import type { ClickNote } from './types/ClickNote';

const SIGN = { name: 'Click notes are on' };
const button = (name: string | RegExp) => onScreen().getByRole('button', { name });
/** A finger. It also touches a button that is off, which hears nothing of it. */
const touch = async (thing: Element) => {
  document.elementFromPoint = () => thing;
  const isOff = thing instanceof HTMLButtonElement && thing.disabled;
  await fireEvent.pointerDown(isOff ? (document.querySelector('.device') ?? thing) : thing);
  await fireEvent.pointerUp(isOff ? window : thing);
  if (!isOff) await fireEvent(thing, new MouseEvent('click', { bubbles: true, detail: 1 }));
  await vi.advanceTimersByTimeAsync(SETTLE + 1);
};
const open = async (store = createStore({ page: 'deck' })) => {
  const deck = createFakeDeck({});
  const session = createSession(deck, store);
  render(App, { session });
  await waitFor(() => {
    expect(deck.keyboards).toHaveBeenCalled();
  });
  const written = async () => {
    await vi.advanceTimersByTimeAsync(SETTLE + WRITE_EVERY + 1);
    return deck.noted();
  };
  /** Turns the notes on, and forgets what was written until then. */
  const begin = async () => {
    await touch(button('Menu'));
    await touch(button('Settings'));
    await touch(button('Click notes'));
    await touch(button('Write click notes: off'));
    await touch(button('Main'));
    await written();
    await deck.throwClickNotes();
  };
  return { deck, session, written, begin };
};
/** What a note says, without when it was. */
const short = ({ page, name, by, did, times, arrow }: ClickNote) =>
  [page, name, arrow ?? by, did ? 'did' : 'nothing', times].join(' / ');

beforeEach(() => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  return () => {
    vi.useRealTimers();
    Reflect.deleteProperty(document, 'elementFromPoint');
  };
});

describe('click notes', () => {
  it('are off until somebody turns them on, also the next time', async () => {
    const store = createStore({ page: 'deck' });
    const { deck, written, begin } = await open(store);
    expect(onScreen().queryByRole('note', SIGN)).toBeNull();
    await touch(button('Shape'));
    expect(await written()).toEqual([]);
    expect(deck.noteClicks).not.toHaveBeenCalled();
    await begin();
    expect(onScreen().getByRole('note', SIGN)).toBeVisible();
    cleanup();
    const next = await open(store);
    expect(onScreen().queryByRole('note', SIGN)).toBeNull();
    await touch(button('Shape'));
    expect(await next.written()).toEqual([]);
  });

  it('say what a finger pressed, on which page, and when', async () => {
    const { deck, written, begin } = await open();
    deck.tell('song', await deck.edit(KICK));
    await begin();
    const from = Date.now();
    await touch(button('Shape'));
    await touch(button('Beat grid'));
    await touch(button(/^Step 3/));
    await touch(screen.getByRole('button', { name: /^Undo/ }));
    const notes = await written();
    expect(notes.map(short)).toEqual([
      'Main / Shape / touch / did / 1',
      'Main / Beat grid / touch / did / 1',
      'Beat grid / Steps / touch / did / 1',
      'Beat grid / Undo / touch / did / 1',
    ]);
    expect(notes.every(({ at }) => at >= from && at <= Date.now())).toBe(true);
  });

  it('say when nothing happened', async () => {
    const { written, begin } = await open();
    await begin();
    await touch(button('Menu'));
    await touch(button('Songs'));
    await touch(screen.getByRole('region', { name: 'Screen' }));
    await touch(button('Menu'));
    await touch(button('Settings'));
    await touch(button('Click notes'));
    await touch(button('Show where the file is'));
    const notes = (await written()).map(short);
    expect(notes).toContain('Songs / Nothing to press / touch / nothing / 1');
    expect(notes).toContain('Click notes / Show where the file is / touch / did / 1');
  });

  it('say that a button was off', async () => {
    const { session, written, begin } = await open();
    await begin();
    await session.clicks.look();
    await touch(button('Menu'));
    await touch(button('Settings'));
    await touch(button('Click notes'));
    const off = button('Throw the notes away');
    expect(off).toBeDisabled();
    await touch(off);
    expect((await written()).map(short).at(-1)).toBe(
      'Click notes / Throw the notes away / touch / nothing / 1',
    );
  });

  it('say which arrow it was, where it went, and what OK pressed', async () => {
    const { deck, written, begin } = await open();
    await begin();
    deck.tapButton('down');
    await vi.advanceTimersByTimeAsync(10);
    deck.tapButton('ok');
    await vi.advanceTimersByTimeAsync(SETTLE + 1);
    deck.tell('control', { kind: 'press', button: 'down' });
    await vi.advanceTimersByTimeAsync(HOLD_MS + 1);
    deck.tell('control', { kind: 'release', button: 'down' });
    const notes = await written();
    expect(notes.map(({ by, arrow }) => [by, arrow])).toEqual([
      ['arrows', 'down'],
      ['arrows', 'ok'],
      ['arrows', 'hold down'],
    ]);
    expect(notes[1]?.name).toBe(notes[0]?.name);
    // The pretend window has no places to go to, so only the held arrow comes to something.
    expect(notes.map(({ did }) => did)).toEqual([false, false, true]);
  });

  it('say what a computer key and a MIDI device did', async () => {
    const { deck, written, begin } = await open();
    await begin();
    await fireEvent.keyDown(document.body, { code: 'KeyX' });
    await fireEvent.keyDown(document.body, { code: 'KeyA' });
    await fireEvent.keyDown(document.body, { code: 'KeyS' });
    deck.tell('control', { kind: 'do', command: 'octaveUp' });
    await vi.advanceTimersByTimeAsync(10);
    deck.tell('control', { kind: 'turn', knob: 0, by: 1 });
    deck.tell('control', { kind: 'turn', knob: 1, by: 1 });
    expect((await written()).map(short)).toEqual([
      'Main / Octave + / key / did / 1',
      'Main / Piano keys / key / did / 2',
      'Main / Octave + / midi / did / 1',
      'Main / Knobs / midi / did / 2',
    ]);
  });

  it('never have what somebody types', async () => {
    const { written, begin } = await open();
    await begin();
    await touch(button('Sounds'));
    await touch(button('My sounds'));
    await touch(button('Keep this sound'));
    const letters = within(onScreen().getByLabelText('Letters'));
    await touch(letters.getByRole('button', { name: 'Q' }));
    await touch(letters.getByRole('button', { name: 'W' }));
    const box = onScreen().getByRole('textbox');
    await fireEvent.input(box, { target: { value: 'Robin' } });
    await fireEvent.keyDown(box, { code: 'KeyA' });
    const notes = await written();
    expect(notes.map(short).at(-1)).toBe('Sounds / Letters / touch / did / 2');
    expect(JSON.stringify(notes)).not.toMatch(/Robin|"[QqWw]"/);
  });

  it('stop, and say so, when the file is full or cannot be written', async () => {
    const { deck, session, written, begin } = await open();
    await begin();
    deck.noteClicks.mockResolvedValueOnce(false);
    await touch(button('Shape'));
    await written();
    expect(session.clicks.isOn).toBe(false);
    expect(session.clicks.problem).toBe('The file is full, so nothing more is written');
    await touch(button('Menu'));
    await touch(button('Settings'));
    await touch(button('Click notes'));
    await touch(button('Write click notes: off'));
    deck.noteClicks.mockRejectedValueOnce(new Error('no room'));
    await touch(button('Main'));
    await written();
    expect(session.clicks.isOn).toBe(false);
    expect(session.clicks.problem).toContain('no room');
    expect(onScreen().queryByRole('note', SIGN)).toBeNull();
  });

  it('are only thrown away after a question', async () => {
    const { deck, session, begin, written } = await open();
    await begin();
    await touch(button('Menu'));
    await touch(button('Settings'));
    await written();
    await touch(button('Click notes'));
    deck.throwClickNotes.mockClear();
    await touch(button('Throw the notes away'));
    await touch(button('No'));
    await session.clicks.throwAway();
    expect(deck.throwClickNotes).not.toHaveBeenCalled();
    await touch(button('Throw the notes away'));
    await touch(button('Yes, throw away'));
    expect(deck.throwClickNotes).toHaveBeenCalledOnce();
  });

  it('are kept while the deck is locked, and the page says why', async () => {
    const { deck, session, begin, written } = await open();
    await begin();
    await touch(button('Menu'));
    await touch(button('Settings'));
    await written();
    await touch(button('Click notes'));
    await deck.lock(true);
    await touch(button('Throw the notes away'));
    await touch(button('Yes, throw away'));
    expect(session.clicks.problem).toContain('it is locked');
    expect(session.clicks.isEmpty).toBe(false);
  });

  it('can be thrown away as soon as something is written', async () => {
    const { written, begin } = await open();
    await begin();
    await touch(button('Menu'));
    await touch(button('Settings'));
    await touch(button('Click notes'));
    expect(button('Throw the notes away')).toBeDisabled();
    await written();
    expect(button('Throw the notes away')).toBeEnabled();
  });

  it('show where the file is when somebody asks', async () => {
    await open();
    await touch(button('Menu'));
    await touch(button('Settings'));
    await touch(button('Click notes'));
    expect(onScreen().queryByText('/music/click-notes.jsonl')).toBeNull();
    await touch(button('Show where the file is'));
    expect(onScreen().getByText('/music/click-notes.jsonl')).toBeVisible();
  });
});

describe('a note', () => {
  const note = {
    at: 1_000,
    page: 'Main',
    name: 'Pads',
    by: 'touch',
    arrow: null,
    did: false,
    times: 1,
  } as const;

  it('is counted with the last one while somebody plays', () => {
    const both = withNote([note], { ...note, at: 2_000, did: true });
    expect(both).toEqual([{ ...note, did: true, times: 2 }]);
  });

  it.each([{ at: 9_000 }, { page: 'Beat' }, { by: 'key' as const }, { name: 'Piano keys' }])(
    'is a line of its own with %o',
    (other) => {
      expect(withNote([note], { ...note, ...other })).toHaveLength(2);
    },
  );

  it('is a line of its own for a button', () => {
    const shape = { ...note, name: 'Shape' };
    expect(withNote([shape], shape)).toHaveLength(2);
  });
});
