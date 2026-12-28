import { fireEvent, screen } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import { button, open } from './test/app';

const swing = () => screen.getByRole('slider', { name: 'Swing' });

describe('the swing of a song', () => {
  it('is set beside its speed on the deck, and Undo takes it back', async () => {
    const { deck, user } = await open({ device: true });
    await user.click(button('Beat'));
    await user.click(button('More'));
    expect(swing()).toHaveValue('0');
    expect(swing()).toHaveAttribute('aria-valuetext', '0 %');
    await fireEvent.input(swing(), { target: { value: '35' } });
    expect(deck.edit).toHaveBeenLastCalledWith({ kind: 'swing', amount: 0.35 });
    expect(await screen.findByText('35 %')).toBeVisible();
    deck.tell('control', { kind: 'press', button: 'undo' });
    expect(await screen.findByText('0 %')).toBeVisible();
  });

  it('is in the window with one sound, and not between the buttons that never move', async () => {
    const { user } = await open();
    await user.click(button('Beat'));
    expect(screen.queryByRole('slider', { name: 'Swing' })).toBeNull();
    await user.click(button('Show one sound'));
    await user.click(button('More'));
    expect(swing()).toBeVisible();
    await user.click(button('Close'));
    await user.click(button('Show all sounds'));
    expect(button('Step 1 of pad 16')).toBeVisible();
  });
});
