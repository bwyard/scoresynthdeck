import { fireEvent, render, screen, waitFor, within } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import App from './App.svelte';
import { nameOf } from './help';
import { createSession } from './session.svelte';
import { STILL } from './movement';
import { PLAIN } from './shape';
import { button, createStore, open, status } from './test/app';
import { createFakeDeck } from './test/fake-deck';

it('shows nothing until it knows whether it is the deck or a computer', async () => {
  const deck = createFakeDeck({ device: true });
  const { container } = render(App, { session: createSession(deck, createStore()) });
  expect(container.children).toHaveLength(0);
  expect(await screen.findByRole('region', { name: 'Screen' })).toBeVisible();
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

describe('the sliders', () => {
  it('turn a knob', async () => {
    const { deck } = await open();
    const volume = screen.getByRole('slider', { name: 'This sound' });
    await fireEvent.input(volume, { target: { value: 55 } });
    expect(deck.play).toHaveBeenCalledWith({ kind: 'volume', part: 0, value: 0.55 });
  });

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
    await type('This sound, exact', '33');
    expect(deck.play.mock.calls).toEqual([[{ kind: 'volume', part: 0, value: 0.33 }]]);
    await user.keyboard('1');
    expect(button('Sounds')).toHaveTextContent('for pad 1');
  });

  it('stay as they were when nothing useful is typed', async () => {
    const { deck, user } = await open();
    const box = screen.getByRole('spinbutton', { name: 'This sound, exact' });
    await user.clear(box);
    await user.keyboard('{Enter}');
    expect(box).toHaveValue(50);
    await user.type(box, '7{Escape}');
    expect(box).toHaveValue(50);
    expect(deck.play).not.toHaveBeenCalled();
  });

  it('leave the keys of the piano working', async () => {
    const { deck, user } = await open();
    screen.getByRole('slider', { name: 'This sound' }).focus();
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
    await user.click(button('Step 1 of pad 1'));
    await user.click(button('Step 5 of pad 1'));
    await user.click(button('Main'));
    expect(button('Pad 1, Kick A1')).toHaveTextContent('2 steps');
  });
});

it.each([true, false])(
  'has the same pages on the deck and the computer, and a beat that fits it: deck %s',
  async (device) => {
    const { user } = await open({ device });
    const shown = within(screen.getByRole('region', { name: 'Screen' }));
    const pages = within(shown.getByRole('navigation')).getAllByRole('button').map(nameOf);
    expect(pages).toEqual(['Main', 'Beat', 'Sounds', 'Songs', 'Build', 'Settings', 'Help']);
    await user.click(shown.getByRole('button', { name: 'Beat' }));
    expect(shown.queryAllByRole('region', { name: /^Beat of pad/ })).toHaveLength(device ? 0 : 16);
  },
);

it('says why there is no sound', async () => {
  await open({ problem: 'no speakers or headphones found' });
  expect(status()).toHaveTextContent('No sound: no speakers or headphones found');
});

it('lights a pad for a moment when the loop plays it', async () => {
  vi.useFakeTimers({ shouldAdvanceTime: true });
  const { deck } = await open();
  deck.tell('loop', [1, 33]);
  await waitFor(() => {
    expect(button('Pad 1, Kick A1')).toHaveClass('lit');
  });
  await vi.advanceTimersByTimeAsync(200);
  expect(button('Pad 1, Kick A1')).not.toHaveClass('lit');
  vi.useRealTimers();
});
