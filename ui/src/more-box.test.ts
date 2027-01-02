import { screen, waitFor } from '@testing-library/svelte';
import { expect, it } from 'vitest';
import { ALL_ON_SCREEN, button, openDrawn } from './test/app';

it('says that there is more below also when the list grows while it is open', async () => {
  const { user } = await openDrawn({}, ALL_ON_SCREEN);
  await user.click(button('Build'));
  await user.click(button('Copy'));
  await user.click(button('More'));
  const list = screen.getByRole('group', { name: 'More' });
  const isSaid = () => list.parentElement?.querySelector('.close span') !== null;
  expect(isSaid()).toBe(false);
  Object.defineProperty(list, 'scrollHeight', { value: 500 });
  await user.click(button('Play it again later'));
  await waitFor(() => {
    expect(isSaid()).toBe(true);
  });
});
