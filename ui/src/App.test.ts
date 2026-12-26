import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';
import App from './App.svelte';
import type { Store } from './buttons.svelte';
import { buttonsIn, DECK_GUIDES, findButton, GUIDES, nameOf } from './help';
import { createSession } from './session.svelte';
import { STILL } from './movement';
import { PLAIN } from './shape';
import { createFakeDeck } from './test/fake-deck';
import type { Everything } from './types/Everything';

/** Keeps settings, like the window does. */
const createStore = (kept: Readonly<Record<string, string>> = {}): Store => {
  let all = kept;
  return {
    getItem: (key) => all[key] ?? null,
    setItem: (key, value) => {
      all = { ...all, [key]: value };
    },
  };
};

const open = async (start: Partial<Everything> = {}, store = createStore()) => {
  const deck = createFakeDeck(start);
  render(App, { session: createSession(deck, store) });
  await screen.findByRole('button', { name: /^(Step 1|Beat)$/ });
  await waitFor(() => {
    expect(deck.keyboards).toHaveBeenCalled();
  });
  return { deck, user: userEvent.setup() };
};
/** The screen has some of the same names as the buttons beside it. Those beside it go first. */
const button = (name: string | RegExp) => {
  const all = screen.getAllByRole('button', { name });
  const beside = all.filter((it) => !it.closest('.device'));
  const [found, ...more] = beside.length ? beside : all;
  if (!found || more.length) throw new Error(`${String(all.length)} buttons: ${String(name)}`);
  return found;
};
const slideTo = (name: string, value: number) =>
  fireEvent.input(screen.getByRole('slider', { name }), { target: { value } });
const status = () => screen.getByRole('status');

it('shows nothing until it knows whether it is the deck or a computer', async () => {
  const deck = createFakeDeck({ device: true });
  const { container } = render(App, { session: createSession(deck, createStore()) });
  expect(container.children).toHaveLength(0);
  expect(await screen.findByRole('region', { name: 'Screen' })).toBeVisible();
});

describe('making a beat', () => {
  it.each([
    { device: true, text: /it. Knob 1 picks another/ },
    { device: false, text: /it. Knob 1 or the list Pad picks another/ },
  ])('says how to pick another pad, with device $device', async ({ device, text }) => {
    const { user } = await open({ device });
    await user.click(button('Beat'));
    expect(screen.getByText(text)).toBeVisible();
  });

  it('puts the chosen pad on the steps that are tapped, and takes it off again', async () => {
    const { deck, user } = await open();
    await user.keyboard('1');
    await user.click(button('Beat'));
    await user.click(button('Step 5'));
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'step', part: 1, step: 4, note: 33 });
    expect(button('Step 5')).toHaveAttribute('aria-pressed', 'true');
    await user.click(button('Step 5'));
    expect(button('Step 5')).toHaveAttribute('aria-pressed', 'false');
  });

  it('makes every pad a step, without a sound, until the page is left', async () => {
    const { deck, user } = await open();
    await user.keyboard('3');
    await user.click(button('Beat'));
    expect(deck.padsMakeBeat).toHaveBeenLastCalledWith(true);
    deck.play.mockClear();
    await user.click(button(/^Pad 5,/));
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'step', part: 3, step: 4, note: 35 });
    expect(button(/^Pad 5,/)).toHaveAttribute('aria-pressed', 'true');
    deck.tell('control', { kind: 'pad', pad: 16 });
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'step', part: 3, step: 15, note: 35 });
    expect(deck.play).not.toHaveBeenCalled();
    await user.keyboard('{Escape}');
    expect(deck.padsMakeBeat).toHaveBeenLastCalledWith(false);
    await user.click(button(/^Pad 5,/));
    expect(deck.play).toHaveBeenCalledWith(expect.objectContaining({ kind: 'noteOn', part: 5 }));
  });

  it('begins with a pad, and picks another with the first knob', async () => {
    const { deck, user } = await open();
    await user.click(button('Beat'));
    const pads = screen.getByRole('combobox', { name: 'Pad' });
    expect(pads).toHaveDisplayValue('1 Kick');
    expect(within(pads).queryByRole('option', { name: 'Piano' })).not.toBeInTheDocument();
    deck.tell('control', { kind: 'turn', knob: 0, by: 2 });
    await waitFor(() => {
      expect(pads).toHaveDisplayValue('3 Kick');
    });
    expect(deck.play).toHaveBeenCalledWith(expect.objectContaining({ kind: 'noteOn', part: 3 }));
    await user.keyboard('a');
    expect(pads).toHaveDisplayValue('3 Kick');
  });

  it('can still take away steps of the piano from an older song', async () => {
    const { deck, user } = await open();
    const { song } = await deck.everything();
    const steps = song.steps.with(0, song.steps[0]?.with(0, 52) ?? []);
    deck.tell('song', { ...song, steps });
    await user.click(button('Beat'));
    await user.selectOptions(screen.getByRole('combobox', { name: 'Pad' }), 'Piano');
    expect(button('Step 1')).toHaveTextContent('E3');
    await user.click(button('Step 1'));
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'step', part: 0, step: 0, note: null });
  });
});

describe('playing', () => {
  it('lights the piano key while it is held', async () => {
    const { user } = await open();
    await user.keyboard('{a>}');
    expect(button('Note 48')).toHaveClass('lit');
    await user.keyboard('{/a}');
    expect(button('Note 48')).not.toHaveClass('lit');
  });

  it('moves the keys by an octave', async () => {
    const { deck, user } = await open();
    await user.click(button('Octave up'));
    await user.keyboard('a');
    expect(deck.play).toHaveBeenCalledWith(expect.objectContaining({ kind: 'noteOn', note: 60 }));
  });

  it('slides from key to key only while the finger is down', async () => {
    const { deck, user } = await open();
    await user.pointer({ target: button('Note 50') });
    expect(deck.play).not.toHaveBeenCalled();
    await user.pointer([
      { keys: '[MouseLeft>]', target: button('Note 50') },
      { target: button('Note 52') },
      { keys: '[/MouseLeft]' },
    ]);
    const events = deck.play.mock.calls.map(([event]) => event);
    expect(events).toMatchObject([
      { kind: 'noteOn', note: 50 },
      { kind: 'noteOff', note: 50 },
      { kind: 'noteOn', note: 52 },
      { kind: 'noteOff', note: 52 },
    ]);
  });
});

describe('choosing a sound', () => {
  it('shows the list, plays the choice and closes again', async () => {
    const { deck, user } = await open();
    await user.click(button('Sounds'));
    await user.click(button('Organ'));
    expect(deck.play).toHaveBeenCalledWith({ kind: 'sound', part: 0, sound: 1 });
    expect(deck.play).toHaveBeenCalledWith(expect.objectContaining({ kind: 'noteOn', note: 60 }));
    await user.click(button('Sounds'));
    expect(screen.queryByRole('button', { name: 'Find a sound' })).not.toBeInTheDocument();
  });

  /** The deck has real pads and buttons. They cannot go away or get another name. */
  it.each(['Sounds', 'Songs'])('keeps every pad and button when %s is open', async (name) => {
    const { user } = await open();
    const list = () => screen.getByRole('main');
    // What is on the screen may change with its page. The real pads and buttons may not.
    const buttons = () =>
      within(list())
        .getAllByRole('button')
        .filter((it) => !it.closest('.device'))
        .map(nameOf);
    const before = buttons();
    expect(before.filter((it) => it.startsWith('Pad '))).toHaveLength(16);
    await user.click(button(name));
    const after = buttons();
    expect(before.filter((it) => !after.includes(it))).toEqual([]);
  });

  it('has ready-made sounds in groups, and calls the piano what it plays', async () => {
    const { deck, user } = await open();
    await user.click(button('Sounds'));
    await user.click(button('Keys'));
    await user.click(button('Church organ'));
    const knobs = [0.9, 0.5, 0.5, 0.5];
    expect(deck.play).toHaveBeenCalledWith({
      kind: 'ready',
      part: 0,
      sound: 1,
      knobs,
      shape: PLAIN,
    });
    const all = await deck.everything();
    deck.tell(
      'parts',
      all.parts.with(0, { sound: 1, knobs, note: 60, volume: 0.5, shape: PLAIN, movement: STILL }),
    );
    await waitFor(() => {
      expect(button('Church organ')).toHaveAttribute('aria-pressed', 'true');
    });
    await user.click(button('Sounds'));
    expect(screen.getByText('Church organ')).toBeVisible();
    deck.play.mockClear();
    await user.click(button('Next sound'));
    expect(deck.play).toHaveBeenCalledWith(
      expect.objectContaining({ kind: 'ready', part: 0, sound: 3 }),
    );
  });

  const where = () => screen.getByRole('heading', { level: 2 }).textContent.trim();

  it('says which pad it is for, and where the sound comes from', async () => {
    const { user } = await open();
    await user.click(button('Pad 3, Kick'));
    await user.click(button('Sounds'));
    await user.click(button('Drums'));
    await user.click(button('Big kick'));
    expect(where()).toBe('Pad 3 › Drums › Big kick');
    await user.click(button('Pad 5, Kick'));
    expect(where()).toMatch(/^Pad 5 › /);
  });

  it('remembers where a sound came from when a knob is turned', async () => {
    const { deck, user } = await open();
    await user.click(button('Sounds'));
    await user.click(button('Keys'));
    await user.click(button('Grand piano'));
    const all = await deck.everything();
    const part = {
      sound: 1,
      knobs: [0.3, 0.9, 0.5, 0.5],
      note: 60,
      volume: 0.5,
      shape: PLAIN,
      movement: STILL,
    };
    deck.tell('parts', all.parts.with(0, part));
    await waitFor(() => {
      expect(where()).toBe('Piano › Keys › Grand piano, changed');
    });
    deck.play.mockClear();
    await user.click(button('Next sound'));
    expect(deck.play).toHaveBeenCalledWith(
      expect.objectContaining({ kind: 'ready', sound: 1, knobs: [0.9, 0.5, 0.5, 0.5] }),
    );
  });

  it('keeps the name when a knob is turned that does nothing', async () => {
    const { deck } = await open();
    const all = await deck.everything();
    const part = {
      sound: 1,
      knobs: [0.3, 0.5, 0.5, 0.9],
      note: 60,
      volume: 0.5,
      shape: PLAIN,
      movement: STILL,
    };
    deck.tell('parts', all.parts.with(0, part));
    expect(await screen.findByText('Grand piano')).toBeVisible();
  });

  it('goes through the synths after one of those was picked, also when pressed quickly', async () => {
    const { deck, user } = await open();
    await user.click(button('Sounds'));
    await user.click(button('Make your own'));
    await user.click(button('Classic synth'));
    deck.play.mockClear();
    await user.click(button('Next sound'));
    await user.click(button('Next sound'));
    const picked = deck.play.mock.calls
      .map(([event]) => event)
      .filter(({ kind }) => kind === 'sound');
    expect(picked.map((event) => 'sound' in event && event.sound)).toEqual([1, 2]);
    expect(where()).toBe('Piano › Make your own › Rain');
  });

  it('opens the next group when Next goes there', async () => {
    const { user } = await open();
    await user.click(button('Sounds'));
    await user.click(button('Keys'));
    await user.click(button('Church organ'));
    await user.click(button('Next sound'));
    expect(button('Big kick')).toHaveAttribute('aria-pressed', 'true');
    expect(where()).toBe('Piano › Drums › Big kick');
  });

  it('shows what comes before and after', async () => {
    const { user } = await open();
    await user.click(button('Sounds'));
    await user.click(button('Keys'));
    await user.click(button('Church organ'));
    await user.click(button('Sounds'));
    expect(screen.getByText('◀ Grand piano')).toBeVisible();
    expect(screen.getByText('Big kick ▶')).toBeVisible();
  });

  it('begins in the group of the pad that was hit', async () => {
    const { user } = await open();
    await user.click(button('Pad 1, Kick'));
    await user.click(button('Sounds'));
    expect(button('Big kick')).toBeVisible();
    await user.click(button('Make your own'));
    expect(button('Rain')).toBeVisible();
  });

  it('plays nothing extra while recording', async () => {
    const { deck, user } = await open();
    await user.click(button(/^Record/));
    await user.click(button('Next sound'));
    expect(deck.play.mock.calls).toEqual([[{ kind: 'sound', part: 0, sound: 1 }]]);
  });

  it('turns a knob with its slider', async () => {
    const { deck } = await open();
    await slideTo('Volume', 55);
    expect(deck.play).toHaveBeenCalledWith({ kind: 'volume', part: 0, value: 0.55 });
  });
});

describe('the sliders', () => {
  it('pick from a list by name, and then which word is said', async () => {
    const { deck, user } = await open();
    const says = screen.getByRole('combobox', { name: 'Says' });
    expect(says).toHaveDisplayValue('Vowels');
    await user.selectOptions(says, 'Numbers');
    expect(deck.play).toHaveBeenLastCalledWith({ kind: 'knob', part: 0, knob: 0, value: 0.8 });
    deck.tell('parts', [
      {
        sound: 0,
        knobs: [0.8, 0.5, 0.5, 0.5],
        note: 60,
        volume: 0.5,
        shape: PLAIN,
        movement: STILL,
      },
    ]);
    await waitFor(() => {
      expect(says).toHaveDisplayValue('Numbers');
    });
    expect(screen.getByRole('combobox', { name: 'Word' })).toHaveDisplayValue('one');
  });

  it('take an exact number, and keep to their range', async () => {
    const { deck, user } = await open();
    const type = async (name: string, text: string) => {
      await user.clear(screen.getByRole('spinbutton', { name }));
      await user.type(screen.getByRole('spinbutton', { name }), `${text}{Enter}`);
    };
    await type('Speed, exact', '137');
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'tempo', tempo: 137 });
    await type('Speed, exact', '999');
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'tempo', tempo: 180 });
    await type('Volume, exact', '33');
    expect(deck.play.mock.calls).toEqual([[{ kind: 'volume', part: 0, value: 0.33 }]]);
    await user.keyboard('1');
    expect(button('Sounds')).toHaveTextContent('for pad 1');
  });

  it('stay as they were when nothing useful is typed', async () => {
    const { deck, user } = await open();
    const box = screen.getByRole('spinbutton', { name: 'Volume, exact' });
    await user.clear(box);
    await user.keyboard('{Enter}');
    expect(box).toHaveValue(50);
    await user.type(box, '7{Escape}');
    expect(box).toHaveValue(50);
    expect(deck.play).not.toHaveBeenCalled();
  });

  it('leave the keys of the piano working', async () => {
    const { deck, user } = await open();
    screen.getByRole('slider', { name: 'Volume' }).focus();
    await user.keyboard('a');
    expect(deck.play).toHaveBeenCalledWith(expect.objectContaining({ kind: 'noteOn', note: 48 }));
  });
});

describe('the notes that play', () => {
  const notes = () => screen.getByLabelText('Notes that play');

  it('are named while they are held, with the chord they make', async () => {
    const { user } = await open();
    await user.keyboard('{a>}{d>}{g>}');
    const played = [...notes().children].map((shown) => shown.textContent);
    expect(played).toEqual(['C major', 'C3', 'E3', 'G3']);
    await user.keyboard('{/a}{/d}{/g}');
    expect(notes().children).toHaveLength(0);
  });

  it('are named when the loop plays them', async () => {
    const { deck } = await open();
    deck.tell('loop', [0, 57]);
    expect(await within(notes()).findByTitle('From the loop')).toHaveTextContent('A3');
  });
});

describe('recording', () => {
  it('counts in, adds a layer that can be muted, and says how to undo it', async () => {
    const { deck, user } = await open();
    await user.click(button(/^Record/));
    expect(deck.run).toHaveBeenCalledWith(true);
    deck.tell('step', -16);
    expect(await screen.findByText(/● REC Get ready 1/)).toBeVisible();
    deck.addLayer();
    await user.click(button(/^Finish/));
    expect(status()).toHaveTextContent('Undo takes the last layer away');
    await user.click(button('1 Organ'));
    expect(button('1 Organ')).toHaveAttribute('aria-pressed', 'false');
  });

  it('says so when nothing was played, also when there is a layer already', async () => {
    const { deck, user } = await open();
    deck.addLayer();
    await user.click(button(/^Record/));
    await user.click(button(/^Finish/));
    expect(status()).toHaveTextContent('No notes, so nothing was added');
  });

  it('ends when the song is stopped', async () => {
    const { deck, user } = await open();
    await user.click(button(/^Record/));
    await user.click(button(/^Stop/));
    expect(deck.record).toHaveBeenLastCalledWith(false);
    expect(deck.stop).toHaveBeenCalled();
    expect(screen.getByText('Stopped')).toBeVisible();
  });
});

describe('the microphone', () => {
  it('counts in, shows that it is open, and says how to undo what it added', async () => {
    const { deck, user } = await open();
    await user.click(button(/^Microphone/));
    expect(deck.microphone).toHaveBeenLastCalledWith(true);
    expect(deck.run).toHaveBeenCalledWith(true);
    expect(await screen.findByText(/● MIC/)).toBeVisible();
    deck.tell('microphone', true);
    expect(await screen.findByText('Undo takes the last layer away')).toBeVisible();
    expect(button(/^Microphone/)).toBeVisible();
  });

  it('can be ended early, and says so when nothing was heard', async () => {
    const { deck, user } = await open();
    await user.click(button(/^Microphone/));
    await user.keyboard('m');
    expect(deck.microphone).toHaveBeenLastCalledWith(false);
    deck.tell('microphone', false);
    expect(await screen.findByText('The microphone heard nothing')).toBeVisible();
  });

  it('closes when the song is stopped', async () => {
    const { deck, user } = await open();
    await user.click(button(/^Microphone/));
    await user.click(button(/^Stop/));
    expect(deck.microphone).toHaveBeenLastCalledWith(false);
    expect(deck.stop).toHaveBeenCalled();
  });

  it('stays off when it is stopped while it opens', async () => {
    const { deck, user } = await open();
    let finishOpening: (done: null) => void = () => undefined;
    deck.microphone.mockReturnValueOnce(
      new Promise((resolve) => {
        finishOpening = resolve;
      }),
    );
    await user.keyboard('m');
    expect(status()).toHaveTextContent('Opening the microphone');
    await user.keyboard('m');
    expect(status()).toHaveTextContent('The microphone stays off');
    finishOpening(null);
    await vi.waitFor(() => {
      expect(deck.microphone).toHaveBeenLastCalledWith(false);
    });
    expect(deck.run).not.toHaveBeenCalled();
    deck.tell('microphone', false);
    await user.keyboard('m');
    expect(await screen.findByText(/● MIC/)).toBeVisible();
  });

  it('does not record keys at the same time', async () => {
    const { deck, user } = await open();
    await user.click(button(/^Microphone/));
    await user.keyboard('r');
    expect(deck.record).not.toHaveBeenCalled();
    expect(status()).toHaveTextContent('The microphone is recording. Finish that first');
  });

  it('says why it can not be opened, and does not begin to play', async () => {
    const { deck, user } = await open();
    deck.microphone.mockRejectedValue('no microphone found');
    await user.click(button(/^Microphone/));
    expect(status()).toHaveTextContent('No microphone: no microphone found');
    expect(deck.run).not.toHaveBeenCalled();
  });
});

describe('songs', () => {
  it('are saved, listed and opened again', async () => {
    const { deck, user } = await open();
    await user.click(button('Save'));
    expect(status()).toHaveTextContent('song-1766000000.wav');
    await user.click(button('Songs'));
    const list = screen.getByRole('heading', { name: 'Songs' }).closest<HTMLElement>('.songs');
    await user.click(within(list ?? document.body).getByRole('button'));
    expect(deck.open).toHaveBeenCalledWith('song-1766000000');
    expect(status()).toHaveTextContent('Opened the song of');
  });

  it('say why they could not be saved or opened', async () => {
    const { deck, user } = await open();
    deck.save.mockRejectedValue('there is nothing in the song yet');
    deck.open.mockRejectedValue('the file is damaged');
    await user.click(button('Save'));
    expect(status()).toHaveTextContent('Not saved: there is nothing in the song yet');
    await user.click(button('Songs'));
    const list = screen.getByRole('heading', { name: 'Songs' }).closest<HTMLElement>('.songs');
    await user.click(within(list ?? document.body).getByRole('button'));
    expect(status()).toHaveTextContent('Not opened: the file is damaged');
    expect(screen.getByRole('heading', { name: 'Songs' })).toBeVisible();
  });

  it('can be emptied, and undone', async () => {
    const { user } = await open();
    expect(button('Undo')).toBeDisabled();
    await user.click(button('New'));
    expect(status()).toHaveTextContent('Undo brings the song back');
    await user.click(button('Undo'));
    expect(status()).toHaveTextContent('Undone');
  });
});

describe('what the computer can say on a button', () => {
  it('says which part a sound is for, and what a button does now', async () => {
    const { user } = await open();
    expect(button('Sounds')).toHaveTextContent('for piano');
    await user.keyboard('3');
    expect(button('Sounds')).toHaveTextContent('for pad 3');
    expect(button('Click')).toHaveTextContent('on');
    await user.click(button('Click'));
    expect(button('Click')).toHaveTextContent('off');
  });

  it('says on a pad how much of the beat it plays', async () => {
    const { user } = await open();
    await user.keyboard('1');
    await user.click(button('Beat'));
    await user.click(button('Step 1'));
    await user.click(button('Step 5'));
    await user.click(button('Main'));
    expect(button('Pad 1, Kick')).toHaveTextContent('2 steps');
  });
});

it.each([true, false])(
  'has one screen, the same on the deck and the computer: deck %s',
  async (device) => {
    const { user } = await open({ device });
    const shown = within(screen.getByRole('region', { name: 'Screen' }));
    const pages = within(shown.getByRole('navigation')).getAllByRole('button').map(nameOf);
    expect(pages).toEqual(['Main', 'Beat', 'Sounds', 'Songs', 'Settings', 'Help']);
    await user.click(shown.getByRole('button', { name: 'Beat' }));
    expect(shown.getByText('Each pad is one step')).toBeVisible();
  },
);

describe('the deck itself', () => {
  it('records from the microphone with a button on its screen', async () => {
    const { deck, user } = await open({ device: true });
    await user.click(button('Microphone'));
    expect(deck.microphone).toHaveBeenLastCalledWith(true);
    expect(button('Microphone')).toHaveAttribute('aria-pressed', 'true');
  });

  it('leaves out what it has as real keys, pads and knobs', async () => {
    await open({ device: true });
    expect(screen.queryByRole('button', { name: 'Note 48' })).not.toBeInTheDocument();
    expect(screen.queryByText(/MIDI keyboard/)).not.toBeInTheDocument();
  });

  it('follows its own knobs and buttons', async () => {
    const { deck } = await open({ device: true });
    deck.tell('control', { kind: 'turn', knob: 4, by: 1 });
    expect(deck.play).toHaveBeenCalledWith({ kind: 'volume', part: 0, value: 0.53 });
    deck.tell('control', { kind: 'press', button: 'play' });
    expect(deck.run).toHaveBeenCalledWith(false);
    deck.tell('control', { kind: 'press', button: 'sounds' });
    expect(await screen.findByRole('button', { name: 'Find a sound' })).toBeVisible();
    deck.tell('control', { kind: 'press', button: 'something new' });
  });
});

it('says why there is no sound', async () => {
  await open({ problem: 'no speakers or headphones found' });
  expect(status()).toHaveTextContent('No sound: no speakers or headphones found');
});

it('lights a pad for a moment when the loop plays it', async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  const { deck } = await open();
  deck.tell('loop', [1, 33]);
  await waitFor(() => {
    expect(button('Pad 1, Kick')).toHaveClass('lit');
  });
  await vi.advanceTimersByTimeAsync(200);
  expect(button('Pad 1, Kick')).not.toHaveClass('lit');
  vi.useRealTimers();
});

describe('the picture of the real deck', () => {
  it('can be steered with the arrows, and so can the window after it', async () => {
    const { deck, user } = await open();
    const steer = () => {
      deck.tell('control', { kind: 'press', button: 'ok' });
    };
    await user.click(button('See the real deck'));
    steer();
    expect(button('Main')).toHaveFocus();
    await user.click(button('Back'));
    steer();
    expect(button('Main')).toHaveFocus();
  });

  const openRealDeck = async () => {
    const opened = await open();
    await opened.user.click(button('See the real deck'));
    return opened;
  };

  it('plays its keys and pads, and lights them', async () => {
    const { deck, user } = await openRealDeck();
    await user.pointer({ keys: '[MouseLeft>]', target: button('Pad 1') });
    expect(deck.play).toHaveBeenLastCalledWith(
      expect.objectContaining({ kind: 'noteOn', part: 1, note: 33 }),
    );
    expect(button('Pad 1')).toHaveClass('lit');
    await user.pointer({ keys: '[/MouseLeft]' });
    expect(button('Pad 1')).not.toHaveClass('lit');
    await user.click(button('Octave +'));
    await user.click(button('Key 25'));
    expect(deck.play).toHaveBeenCalledWith(expect.objectContaining({ kind: 'noteOn', note: 84 }));
  });

  it('does with every button what the real one does', async () => {
    const { deck, user } = await openRealDeck();
    const pressNamed = (name: string) => user.click(button(name));
    await pressNamed('Play');
    expect(deck.run).toHaveBeenCalledWith(false);
    await pressNamed('Record');
    expect(deck.record).toHaveBeenCalledWith(true);
    await pressNamed('Click');
    expect(deck.click).toHaveBeenCalledWith(false);
    expect(status()).toHaveTextContent('The click is off');
    await pressNamed('Undo');
    expect(deck.undo).toHaveBeenCalled();
    await user.click(screen.getAllByRole('button', { name: 'Sounds' }).at(-1) ?? document.body);
    expect(screen.getByRole('button', { name: 'Find a sound' })).toBeVisible();
  });

  it('shows no second set of knobs, and says what the real ones do', async () => {
    await openRealDeck();
    expect(screen.getAllByRole('slider', { name: 'Volume' })).toHaveLength(1);
    expect(screen.getByText(/^Says/)).toHaveTextContent('Says Vowels');
  });

  it('has a view for the beat', async () => {
    const { deck, user } = await openRealDeck();
    await user.click(button('Pad 1'));
    await user.click(button('Beat'));
    await user.click(button('Step 5'));
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'step', part: 1, step: 4, note: 33 });
  });

  it('goes back', async () => {
    const { user } = await openRealDeck();
    await user.click(button('Back'));
    expect(button('Note 48')).toBeVisible();
  });
});

describe('choosing what a button does', () => {
  const chooseFor = async (user: ReturnType<typeof userEvent.setup>, job: string) => {
    await user.click(button('Settings'));
    await user.click(button('Button 3 Click'));
    await user.click(
      within(screen.getByLabelText('What it does')).getByRole('button', { name: job }),
    );
  };

  it('changes the real button, and is remembered', async () => {
    const store = createStore();
    const { deck, user } = await open({ device: true }, store);
    await chooseFor(user, 'Faster');
    deck.tell('control', { kind: 'press', button: 'click' });
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'tempo', tempo: 105 });
    expect(deck.click).not.toHaveBeenCalled();

    const later = createSession(createFakeDeck(), store);
    expect(later.buttons.jobOf('click')).toBe('faster');
  });

  it('can be put back', async () => {
    const { deck, user } = await open({ device: true });
    await chooseFor(user, 'Undo');
    await user.click(button('Put all back'));
    deck.tell('control', { kind: 'press', button: 'click' });
    expect(deck.click).toHaveBeenCalledWith(false);
  });

  it.each(['{', '7', 'null', '{"click":"explode","nothing":"play"}'])(
    'begins with the usual buttons when what was kept is damaged: %s',
    (kept) => {
      const session = createSession(createFakeDeck(), createStore({ buttons: kept }));
      expect(session.buttons.jobOf('click')).toBe('click');
      expect(session.buttons.jobOf('nothing')).toBeUndefined();
    },
  );
});

it('is steered with the arrows and OK, without touching the screen', async () => {
  const { deck } = await open({ device: true });
  const press = (name: string) => {
    deck.tell('control', { kind: 'press', button: name });
  };
  press('ok');
  expect(button('Main')).toHaveFocus();
  button('Settings').focus();
  press('ok');
  expect(await screen.findByText('Pick a button, then what it does')).toBeVisible();
});

describe('licences', () => {
  it('points at the slider and not at the number beside it', async () => {
    await open();
    expect(findButton(document, 'Speed')).toHaveAttribute('type', 'range');
  });

  it('shows who made the sounds, and goes back', async () => {
    const { user } = await open();
    await user.click(button('Licences'));
    expect(await screen.findByText(/mi-plaits-dsp, a Rust version of Plaits/)).toBeVisible();
    expect(screen.getByText(/2012-2024 John Nesky and contributing authors/)).toBeVisible();
    await user.click(button('Back'));
    expect(button('Licences')).toBeVisible();
  });
});

describe('help', () => {
  const named = (guides: typeof GUIDES) => guides.flatMap(({ steps }) => steps.flatMap(buttonsIn));
  const missing = (names: readonly string[]) => names.filter((name) => !findButton(document, name));

  it('only names buttons that are there', async () => {
    const { user } = await open();
    const notOnMain = missing(named(GUIDES));
    await user.click(button('Theremin'));
    await user.click(button('Draw'));
    expect(missing(notOnMain)).toEqual([]);
    await user.click(button('See the real deck'));
    const notOnDraw = missing(named(DECK_GUIDES));
    await user.click(button('Main'));
    expect(missing(notOnDraw)).toEqual([]);
  });

  it('shows a guide step by step, and points at the buttons while they can be used', async () => {
    const { deck, user } = await open();
    await user.click(button('Help'));
    await user.click(button('Make a beat'));
    await user.click(button('Show me on the deck'));
    expect(button('Pad 1, Kick')).toHaveAttribute('data-pointed');
    expect(button('Beat')).toHaveAttribute('data-pointed');
    await user.click(button('Beat'));
    await user.click(button('Next'));
    expect(button('Beat')).not.toHaveAttribute('data-pointed');
    await user.click(button(/^Pad 1,/));
    expect(deck.edit).toHaveBeenCalled();
    await user.click(button('Close'));
    expect(button(/^Pad 1,/)).not.toHaveAttribute('data-pointed');
    expect(button('Help')).toBeVisible();
  });

  it('ends after the last step', async () => {
    const { user } = await open();
    await user.click(button('Help'));
    await user.click(button('Undo and start again'));
    await user.click(button('Show me on the deck'));
    await user.click(button('Next'));
    await user.click(button('Back'));
    await user.click(button('Next'));
    await user.click(button('Next'));
    await user.click(button('Done'));
    expect(button('Help')).toBeVisible();
  });

  it('tells about every sound and every computer key', async () => {
    const { user } = await open();
    await user.keyboard('[F1]');
    await user.click(button('The 24 synths'));
    expect(screen.getByText(/About Rain/)).toBeVisible();
    await user.click(button('Keys on your keyboard'));
    expect(screen.getByText('F1')).toBeVisible();
    await user.keyboard('{Escape}');
    expect(button('Beat')).toBeVisible();
  });

  it('is on the deck too', async () => {
    const { user } = await open({ device: true });
    await user.click(button('Help'));
    await user.click(button('Change the buttons'));
    expect(screen.getByText(/There are more jobs than buttons/)).toBeVisible();
  });
});
