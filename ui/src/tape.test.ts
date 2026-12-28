import { expect, it, vi } from 'vitest';
import { createTape } from './tape.svelte';
import { createFakeDeck } from './test/fake-deck';

it('keeps the speed that was set while New still asks for the song', async () => {
  const deck = createFakeDeck();
  const nothing = () => undefined;
  const around = { say: nothing, chosen: () => 0, onfirst: nothing, begun: nothing };
  const tape = createTape(deck, around);
  const late = await deck.everything();
  let answer = nothing;
  const slow = new Promise<typeof late>((resolve) => {
    answer = () => {
      resolve(late);
      return undefined;
    };
  });
  deck.everything.mockReturnValueOnce(slow);
  const begun = tape.begin();
  await vi.waitFor(() => {
    expect(deck.everything).toHaveBeenCalledTimes(2);
  });
  await tape.edit({ kind: 'tempo', tempo: 133 });
  answer();
  await begun;
  expect(tape.song.tempo).toBe(133);
});
