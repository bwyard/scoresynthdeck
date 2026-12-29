import { screen, within } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { button, inMore, openDrawn } from './test/app';
import { NEW_LAYER } from './test/fake-deck';
import type { Note } from './types/Note';
import { EMPTY } from './song';

const NOTE: Note = {
  at: 540,
  length: 240,
  note: 60,
  loudness: 0.6,
  sound: 'Organ',
  part: 0,
  chance: 100,
};
const ORGAN = { ...NEW_LAYER, sounds: ['Organ'], notes: [NOTE] };
const PIANO = { ...NEW_LAYER, sounds: ['Piano'], notes: [NOTE] };

const openNotes = async () => {
  const all = await openDrawn();
  all.deck.start({
    ...EMPTY,
    layers: [ORGAN, PIANO],
    order: [{ id: 0, section: 0, times: 1 }],
  });
  await all.user.click(button('Build'));
  await all.user.click(button('Notes'));
  return all;
};
const shown = () => button(/^What to show/);
const status = () => screen.getByRole('status');

describe('the page Notes', () => {
  it('begins with only what a note needs', async () => {
    await openNotes();
    expect(status()).toHaveTextContent('Touch a line to choose it');
    expect(button('Higher note')).toBeVisible();
    expect(button('Louder')).toBeVisible();
    expect(button('Longer')).toBeVisible();
    expect(screen.queryByRole('button', { name: 'Later' })).toBeNull();
    expect(screen.queryByRole('button', { name: 'Next bar' })).toBeNull();
  });

  it('says on every line how loud and how long its note is', async () => {
    await openNotes();
    expect(screen.getByText('Loud')).toBeInTheDocument();
    expect(screen.getByText('Long')).toBeInTheDocument();
    expect(
      [...button(/^Bar 1, step 3/).querySelectorAll('.number')].map((it) => it.textContent),
    ).toEqual(['3', '60', '1']);
  });

  it('says its hint until a line was touched, and then which part it is for', async () => {
    const { user } = await openNotes();
    expect(screen.queryByText('New part')).toBeNull();
    await user.click(button(/^Bar 1, step 3/));
    expect(status()).toHaveTextContent(/^$/);
    expect(screen.getByText('New part')).toBeVisible();
  });

  it('goes through the layers with the arrows, and stops at both ends', async () => {
    const { user } = await openNotes();
    expect(shown()).toHaveTextContent('1 Organ');
    expect(button('Layer before')).toBeDisabled();
    await user.click(button('Layer after'));
    expect(shown()).toHaveTextContent('2 Piano');
    await user.click(button('Layer after'));
    expect(shown()).toHaveTextContent(/^Beat of/);
    expect(button('Layer after')).toBeDisabled();
  });

  it('opens a list of all layers with a touch on the name, and closes it after a choice', async () => {
    const { user } = await openNotes();
    await user.click(shown());
    const list = within(screen.getByRole('group', { name: 'What to show' }));
    expect(list.getByRole('button', { name: '1 Organ' })).toHaveFocus();
    await user.click(list.getByRole('button', { name: '2 Piano' }));
    expect(screen.queryByRole('group', { name: 'What to show' })).toBeNull();
    expect(shown()).toHaveTextContent('2 Piano');
  });

  it('shows everything when somebody wants that, also after another page', async () => {
    const { user } = await openNotes();
    await inMore(user, 'Show everything');
    expect(screen.getByText('Loud')).toBeInTheDocument();
    await user.click(button('Main'));
    await user.click(button('Build'));
    await user.click(button('Notes'));
    expect(screen.getByText('Long')).toBeInTheDocument();
    expect(button('Later')).toBeVisible();
    expect(button('Next bar')).toBeVisible();
  });
});
