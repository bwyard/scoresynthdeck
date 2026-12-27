import { describe, expect, it, vi } from 'vitest';
import { createTurns } from './turns';

describe('one thing after the other', () => {
  it('waits for what came before', async () => {
    const inTurn = createTurns();
    const done = vi.fn<(what: string) => void>();
    const first = inTurn(async () => {
      await new Promise((resolve) => setTimeout(resolve, 20));
      done('first');
    });
    const second = inTurn(() => {
      done('second');
    });
    await Promise.all([second, first]);
    expect(done.mock.calls).toEqual([['first'], ['second']]);
  });

  it('goes on after something that failed', async () => {
    const inTurn = createTurns();
    const failed = inTurn(() => Promise.reject(new Error('no')));
    const next = inTurn(() => 'done');
    await expect(failed).rejects.toThrow('no');
    await expect(next).resolves.toBe('done');
  });
});
