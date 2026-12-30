import { waitFor } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { button, open, status, onScreen, buttonOnScreen } from './test/app';
import type { FakeDeck } from './test/fake-deck';

const find = (name: string | RegExp) => onScreen().findByRole('button', { name });

/** Comes to the page that records for this pad. */
const openPage = async (pad = 3) => {
  const { deck, user } = await open();
  const pick = async (other: number) => {
    await user.pointer([
      { keys: '[MouseLeft>]', target: button(new RegExp(`^Pad ${String(other)}\\b`)) },
      { keys: '[/MouseLeft]' },
    ]);
  };
  await user.click(button('Sounds'));
  await user.click(buttonOnScreen('My samples'));
  await pick(pad);
  await user.click(buttonOnScreen('Record a sample'));
  return { deck, user, pick };
};
const hears = (deck: FakeDeck, loudness: number, seconds = 1) => {
  deck.tell('sampling', { seconds, loudness, over: null });
};

describe('recording for a pad', () => {
  it('opens the microphone only when it is asked to, and the pad has the sound at once', async () => {
    const { deck, user } = await openPage();
    expect(deck.recordSample).not.toHaveBeenCalled();
    await user.click(buttonOnScreen('Start recording for pad 3'));
    expect(deck.recordSample).toHaveBeenCalledWith(3);
    hears(deck, 0);
    expect(await onScreen().findByText('It listens. Make your sound')).toBeVisible();
    hears(deck, 0.4, 2.5);
    expect(await onScreen().findByText('It hears you')).toBeVisible();
    expect(onScreen().getByText('2.50 s')).toBeVisible();
    await user.click(buttonOnScreen('End recording'));
    await waitFor(() => {
      expect(status()).toHaveTextContent('Recording 1 is on pad 3 now. Hit it');
    });
    expect(buttonOnScreen('How Recording 1 looks')).toHaveTextContent('StartEnd');
    // Only what is between Start and End counts.
    expect(onScreen().getByText('1.00 s')).toBeVisible();
    await user.click(buttonOnScreen('Hear it'));
    expect(deck.play).toHaveBeenCalledWith(expect.objectContaining({ kind: 'noteOn', part: 3 }));
    await user.click(buttonOnScreen('All sounds'));
    expect(buttonOnScreen('Recording 1')).toHaveAttribute('aria-pressed', 'true');
  });

  it.each(['Help', 'Licences'])('ends when %s comes over the whole window', async (name) => {
    const { deck, user } = await openPage();
    await user.click(buttonOnScreen('Start recording for pad 3'));
    expect(deck.finishSample).not.toHaveBeenCalled();
    await user.click(button(name));
    expect(deck.finishSample).toHaveBeenCalledTimes(1);
    await user.keyboard('{Escape}');
    expect(await find('Record again')).toBeVisible();
  });

  it('gives it a name, and opens the page where everything can be changed', async () => {
    const { deck, user } = await openPage();
    await user.click(buttonOnScreen('Start recording for pad 3'));
    await user.click(buttonOnScreen('End recording'));
    await user.click(await find('Give it a name'));
    await user.click(buttonOnScreen('Clear'));
    await user.click(buttonOnScreen('A'));
    await user.click(buttonOnScreen('Take this name'));
    expect(deck.nameSample).toHaveBeenCalledWith(expect.any(Number), 'A');
    expect(await find('How A looks')).toBeVisible();
    await user.click(buttonOnScreen('Change it'));
    expect(buttonOnScreen('Plays once')).toHaveAttribute('aria-pressed', 'true');
  });

  it('goes from pad to pad, and the one that was chosen first gets it', async () => {
    const { deck, user, pick } = await openPage(3);
    await user.click(buttonOnScreen('Start recording for pad 3'));
    await pick(5);
    await user.click(buttonOnScreen('End recording'));
    await waitFor(() => {
      expect(status()).toHaveTextContent('is on pad 3 now');
    });
    await user.click(buttonOnScreen('Start recording for pad 5'));
    expect(deck.recordSample).toHaveBeenLastCalledWith(5);
    await user.click(buttonOnScreen('End recording'));
    expect(await find('Record again')).toBeVisible();
    await pick(3);
    expect(buttonOnScreen('Start recording for pad 3')).toBeVisible();
  });

  it('says when it is too loud', async () => {
    const { deck, user } = await openPage();
    await user.click(buttonOnScreen('Start recording for pad 3'));
    hears(deck, 1);
    hears(deck, 0.2);
    expect(await onScreen().findByText('Too loud. Go further away')).toBeVisible();
  });

  it('ends and keeps it when somebody goes to another page', async () => {
    const { deck, user } = await openPage();
    await user.click(buttonOnScreen('Start recording for pad 3'));
    await user.click(button('Main'));
    expect(deck.finishSample).toHaveBeenCalledOnce();
    await waitFor(() => {
      expect(status()).toHaveTextContent('Recording 1 is on pad 3 now');
    });
  });

  it('closes a microphone that opens after somebody left', async () => {
    const { deck, user } = await openPage();
    let opened: (() => void) | undefined;
    deck.recordSample.mockImplementationOnce(
      () =>
        new Promise((done) => {
          opened = () => {
            done(null);
          };
        }),
    );
    await user.click(buttonOnScreen('Start recording for pad 3'));
    await user.click(button('Main'));
    expect(deck.finishSample).not.toHaveBeenCalled();
    opened?.();
    await waitFor(() => {
      expect(deck.finishSample).toHaveBeenCalledOnce();
    });
  });

  it.each([
    ['lost', 'The microphone is gone. Recording 1 is on pad 3'],
    ['full', 'It can be no longer than this. Recording 1 is on pad 3'],
  ] as const)('keeps what there is when it ends by itself: %s', async (over, wanted) => {
    const { deck, user } = await openPage();
    await user.click(buttonOnScreen('Start recording for pad 3'));
    deck.tell('sampling', { seconds: 4, loudness: 0.1, over });
    await waitFor(() => {
      expect(status()).toHaveTextContent(wanted);
    });
    expect(deck.finishSample).toHaveBeenCalledOnce();
  });

  it('says why there is no microphone, and that nothing was heard', async () => {
    const { deck, user } = await openPage();
    deck.recordSample.mockRejectedValueOnce('no microphone found');
    await user.click(buttonOnScreen('Start recording for pad 3'));
    await waitFor(() => {
      expect(status()).toHaveTextContent('No microphone: no microphone found');
    });
    deck.finishSample.mockResolvedValueOnce(null);
    await user.click(buttonOnScreen('Start recording for pad 3'));
    await user.click(buttonOnScreen('End recording'));
    await waitFor(() => {
      expect(status()).toHaveTextContent('It heard nothing');
    });
    expect(buttonOnScreen('Start recording for pad 3')).toBeVisible();
  });

  it('still has it when it can not be written, and tries again', async () => {
    const { deck, user } = await openPage();
    await user.click(buttonOnScreen('Start recording for pad 3'));
    deck.finishSample.mockRejectedValueOnce('the disk is full');
    await user.click(buttonOnScreen('End recording'));
    await waitFor(() => {
      expect(status()).toHaveTextContent('Not kept yet: the disk is full');
    });
    await user.click(buttonOnScreen('Try to keep it again'));
    await waitFor(() => {
      expect(status()).toHaveTextContent('Recording 1 is on pad 3 now');
    });
  });

  it('says when the song has no room, and that it is in the list', async () => {
    const { deck, user } = await openPage();
    await user.click(buttonOnScreen('Start recording for pad 3'));
    const { parts, song } = await deck.everything();
    const dressed = { parts, song };
    deck.finishSample.mockResolvedValueOnce({
      part: 3,
      name: 'Recording 1',
      dressed,
      problem: 'this song has no room for it',
    });
    await user.click(buttonOnScreen('End recording'));
    await waitFor(() => {
      expect(status()).toHaveTextContent('Recording 1 is in My samples, but this song has no room');
    });
  });
});
