import { screen, waitFor } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { ALL_ON_SCREEN, button, openSteps } from './test/app';
import { openKnobs } from './test/open-knobs';

const LENGTH = { name: 'How long a step is' };
const steps = () =>
  screen
    .getAllByRole('button', { name: /^Step \d+/ })
    .map((one) => one.getAttribute('aria-label')?.replace('Step ', ''));
const openBeat = async (isDevice = true) => {
  const opened = await openKnobs(isDevice, {}, ALL_ON_SCREEN);
  await openSteps(opened.user);
  if (isDevice) {
    await opened.user.click(button('More'));
    await opened.user.click(button('Show them on the steps'));
    opened.deck.tell('live', { kind: 'noteOn', part: 3, note: 35, velocity: 1 });
    await waitFor(() => {
      expect(opened.session.selected).toBe(3);
    });
  }
  return opened;
};
const times = async (act: () => Promise<unknown>, count: number): Promise<void> => {
  if (count === 0) return;
  await act();
  await times(act, count - 1);
};

describe('how long the steps of the beat are', () => {
  it('is a 16th at first, and then the page is as it always was', async () => {
    await openBeat();
    expect(screen.getByRole('group', LENGTH)).toHaveTextContent('16th');
    expect(steps()).toEqual(Array.from({ length: 16 }, (_, at) => String(at + 1)));
    expect(screen.queryByRole('group', { name: 'Which beats' })).toBeNull();
  });

  it('can be a triplet, and a touch puts the note right there', async () => {
    const { deck, user, session } = await openBeat();
    await user.click(button('Longer steps'));
    expect(screen.getByRole('group', LENGTH)).toHaveTextContent('Eighth Triplet');
    expect(steps()).toHaveLength(12);
    await user.click(button('Step 2'));
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'hit', part: 3, at: 320, note: 35 });
    expect(button('Step 2')).toHaveAttribute('aria-pressed', 'true');
    // Every third one is on a beat, and that is one of the 16 steps.
    await user.click(button('Step 4'));
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'step', part: 3, step: 4, note: 35 });
    await user.click(button('Step 2'));
    expect(session.tape.song.between).toEqual([]);
  });

  it('goes on more pages when there are many, and stays at the same beat', async () => {
    const { user, deck } = await openBeat();
    await times(() => user.click(button('Shorter steps')), 2);
    expect(screen.getByRole('group', LENGTH)).toHaveTextContent('32nd');
    expect(screen.getByRole('group', { name: 'Which beats' })).toHaveTextContent('Beats 1 and 2');
    expect(button('Beats before')).toBeDisabled();
    await user.click(button('Next beats'));
    expect(button('Next beats')).toBeDisabled();
    expect(steps().at(0)).toBe('17');
    await user.click(button('Step 18'));
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'hit', part: 3, at: 2040, note: 35 });
    await user.click(button('Shorter steps'));
    expect(screen.getByRole('group', { name: 'Which beats' })).toHaveTextContent('Beat 3');
    expect(steps().at(0)).toBe('25');
    await times(() => user.click(button('Longer steps')), 9);
    expect(screen.getByRole('group', LENGTH)).toHaveTextContent('Quarter');
    // The 32nd from before is still there.
    expect(steps()).toEqual(['1', '2', '3, 1 note after it', '4']);
  });

  it('says which notes are on another page, as those are heard too', async () => {
    const { user } = await openBeat();
    await user.click(button('Step 1'));
    await user.click(button('Step 2'));
    await user.click(button('Step 9'));
    await user.click(button('Shorter steps'));
    expect(screen.getByRole('group', LENGTH)).toHaveTextContent('16th Triplet');
    const between = '1 note between the steps. See 16th';
    expect(screen.getByText(`1 more in Beats 3 and 4. ${between}`)).toBeVisible();
    await user.click(button('Next beats'));
    expect(screen.getByText(`1 more in Beats 1 and 2. ${between}`)).toBeVisible();
    await user.click(button('Longer steps'));
    expect(screen.queryByText(/more in|between the steps/)).toBeNull();
  });

  it('changes no note, and says which notes are between the steps', async () => {
    const { user, session, deck } = await openBeat();
    await user.click(button('Step 1'));
    await user.click(button('Longer steps'));
    await user.click(button('Step 2'));
    await user.click(button('Step 3'));
    const before = session.tape.song;
    await user.click(button('Shorter steps'));
    expect(session.tape.song).toBe(before);
    expect(screen.getByText('2 notes between the steps. See Eighth Triplet')).toBeVisible();
    expect(button('Step 2, 1 note after it')).toHaveTextContent('+1');
    expect(button('Step 2, 1 note after it')).toHaveAttribute('aria-pressed', 'false');
    // A touch is for the step itself. What comes after it stays.
    await user.click(button('Step 2, 1 note after it'));
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'step', part: 3, step: 1, note: 35 });
    await user.click(button('Step 2, 1 note after it'));
    expect(session.tape.song.between).toEqual(before.between);
    // Another sound has none.
    deck.tell('live', { kind: 'noteOn', part: 2, note: 34, velocity: 1 });
    await waitFor(() => {
      expect(screen.queryByText(/between the steps/)).toBeNull();
    });
    expect(button('Step 2').querySelectorAll('i')).toHaveLength(1);
  });

  it('is the same for all sounds at once on the computer', async () => {
    const { user, deck } = await openBeat(false);
    await user.click(button('Longer steps'));
    await user.click(button('Step 2 of pad 3'));
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'hit', part: 3, at: 320, note: 35 });
    await user.click(button('Shorter steps'));
    expect(button('Step 2 of pad 3, 1 note after it')).toHaveTextContent('+1');
    expect(button('Step 2 of pad 4')).toHaveTextContent('');
    expect(screen.getByText('1 note between the steps. See Eighth Triplet')).toBeVisible();
  });
});

describe('the page Notes of a beat', () => {
  const openNotes = async () => {
    const opened = await openBeat();
    opened.session.listing.show({ kind: 'beat', part: 3 });
    await opened.session.show('steps');
    return opened;
  };
  const lines = ({ session }: Awaited<ReturnType<typeof openNotes>>) =>
    session.listing.rows.flatMap(({ step, played }) =>
      played ? [[step, played.at, played.late]] : [],
    );

  it('shows what is between the steps, moves it, and puts it right on one', async () => {
    const opened = await openNotes();
    const { session } = opened;
    const { listing } = session;
    await session.tape.edit({ kind: 'hit', part: 3, at: 160, note: 35 });
    expect(lines(opened)).toEqual([[0, 160, 'very late']]);
    listing.goTo(0);
    await listing.straighten();
    expect(session.tape.song.steps[3]?.[1]).toBe(35);
    listing.gridBy(-1);
    expect(listing.rows).toHaveLength(12);
    listing.goTo(1);
    await listing.add();
    expect(session.tape.song.between).toEqual([{ part: 3, at: 320, note: 35 }]);
    await listing.move(1);
    expect(session.tape.song.between).toEqual([{ part: 3, at: 640, note: 35 }]);
    await listing.nudge('note', 2);
    expect(session.tape.song.between).toEqual([{ part: 3, at: 640, note: 37 }]);
    await listing.toggle();
    expect(session.tape.song.between).toEqual([]);
  });

  it('has its own steps, and the layers keep theirs', async () => {
    const { session } = await openNotes();
    session.listing.gridBy(-1);
    await session.tape.edit({ kind: 'newLayer' });
    session.listing.show({ kind: 'layer', layer: 0 });
    expect(session.listing.rows).toHaveLength(32);
  });

  it('never moves a note onto another one', async () => {
    const opened = await openNotes();
    const { session } = opened;
    session.listing.gridBy(-1);
    await session.tape.edit({ kind: 'hit', part: 3, at: 320, note: 35 });
    await session.tape.edit({ kind: 'hit', part: 3, at: 640, note: 36 });
    session.listing.goTo(1);
    const before = session.tape.song;
    await session.listing.move(1);
    expect(session.tape.song).toBe(before);
    expect(session.news.said.text).toBe('Step 3 has a note already');
  });
});
