import { screen } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { buttonsIn, DECK_GUIDES, findButton, GUIDES } from './help';
import { button, open, openFromMenu } from './test/app';

describe('help', () => {
  const named = (guides: typeof GUIDES) => guides.flatMap(({ steps }) => steps.flatMap(buttonsIn));
  const missing = (names: readonly string[]) => names.filter((name) => !findButton(document, name));

  it('points at the slider and not at the number beside it', async () => {
    await open();
    expect(findButton(document, 'Tempo')).toHaveAttribute('type', 'range');
  });

  it('points at the page Main and not at the slider that is also called that', async () => {
    await open();
    expect(screen.getByRole('slider', { name: 'Main' })).toBeVisible();
    expect(findButton(document, 'Main')).toBe(button('Main'));
  });

  it('only names buttons that are there', async () => {
    const { user } = await open();
    const notOnMain = missing(named(GUIDES));
    await user.click(button('Theremin'));
    await user.click(button('Draw'));
    expect(missing(notOnMain)).toEqual([]);
    await user.click(button('Back to the deck'));
    const notOnDraw = missing(named(DECK_GUIDES));
    await user.click(button('Main'));
    expect(missing(notOnDraw)).toEqual([]);
  });

  it('shows a guide step by step, and points at the buttons while they can be used', async () => {
    const { deck, user } = await open();
    await user.click(button('Help'));
    await user.click(button('Make a beat'));
    await user.click(button('Show me on the deck'));
    expect(button('Beat grid')).toHaveAttribute('data-pointed');
    await user.click(button('Beat grid'));
    await user.click(button('Next'));
    expect(button('Beat grid')).not.toHaveAttribute('data-pointed');
    await user.click(button('Add'));
    await user.click(button(/^Pad 1,/));
    await user.click(button('Add this sound'));
    await user.click(button('Next'));
    await user.click(button('Step 5 of Kick A1'));
    expect(deck.edit).toHaveBeenCalled();
    expect(button('Undo')).toHaveAttribute('data-pointed');
    await user.click(button('Close'));
    expect(button('Undo')).not.toHaveAttribute('data-pointed');
    expect(button('Help')).toBeVisible();
  });

  it('ends after the last step', async () => {
    const { user } = await open();
    await user.click(button('Help'));
    await user.click(button('Undo and start again'));
    await user.click(button('Show me on the deck'));
    await user.click(button('Next'));
    await user.click(button('Back'));
    await user.click(button('Next'));
    await user.click(button('Next'));
    await user.click(button('Done'));
    expect(button('Help')).toBeVisible();
  });

  it('tells about every sound and every computer key', async () => {
    const { user } = await open();
    await user.keyboard('[F1]');
    await user.click(button('All the synths'));
    expect(screen.getByText(/About Rain/)).toBeVisible();
    await user.click(button('Keys on your keyboard'));
    expect(screen.getByText('F1')).toBeVisible();
    await user.keyboard('{Escape}');
    expect(button('Beat grid')).toBeVisible();
  });

  it('is on the deck too', async () => {
    const { user } = await open({ device: true });
    await openFromMenu(user, 'Help');
    await user.click(button('Change the buttons'));
    expect(screen.getByText(/There are more jobs than buttons/)).toBeVisible();
  });
});
