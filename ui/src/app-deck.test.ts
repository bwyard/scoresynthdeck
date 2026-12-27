import { screen, within } from '@testing-library/svelte';
import type userEvent from '@testing-library/user-event';
import { describe, expect, it } from 'vitest';
import { createSession } from './session.svelte';
import { button, createStore, open, status } from './test/app';
import { createFakeDeck } from './test/fake-deck';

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
    expect(deck.run).toHaveBeenCalledWith(false, false);
    deck.tell('control', { kind: 'press', button: 'sounds' });
    expect(await screen.findByRole('button', { name: 'Find a sound' })).toBeVisible();
    deck.tell('control', { kind: 'press', button: 'something new' });
  });
});

describe('the picture of the real deck', () => {
  it('can be steered with the arrows, and so can the window after going back', async () => {
    const { deck, user } = await open();
    const steer = () => {
      deck.tell('control', { kind: 'press', button: 'ok' });
    };
    await user.click(button('See the real deck'));
    steer();
    expect(button('Main')).toHaveFocus();
    await user.click(button('Back'));
    expect(button('Note 48')).toBeVisible();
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
    expect(deck.run).toHaveBeenCalledWith(false, false);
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
});

describe('choosing what a button does', () => {
  const chooseFor = async (user: ReturnType<typeof userEvent.setup>, job: string) => {
    await user.click(button('Settings'));
    await user.click(button('Buttons'));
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
  expect(await screen.findByText('What do you want to change?')).toBeVisible();
});
