import { screen, waitFor, within } from '@testing-library/svelte';
import { describe, expect, it, vi } from 'vitest';
import { button, open, status } from './test/app';

describe('recording', () => {
  it('counts in, adds a layer that can be muted, and says how to undo it', async () => {
    const { deck, user } = await open();
    await user.click(button(/^Record/));
    expect(deck.run).toHaveBeenCalledWith(true, false);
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
    expect(status()).toHaveTextContent('Nothing was played or turned, so nothing was added');
  });

  it('can wait while something is tried, and goes on', async () => {
    const { deck, user } = await open();
    expect(screen.queryByRole('button', { name: 'Pause' })).toBeNull();
    await user.click(button(/^Record/));
    await user.click(button('Pause'));
    expect(deck.pause).toHaveBeenLastCalledWith(true);
    expect(screen.getByText(/PAUSED/)).toBeVisible();
    expect(status()).toHaveTextContent('Try anything. Nothing is recorded');
    await user.click(button('Go on'));
    expect(deck.pause).toHaveBeenLastCalledWith(false);
    expect(screen.getByText(/● REC/)).toBeVisible();
    await user.click(button('Pause'));
    await user.click(button(/^Finish/));
    expect(screen.queryByRole('button', { name: 'Go on' })).toBeNull();
    await user.click(button(/^Record/));
    expect(button('Pause')).toBeVisible();
  });

  it('says that undo can take away more while it records', async () => {
    const { deck, user } = await open();
    await user.click(button(/^Record/));
    deck.tell('control', { kind: 'press', button: 'undo' });
    expect(await screen.findByText('Undone. Again takes the one before')).toBeVisible();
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
    expect(deck.run).toHaveBeenCalledWith(true, false);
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
  it('that lack a sound are saved all the same, and the screen says which one', async () => {
    const { deck, user } = await open();
    const missing = 'Kick is still missing in this file';
    deck.save.mockResolvedValue({ name: 'song-1766000000', missing });
    await user.click(button('Save'));
    expect(status()).toHaveTextContent(`Saved. ${missing}`);
  });

  it('say at once that they are being saved, because a large one takes a while', async () => {
    const { deck, user } = await open();
    deck.save.mockReturnValue(new Promise(() => undefined));
    await user.click(button('Save'));
    expect(status()).toHaveTextContent('Saving');
  });

  it('are saved, listed and opened again', async () => {
    const { deck, user } = await open();
    await user.click(button('Save'));
    expect(status()).toHaveTextContent('Saved. It is in Songs');
    expect(deck.exportSound).not.toHaveBeenCalled();
    await user.click(button('Songs'));
    const list = screen.getByRole('heading', { name: 'Songs' }).closest<HTMLElement>('.songs');
    await user.click(within(list ?? document.body).getByRole('button'));
    expect(deck.open).toHaveBeenCalledWith('song-1766000000');
    expect(status()).toHaveTextContent('Opened the song of');
  });

  it.each(['Save', 'Export'])('are in the list at once after %s', async (name) => {
    const { deck, user } = await open();
    deck.songs.mockResolvedValueOnce([]);
    await user.click(button('Songs'));
    expect(screen.getByText(/^No other songs yet/)).toBeVisible();
    await user.click(button(name));
    await waitFor(() => {
      expect(screen.queryByText(/^No other songs yet/)).toBeNull();
    });
  });

  it('become a sound file with Export, which says where it is', async () => {
    const { deck, user } = await open();
    await user.click(button('Export'));
    expect(deck.save).not.toHaveBeenCalled();
    expect(status()).toHaveTextContent('Exported to Music: song-1766000000.wav');
    await user.click(button('Songs'));
    await user.click(button('Save this song'));
    expect(deck.save).toHaveBeenCalledOnce();
    expect(status()).toHaveTextContent('Saved. It is in Songs');
    await user.click(button('Export a sound file'));
    expect(deck.exportSound).toHaveBeenCalledTimes(2);
    expect(status()).toHaveTextContent('Exported to Music: song-1766000000.wav');
  });

  it('say at once that the sound file is being made', async () => {
    const { deck, user } = await open();
    deck.exportSound.mockReturnValueOnce(new Promise(() => undefined));
    await user.click(button('Export'));
    expect(status()).toHaveTextContent('Making the sound file');
  });

  it('say why they could not be saved, exported or opened', async () => {
    const { deck, user } = await open();
    deck.exportSound.mockRejectedValue('the disk is full');
    deck.save.mockRejectedValue('there is nothing in the song yet');
    deck.open.mockRejectedValue('the file is damaged');
    await user.click(button('Save'));
    expect(status()).toHaveTextContent('Not saved: there is nothing in the song yet');
    await user.click(button('Export'));
    expect(status()).toHaveTextContent('No sound file: the disk is full');
    await user.click(button('Songs'));
    const list = screen.getByRole('heading', { name: 'Songs' }).closest<HTMLElement>('.songs');
    await user.click(within(list ?? document.body).getByRole('button'));
    expect(status()).toHaveTextContent('Not opened: the file is damaged');
    expect(screen.getByRole('heading', { name: 'Songs' })).toBeVisible();
  });

  it('make room for a new one, and say where the old one is', async () => {
    const { deck, user } = await open();
    await user.click(button('New'));
    expect(status()).toHaveTextContent('A new song');
    expect(status()).not.toHaveTextContent('Songs');
    deck.addLayer();
    await user.click(button('New'));
    expect(status()).toHaveTextContent('A new song. The other one is in Songs');
    expect(document.querySelector('.screen [title="Turn this layer off"]')).toBeNull();
    expect(button('Undo')).toBeDisabled();
  });

  it('stay when a new one can not begin', async () => {
    const { deck, user } = await open();
    deck.addLayer();
    deck.begin.mockRejectedValue('the disk is full');
    await user.click(button('New'));
    expect(status()).toHaveTextContent('No new song: the disk is full');
    expect(await screen.findByTitle('Turn this layer off')).toBeVisible();
  });
});
