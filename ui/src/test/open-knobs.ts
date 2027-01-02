import { render, screen, waitFor } from '@testing-library/svelte';
import userEvent from '@testing-library/user-event';
import { tick } from 'svelte';
import App from '../App.svelte';
import type { Unclear } from '../off-screen';
import { createSession } from '../session.svelte';
import type { Everything } from '../types/Everything';
import { createStore } from './app';
import { createFakeDeck } from './fake-deck';

/** The app with a deck without sound, to turn its knobs. */
export const openKnobs = async (
  device: boolean,
  start: Partial<Everything> = {},
  hidden?: readonly Unclear[],
) => {
  const deck = createFakeDeck({ device, ...start });
  const session = createSession(deck, createStore(), hidden);
  const { container, unmount } = render(App, { session });
  await waitFor(() => {
    if (session.device !== device || session.parts.length === 0) throw new Error('Not open yet');
  });
  await tick();
  return {
    deck,
    session,
    container,
    unmount,
    user: userEvent.setup(),
    shape: screen.getByRole('button', { name: 'Shape' }),
    effects: screen.getByRole('button', { name: 'Song effects' }),
    names: () => session.dials.map(({ name }) => name),
    turn: (knob: number, by: number) => {
      deck.tell('control', { kind: 'turn', knob, by });
    },
  };
};
