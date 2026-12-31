import { describe, expect, it } from 'vitest';
import { NO_HELP } from './easy';
import { openKnobs } from './test/open-knobs';
import { onScreen } from './test/app';

const NAMES = ['Quarter', 'Eighth', '16th', '32nd'];
const LENGTHS = ['quarter', 'eighth', 'sixteenth', 'thirtySecond'];

const open = async (device = true) => {
  const opened = await openKnobs(device);
  const page = onScreen();
  const button = (name: string) => page.getByRole('button', { name });
  const press = (name: string) => opened.user.click(button(name));
  return { ...opened, page, button, press };
};
const openPage = async (device = true) => {
  const opened = await open(device);
  await opened.press('Menu');
  await opened.press('Settings');
  await opened.press('Easier playing');
  return opened;
};

describe('hold to repeat', () => {
  it('is off, and every length goes to the deck at once', async () => {
    const { deck, button, press } = await openPage();
    expect(button('Off')).toHaveAttribute('aria-pressed', 'true');
    expect(button('Triplet')).toBeDisabled();
    expect(deck.repeat).not.toHaveBeenCalled();
    await NAMES.reduce(async (before, name, at) => {
      await before;
      await press(name);
      expect(deck.repeat).toHaveBeenLastCalledWith({ length: LENGTHS[at], triplet: false });
      expect(button(name)).toHaveAttribute('aria-pressed', 'true');
    }, Promise.resolve());
    await press('Triplet');
    expect(deck.repeat).toHaveBeenLastCalledWith({ length: 'thirtySecond', triplet: true });
    await press('Eighth');
    expect(deck.repeat).toHaveBeenLastCalledWith({ length: 'eighth', triplet: true });
    await press('Off');
    expect(deck.repeat).toHaveBeenLastCalledWith(null);
    expect(button('Eighth')).toHaveAttribute('aria-pressed', 'false');
  });

  it('is shown on Main and in Settings, and Turn all off ends it with the rest', async () => {
    const { deck, page, press, button } = await openPage();
    expect(button('Turn all off')).toBeDisabled();
    await press('16th');
    await press('Triplet');
    expect(page.getByText('Now: hold to repeat 16th Triplet')).toBeVisible();
    await press('All settings');
    expect(page.getByText('hold to repeat 16th Triplet')).toBeVisible();
    await press('Main');
    expect(page.getByText('Hold to repeat: 16th Triplet')).toBeVisible();
    await deck.edit({ kind: 'easy', easy: { ...NO_HELP, chord: 'rich' } }).then((song) => {
      deck.tell('song', song);
    });
    expect(await page.findByText('Keys: rich chords')).toBeVisible();
    expect(page.getByText('Hold to repeat: 16th Triplet')).toBeVisible();
    await press('Menu');
    await press('Settings');
    expect(page.getByText('Keys are easier, hold to repeat is on')).toBeVisible();
    await press('Easier playing');
    expect(page.getByText('Now: rich chords, hold to repeat 16th Triplet')).toBeVisible();
    await press('Turn all off');
    expect(deck.repeat).toHaveBeenLastCalledWith(null);
    await press('Main');
    expect(page.queryByText(/repeat|^Keys:/)).toBeNull();
  });

  it('is a job for any button, which goes on with the last length', async () => {
    const { deck, page, press } = await openPage();
    await press('Eighth');
    await press('Off');
    await press('Main');
    const toggle = () => {
      deck.tell('control', { kind: 'do', command: 'repeat' });
    };
    toggle();
    expect(deck.repeat).toHaveBeenLastCalledWith({ length: 'eighth', triplet: false });
    expect(await page.findByRole('status')).toHaveTextContent('Hold to repeat: Eighth');
    toggle();
    expect(deck.repeat).toHaveBeenLastCalledWith(null);
    await press('Menu');
    await press('Settings');
    await press('Buttons');
    await press('Hold to repeat');
    deck.tell('control', { kind: 'press', button: 'play' });
    expect(deck.repeat).toHaveBeenLastCalledWith({ length: 'eighth', triplet: false });
  });

  it('is told to a speaker that comes back', async () => {
    const { deck, press } = await openPage();
    await press('32nd');
    deck.repeat.mockClear();
    deck.tell('lost', null);
    expect(deck.repeat).toHaveBeenCalledWith({ length: 'thirtySecond', triplet: false });
  });

  it('leaves a sound alone that is only tried', async () => {
    const { deck, session, press } = await openPage();
    session.commands.nextSound();
    expect(deck.playOnce).not.toHaveBeenCalled();
    await press('16th');
    session.commands.nextSound();
    expect(deck.playOnce).toHaveBeenLastCalledWith(expect.objectContaining({ kind: 'noteOn' }));
    session.hitPad('finger', 3);
    expect(deck.play).toHaveBeenLastCalledWith(expect.objectContaining({ part: 3 }));
  });
});
