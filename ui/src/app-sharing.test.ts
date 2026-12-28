import { screen, waitFor, within } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { button, open } from './test/app';

const WAITING = 'Waiting for the clock of another device';
const LOST = 'The clock is lost. The song goes on at the same speed';

const openPage = async () => {
  const all = await open();
  await all.user.click(button('Settings'));
  await all.user.click(button('MIDI knobs and pedals'));
  await screen.findByRole('group', { name: 'Shared beat' });
  return all;
};
const status = async (text: string) => {
  const group = within(screen.getByRole('group', { name: 'Shared beat' }));
  expect(await group.findByText(text)).toBeVisible();
};

describe('the beat that MIDI devices share', () => {
  it('is off until somebody wants it', async () => {
    const { deck } = await openPage();
    expect(button('Off')).toHaveAttribute('aria-pressed', 'true');
    await status('The deck keeps time by itself');
    expect(screen.queryByLabelText('Device that follows')).toBeNull();
    expect(deck.shareBeat).not.toHaveBeenCalled();
    expect(deck.useOutput).not.toHaveBeenCalled();
  });

  it('goes to the device that was picked', async () => {
    const { deck, user } = await openPage();
    deck.changeBeat({ outputs: ['Drums', 'Synth'] });
    await user.click(button('This deck leads'));
    expect(deck.shareBeat).toHaveBeenLastCalledWith('leads');
    await status('Pick the device that follows');
    await user.selectOptions(screen.getByLabelText('Device that follows'), 'Synth');
    expect(deck.useOutput).toHaveBeenLastCalledWith('Synth');
    await status('Leads Synth');
    deck.changeBeat({ outputs: ['Drums'] });
    await status('Synth is not plugged in');
    expect(screen.getByLabelText('Device that follows')).toHaveDisplayValue('Synth');
    await user.selectOptions(screen.getByLabelText('Device that follows'), 'No device');
    expect(deck.useOutput).toHaveBeenLastCalledWith(null);
  });

  it('comes from another device, and the screen says when it is lost', async () => {
    const { deck, user } = await openPage();
    await user.click(button('This deck follows'));
    await status(WAITING);
    deck.changeBeat({ state: 'follows', source: 'Drums', tempo: 124 });
    await status('Follows Drums at speed 124');
    await user.click(button('Settings'));
    expect(await screen.findByText('Follows Drums at speed 124')).toBeVisible();
    await user.click(button('Main'));
    deck.changeBeat({ state: 'lost' });
    expect(await screen.findByText(LOST)).toBeVisible();
    deck.changeBeat({ state: 'follows' });
    expect(await screen.findByText('The clock is back')).toBeVisible();
  });
});

describe('another device', () => {
  it('plays and stops the song', async () => {
    const { deck, user } = await open();
    deck.tell('led', 'part');
    await waitFor(() => {
      expect(button(/^Stop /)).toBeVisible();
    });
    deck.tell('led', 'stop');
    await waitFor(() => {
      expect(button(/^Play /)).toBeVisible();
    });
    // The deck has done that already, so asking again could only be late.
    expect(deck.run).not.toHaveBeenCalled();
    expect(deck.stop).not.toHaveBeenCalled();
    await user.click(button(/^Play /));
    expect(deck.run).toHaveBeenCalledTimes(1);
  });

  it('ends a recording when it stops', async () => {
    const { deck, user } = await open();
    await user.click(button(/^Record /));
    await waitFor(() => {
      expect(deck.record).toHaveBeenLastCalledWith(true);
    });
    deck.tell('led', 'stop');
    await waitFor(() => {
      expect(deck.record).toHaveBeenLastCalledWith(false);
    });
  });

  it('plays what Play is for', async () => {
    const { deck, user } = await open();
    expect(deck.playsWhole).toHaveBeenLastCalledWith(false);
    await user.click(button('Build'));
    await user.click(button('Copy this part and go on'));
    await user.click(await screen.findByRole('button', { name: 'Whole song' }));
    await waitFor(() => {
      expect(deck.playsWhole).toHaveBeenLastCalledWith(true);
    });
  });
});
