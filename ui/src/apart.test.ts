import { screen, waitFor } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { exportedText } from './apart.svelte';
import { button, status } from './test/app';
import { openKnobs } from './test/open-knobs';
import type { LayerApart } from './types/LayerApart';
import type { ExportedApart } from './types/ExportedApart';

const openApart = async () => {
  const opened = await openKnobs(true);
  opened.deck.addLayer();
  await opened.user.click(button('Songs'));
  await opened.user.click(button('Export its layers apart'));
  return opened;
};
/** Files that are only ready when the test says so. */
const later = <Value>() => {
  let resolve: (value: Value) => void = () => undefined;
  let reject: (problem: Error) => void = () => undefined;
  const promise = new Promise<Value>((one, other) => {
    [resolve, reject] = [one, other];
  });
  return {
    promise,
    resolve: (value: Value) => {
      resolve(value);
    },
    reject: (problem: Error) => {
      reject(problem);
    },
  };
};

it('says what was made, and what is not in it', () => {
  const exported = { folder: 'song-1 layers', files: 1, leftOut: [] };
  expect(exportedText(exported)).toBe('1 file in Music, Synth Deck, in the folder song-1 layers.');
  expect(exportedText({ ...exported, files: 3, leftOut: ['2 Voice, Organ', 'Beat'] })).toBe(
    '3 files in Music, Synth Deck, in the folder song-1 layers. Not heard, so left out: 2 Voice, Organ; Beat.',
  );
});

describe('the page Layers apart', () => {
  it('shows which layers get a file, also after one is turned off', async () => {
    const { session } = await openApart();
    expect(await screen.findByRole('button', { name: 'Make 2 files' })).toBeVisible();
    await session.tape.edit({ kind: 'mute', layer: 0, muted: true });
    expect(await screen.findByRole('button', { name: 'Make 1 file' })).toBeVisible();
    expect(screen.getByText('Off, so no file')).toBeVisible();
    await session.tape.edit({ kind: 'mute', layer: null, muted: true });
    await waitFor(() => {
      expect(button('Make 0 files')).toBeDisabled();
    });
  });

  it('says which file it makes, and what is ready', async () => {
    const { deck, user } = await openApart();
    const files = later<ExportedApart>();
    deck.exportApart.mockReturnValueOnce(files.promise);
    await user.click(await screen.findByRole('button', { name: 'Make 2 files' }));
    deck.tell('apart', [2, 2]);
    expect(await screen.findByText('Making file 2 of 2')).toBeVisible();
    files.resolve({ folder: 'song-1 layers', files: 2, leftOut: ['3 Voice'] });
    expect(await screen.findByText(/left out: 3 Voice/)).toBeVisible();
    expect(status()).toHaveTextContent('2 files ready');
    expect(deck.exportApart).toHaveBeenCalledExactlyOnceWith(true);
  });

  it('can be stopped, and says so when it did not work', async () => {
    const { deck, user } = await openApart();
    const files = later<ExportedApart>();
    deck.exportApart.mockReturnValueOnce(files.promise);
    await user.click(await screen.findByRole('button', { name: 'Make 2 files' }));
    await user.click(button('Stop'));
    expect(deck.stopApart).toHaveBeenCalledOnce();
    expect(status()).toHaveTextContent('It stops after this file');
    files.reject(new Error('stopped'));
    await waitFor(() => {
      expect(status()).toHaveTextContent('No files: Error: stopped');
    });
    expect(button('Make 2 files')).toBeEnabled();
    // News that comes too late does not begin it again.
    deck.tell('apart', [2, 2]);
    expect(button('Make 2 files')).toBeEnabled();
  });

  it('is for the whole song or for the open part, when there are more', async () => {
    const { deck, user } = await openApart();
    expect(screen.queryByRole('button', { name: 'Whole song' })).toBeNull();
    await user.click(button('Build'));
    await user.click(button('Copy'));
    await user.click(button('Songs'));
    await user.click(button('Export its layers apart'));
    expect(button('Whole song')).toHaveAttribute('aria-pressed', 'true');
    await user.click(button('New part'));
    expect(deck.layersApart).toHaveBeenLastCalledWith(false);
    await user.click(await screen.findByRole('button', { name: 'Make 2 files' }));
    expect(deck.exportApart).toHaveBeenLastCalledWith(false);
  });

  it('shows the newest answer, also when an older one comes later', async () => {
    const { deck, session } = await openApart();
    const old = later<readonly LayerApart[]>();
    deck.layersApart.mockReturnValueOnce(old.promise);
    const first = session.apart.setWhole(false);
    await session.apart.setWhole(true);
    old.resolve([]);
    await first;
    expect(session.apart.count).toBe(2);
  });
});
