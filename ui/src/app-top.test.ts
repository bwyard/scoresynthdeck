import { screen, waitFor, within } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { buttonOnScreen, onScreen, open, openInSampler } from './test/app';
import { openKnobs } from './test/open-knobs';

const tabs = () => within(screen.getByRole('navigation', { name: 'Top bar' }));
const openTab = () => tabs().queryByRole('button', { current: 'page' })?.textContent.trim();

const press = async (names: readonly string[]) => {
  const { user, session, deck } = await openKnobs(true);
  await names.reduce(async (before, name) => {
    await before;
    await user.click(buttonOnScreen(name));
  }, Promise.resolve());
  return { user, session, deck };
};

describe('the top row', () => {
  it.each([
    { way: [], tab: 'Main' },
    { way: ['Sampler', 'Record a sample'], tab: 'Sampler' },
    { way: ['Sampler', 'Drum kits'], tab: 'Sampler' },
    { way: ['Menu', 'Songs'], tab: 'Menu' },
    { way: ['Menu', 'Songs', 'Save its layers apart'], tab: 'Menu' },
    { way: ['Menu', 'Settings', 'Screen and colours'], tab: 'Menu' },
    { way: ['Menu', 'Help'], tab: 'Menu' },
    { way: ['Beat grid', 'More', 'Steps of this sound'], tab: 'Beat grid' },
    { way: ['Build', 'More', 'Layers'], tab: 'Build' },
  ])('says $tab after $way', async ({ way, tab }) => {
    await press(way);
    expect(openTab()).toBe(tab);
  });

  it('goes back to the menu from a page of it, and to Main from the menu', async () => {
    const { user, session } = await press(['Menu', 'Settings', 'Pads']);
    await user.click(buttonOnScreen('Menu'));
    expect(buttonOnScreen('Songs')).toBeVisible();
    await user.click(buttonOnScreen('Menu'));
    expect(session.side).toBe('pads');
  });
});

describe('what is not built yet', () => {
  it.each([
    { page: 'Sampler', name: 'Record from a cable' },
    { page: 'Sampler', name: 'Record the deck itself' },
    { page: 'Mixer', name: 'Microphone' },
  ])('says so on $page: $name', async ({ page, name }) => {
    await press([page]);
    expect(onScreen().getByText(name)).toHaveTextContent(`${name} Not ready yet`);
    expect(onScreen().queryByRole('button', { name: new RegExp(name) })).toBeNull();
  });
});

describe('the sampler', () => {
  it('has nothing to change until a sample is chosen, and says which one it is then', async () => {
    const { user } = await open();
    await user.click(buttonOnScreen('Sampler'));
    expect(buttonOnScreen('Change this sample')).toBeDisabled();
    expect(onScreen().getByText('Hit a pad with a sample first')).toBeVisible();
    await user.click(buttonOnScreen('Sounds'));
    await user.click(buttonOnScreen('My samples'));
    await user.click(buttonOnScreen('Door'));
    await user.click(buttonOnScreen('Sampler'));
    expect(await onScreen().findByText('Or cut up Door')).toBeVisible();
    await user.click(buttonOnScreen('Change this sample'));
    expect(buttonOnScreen('Cut it up')).toBeEnabled();
    await user.click(buttonOnScreen('◀ Sampler'));
    expect(buttonOnScreen('Drum kits')).toBeVisible();
  });

  it('can open a sample for a new row of the beat grid', async () => {
    const { user } = await open();
    await user.click(buttonOnScreen('Beat grid'));
    await user.click(buttonOnScreen('Add'));
    await openInSampler(user, 'Open a sample');
    await user.click(await onScreen().findByRole('button', { name: 'Music' }));
    await user.click(await onScreen().findByRole('button', { name: /^Rain drop/ }));
    await user.click(await onScreen().findByRole('button', { name: 'Use it for the piano' }));
    await onScreen().findByRole('button', { name: 'Plays once' });
    await user.click(buttonOnScreen('Sounds'));
    await user.click(buttonOnScreen('Add this sound'));
    await waitFor(() => {
      expect(buttonOnScreen('Step 1 of Rain drop')).toBeVisible();
    });
  });
});
